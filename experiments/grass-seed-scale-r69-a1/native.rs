//! R69 emergence-shape screen. Uses actual native lifecycle from the paired
//! stock checkpoint. The fractional material receipt is analytical until a
//! separate real small-body storage/debit path exists. Counts no new seeds.
use super::*;
use serde_json::json;
use std::collections::VecDeque;

const WIDTH:usize=40;
const HEIGHT:usize=24;
const X:usize=19;
const Y:usize=13;
const DAY:u32=super::super::climate::DAY_TICKS;

fn tile(u:&Universe,i:usize)->[Option<usize>;4]{
    let len=u.cells.len();let h=u.height as usize;let y=i%h;
    [if y+1<h{Some(i+1)}else{None},i.checked_sub(h),
       if i+h<len{Some(i+h)}else{None},if y>0{Some(i-1)}else{None}]
}
fn own_root_edible(u:&Universe,owner:usize)->[u32;3] {
    use Species::*;
    let t=u.life_trial.as_ref().expect("real lineage tracker");
    let mut seen=vec![false;u.cells.len()];let mut q=VecDeque::new();
    let mut total=0;let mut rooted=0;let mut edible=0;
    for (i,c) in u.cells.iter().enumerate(){
        if c.species!=Plant||t.positions[i]!=Some(owner){continue;}
        total+=1;
        if tile(u,i)[..3].iter().flatten().any(|&j|matches!(u.cells[j].species,Soil|Organic)){
            seen[i]=true;q.push_back(i);
        }
    }
    while let Some(i)=q.pop_front(){
        rooted+=1;
        if u.cells[i].ra>=46&&tile(u,i).iter().flatten().any(|&j|matches!(u.cells[j].species,Empty|Mite|Fungus)){edible+=1;}
        for j in tile(u,i).iter().flatten().copied(){
            if !seen[j]&&u.cells[j].species==Plant&&t.positions[j]==Some(owner){
                seen[j]=true;q.push_back(j);
            }
        }
    }
    [total,rooted,edible]
}

#[derive(Clone,Copy)]
struct Case{label:&'static str,start:u32,rng:u32,w:u8,n:u8,seed_w:u8,organic:bool}
const CASES:[Case;8]=[
    Case{label:"spring-light",start:0,rng:16,w:5,n:6,seed_w:1,organic:false},
    Case{label:"spring-dusk",start:2400,rng:731,w:5,n:6,seed_w:1,organic:false},
    Case{label:"spring-night",start:4800,rng:2321,w:4,n:6,seed_w:1,organic:false},
    Case{label:"summer-wet-bed",start:10*DAY,rng:81727,w:4,n:6,seed_w:1,organic:false},
    Case{label:"summer-modest-bed",start:10*DAY+2400,rng:1257685217,w:2,n:5,seed_w:1,organic:false},
    Case{label:"autumn-wet-bed",start:20*DAY,rng:50001111,w:5,n:6,seed_w:1,organic:false},
    Case{label:"autumn-night",start:20*DAY+4800,rng:2615305587,w:4,n:5,seed_w:1,organic:false},
    Case{label:"organic-over-supported-soil",start:DAY,rng:50899,w:4,n:6,seed_w:1,organic:true},
];

fn scene(c:Case,seed_energy:u8)->Scenario{
    use Species::*;
    let mut s=Scenario::new(WIDTH,HEIGHT);
    s.u.test_shared_bed=true;
    // Existing full-width soil is supported by bedrock and has no open side
    // for an artificially suspended clod to fall into.
    s.soil(0,Y+1,WIDTH,HEIGHT-1,c.w,c.n);
    for x in 0..WIDTH {s.set(x,HEIGHT-1,Wall);}
    if c.organic {s.set_with(X,Y+1,Organic,botany::pack(c.w,c.n),0);}
    s.set_with(X,Y,Seed,seed_energy,botany::pack(c.seed_w,0));
    s.u.temperatures.fill(18);
    s.u.seed_initial_simulation(c.rng);
    s.u.restore_simulation_ticks(c.start);
    Trial::start(&mut s.u,false);
    assert_eq!(s.u.life_trial.as_ref().unwrap().records.len(),1);
    s
}

fn worlds(c:Case,small:bool)->serde_json::Value{
    let entry_energy=if small {19}else{30};
    let mut s=scene(c,entry_energy);
    let before=s.u.ecology_stats();
    let u=&mut s.u;
    let mut actual=None;
    // Before the ordinary carrier becomes a true full native Plant, the
    // experimental interpretation of that carrier is 1 Q, not 4 Q. After
    // modeled establishment, the test keeps the remaining 1 Q at the same
    // real bed outside native whole-cell intake. It never reaches a seedling.
    let opening_q=4*i64::from(before[26])-if small {3}else{0};
    let mut effective_escrow_q=if small {-3}else{0};
    let mut pay=None;
    for _ in 0..DAY{
        let preposition=u.life_trial.as_ref().unwrap().positions.iter().position(|x|*x==Some(0));
        let physical=preposition.and_then(|i|tile(u,i)[0].map(|j|(u.cells[i].rb,u.cells[j],u.temperatures[j])));
        u.tick();
        let t=u.life_trial.as_ref().unwrap();
        if let Some((born,Outcome::Germinated))=t.records[0].finish {
            let (owner,row)=t.records.iter().enumerate().find(|(_,q)|q.parent==Some(0)&&q.species==Species::Plant).unwrap();
            let i=t.positions.iter().position(|x|*x==Some(owner)).unwrap();
            let n=u.cells[i].ra;
            assert_eq!(n,55,"strictly at the completed native germination, not at a later update");
            assert_eq!(row.birth,born);
            assert_eq!(botany::water(u.cells[i].rb),2);
            assert_eq!(botany::nutrient(u.cells[i].rb),1);
            let (oldseed,oldbed,oldtemp)=physical.expect("live original seed with real adjacent bed before emergence");
            let j=tile(u,i)[0].unwrap();
            let before_cells=u.cells.clone();
            let before_birth=u.birth.clone();
            let before_temp=u.temperatures.clone();
            let prior_rng=u.simulation_random_state();
            assert_eq!(botany::water(oldseed),1);
            if small {
                u.cells[i].ra=19;
                u.cells[i].rb=botany::pack(2,0);
                effective_escrow_q=1;
            }
            assert_eq!(prior_rng,u.simulation_random_state());
            assert_eq!(&before_cells[..i],&u.cells[..i]);assert_eq!(&before_cells[i+1..],&u.cells[i+1..]);
            assert_eq!((before_cells[i].species,botany::water(before_cells[i].rb),before_cells[i].clock),
                       (u.cells[i].species,botany::water(u.cells[i].rb),u.cells[i].clock));
            assert_eq!(before_birth,u.birth);assert_eq!(before_temp,u.temperatures);
            let after=u.ecology_stats();
            assert_eq!(after[25],before[25]);
            assert_eq!(4*i64::from(after[26])+effective_escrow_q,opening_q);
            pay=Some(json!({"seedWaterBefore":botany::water(oldseed),"preBed":oldbed,"preBedTemperature":oldtemp,
                "stockCommittedBed":u.cells[j],"physicalChildWater":botany::water(u.cells[i].rb),
                "physicalChildReserve":botany::nutrient(u.cells[i].rb),"onlyTestEnergyDebit":n-u.cells[i].ra,
                "afterPlantEnergy":u.cells[i].ra,"afterNativeWholeN":after[26],"rngAfterGermination":prior_rng,
                "effectiveFixedBedQuarter":effective_escrow_q,
                "actualDaylightAtBirth":super::super::climate::daylight(born)}));
            actual=Some((owner,u.simulation_ticks,born));break;
        }
    }
    let stages=if let Some((owner,after,born))=actual {
        let mut rows=Vec::new();
        for days in 0u32..=7 {
            let target=after+days*DAY;
            while u.simulation_ticks<target {u.tick();}
            let stats=u.ecology_stats();
            assert_eq!(stats[25],before[25]);
            let effective=4*i64::from(stats[26])+effective_escrow_q;
            assert_eq!(effective,opening_q);
            rows.push(json!({"ageHint":u.simulation_ticks-born,"physical":own_root_edible(u,owner),
                "wholeWater":stats[25],"modeledEffectiveQuarterN":effective,"nativeWholeN":stats[26]}));
        }
        u.life_trial.as_ref().unwrap().audit(u);
        Some(rows)
    }else{None};
    let tally=u.ecology_stats();
    assert_eq!(tally[25],before[25]);
    assert_eq!(4*i64::from(tally[26])+effective_escrow_q,opening_q);
    json!({"case":c.label,"start":c.start,"rng":c.rng,"originalSeedCarriedWater":c.seed_w,
           "simpleSmallArm":small,"realOpeningSeedEnergy":entry_energy,"openingWater":before[25],
           "nativeOpeningWholeN":before[26],"modeledOpeningQuarterN":opening_q,
           "trueNativeSeedGermination":actual,"transfer":pay,"dayZeroToSeven":stages,
           "testsDoNotImplementFractionalSeeds":true})
}

#[test]
fn r69_native_scale_preflight_ordinary_early_plant() {
    for c in CASES {
        for small in [false,true] {
            let value=worlds(c,small);
            println!("R69_OF {}",value);
        }
    }
}

#[test]
fn r69_native_scale_preflight_actual_bed_negatives() {
    for mode in ["dry","frozen","no_bed"] {
        let mut s=scene(CASES[0],30);
        let seed=s.idx(X,Y);
        let bed=s.idx(X,Y+1);
        match mode {
            "dry"=>{for c in &mut s.u.cells {if c.species==Species::Soil{c.rb=0;}}},
            "frozen"=>s.u.temperatures.fill(-8),
            "no_bed"=>s.set(X,Y+1,Species::Stone),
            _=>unreachable!(),
        }
        let opening=s.u.ecology_stats();
        let conditions=botany::visible_seed_conditions(&s.u);
        let expected=match mode {"dry"=>2,"frozen"=>4,_=>1};
        assert_eq!(conditions.iter().sum::<u32>(),1);
        assert_eq!(conditions[expected],1);
        assert_eq!(s.u.life_trial.as_ref().unwrap().positions[seed],Some(0));
        s.run(16);
        let t=s.u.life_trial.as_ref().unwrap();
        assert_eq!(t.records.len(),1);
        assert!(t.records[0].finish.is_none());
        assert_eq!(s.count(Species::Seed),1);
        assert_eq!(s.count(Species::Plant),0);
        assert_eq!(&s.u.ecology_stats()[25..27],&opening[25..27]);
        println!("R69_NEG {}",json!({"case":mode,"condition":expected,"stockSeedRetained":true,"noBirth":true,"closedWholeWaterAndMineral":true}));
    }
}
