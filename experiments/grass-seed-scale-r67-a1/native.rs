//! R67 A1 actuality gate, not an embryo or a product treatment.
//! Runs the exact stock engine and touches only one verified germinant's test
//! energy budget, once, before its first subsequent ordinary ecology phase.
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
    Case{label:"spring-light-dry-seed",start:0,rng:16,w:5,n:6,seed_w:0,organic:false},
    Case{label:"spring-dusk-dry-seed",start:2400,rng:731,w:5,n:6,seed_w:0,organic:false},
    Case{label:"spring-night-dry-seed",start:4800,rng:2321,w:4,n:6,seed_w:0,organic:false},
    Case{label:"summer-wet-bed",start:10*DAY,rng:81727,w:4,n:6,seed_w:0,organic:false},
    Case{label:"summer-modest-bed",start:10*DAY+2400,rng:1257685217,w:2,n:5,seed_w:0,organic:false},
    Case{label:"autumn-wet-bed",start:20*DAY,rng:50001111,w:5,n:6,seed_w:0,organic:false},
    Case{label:"autumn-night-carried-water",start:20*DAY+4800,rng:2615305587,w:4,n:5,seed_w:1,organic:false},
    Case{label:"organic-over-supported-soil",start:DAY,rng:50899,w:4,n:6,seed_w:0,organic:true},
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

fn worlds(c:Case,energy:Option<u8>)->serde_json::Value{
    let entry_energy=energy.unwrap_or(30);
    let mut s=scene(c,entry_energy);
    let before=s.u.ecology_stats();
    let u=&mut s.u;
    let mut actual=None;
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
            assert!(botany::water(u.cells[i].rb)>=1&&botany::nutrient(u.cells[i].rb)>=1);
            let (oldseed,oldbed,oldtemp)=physical.expect("live original seed with real adjacent bed before emergence");
            let j=tile(u,i)[0].unwrap();
            let before_cells=u.cells.clone();
            let before_birth=u.birth.clone();
            let before_temp=u.temperatures.clone();
            let prior_rng=u.simulation_random_state();
            if let Some(e)=energy {u.cells[i].ra=e;}
            assert_eq!(prior_rng,u.simulation_random_state());
            assert_eq!(&before_cells[..i],&u.cells[..i]);assert_eq!(&before_cells[i+1..],&u.cells[i+1..]);
            assert_eq!((before_cells[i].species,before_cells[i].rb,before_cells[i].clock),
                       (u.cells[i].species,u.cells[i].rb,u.cells[i].clock));
            assert_eq!(before_birth,u.birth);assert_eq!(before_temp,u.temperatures);
            pay=Some(json!({"seedWaterBefore":botany::water(oldseed),"preBed":oldbed,"preBedTemperature":oldtemp,
                "stockCommittedBed":u.cells[j],"physicalChildWater":botany::water(u.cells[i].rb),
                "physicalChildReserve":botany::nutrient(u.cells[i].rb),"onlyTestDebit":n-u.cells[i].ra,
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
            assert_eq!(&stats[25..27],&before[25..27]);
            rows.push(json!({"ageHint":u.simulation_ticks-born,"physical":own_root_edible(u,owner)}));
        }
        u.life_trial.as_ref().unwrap().audit(u);
        Some(rows)
    }else{None};
    let tally=u.ecology_stats();
    assert_eq!(&tally[25..27],&before[25..27]);
    json!({"case":c.label,"start":c.start,"rng":c.rng,"originalSeedCarriedWater":c.seed_w,"realOpeningSeedEnergy":entry_energy,"modeledEnergyLimit":energy,
      "trueNativeSeedGermination":actual,"transfer":pay,"dayZeroToSeven":stages,
      "closedWholeWaterAndMineral":true,"testsDoNotImplementFractionalSeeds":true})
}

#[test]
fn r67_native_feasibility_no_startup_energy_grant() {
    for c in CASES {
        for e in [None,Some(7),Some(8)] {
            let value=worlds(c,e);
            println!("R67_A1 {}",value);
        }
    }
}

#[test]
fn r67_native_feasibility_actual_bed_negatives() {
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
        println!("R67_A1_NEGATIVE {}",json!({"case":mode,"condition":expected,"stockSeedRetained":true,"noBirth":true,"closedWholeWaterAndMineral":true}));
    }
}
