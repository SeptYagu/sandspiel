//! Additive observation module; actual stock woody phenology, no simulated events.
use super::*;
use serde_json::{json,Value};
use sha2::{Digest,Sha256};

const DAYS:u32=56;
const SAMPLE:u32=DAY_TICKS/8;
const RECRUIT:u32=14*DAY_TICKS;
const LOC:[usize;4]=[6,16,26,36];
const SEEDS:[[u32;5];4]=[[3982061646, 1954053080, 2421431597, 4064300343, 1514948011], [1680140151, 3993085209, 3024506036, 4199272301, 3595643182], [2022139725, 3157212889, 3581305818, 4270616399, 256831890], [1582728288, 576457586, 1137039953, 360090933, 1092047183]];

fn snapshot(s:&Scenario)->String {
    let u=&s.u; let t=u.life_trial.as_ref().unwrap();
    let values=json!({"cells":u.cells,"temperatures":u.temperatures,"birth":u.birth,
        "winds":u.winds,"burns":u.burns,"weather":u.weather_checkpoint(),"bank":u.shared_bed_checkpoint(),
        "germinations":u.grass_germination_observation(),"births":u.grass_seed_birth_observation(),
        "ticks":u.simulation_ticks,"rng":u.simulation_random_state(),"thermalTick":u.thermal_tick,
        "positions":t.positions,"records":t.records,"moving":t.moving,"rest":t.rest,
        "cooldown":t.cooldown,"nativeFaunaCounters":u.test_fauna_tally});
    format!("{:x}",Sha256::digest(serde_json::to_vec(&values).unwrap()))
}
fn opening(seed:u32,start:u32,off:bool)->Scenario {
    // Frozen existing sunlit grove shape (scenarios.rs: generous_ecology_paired_samples).
    // No injected climate, scripted watering, seeded adult or artificial light.
    let mut s=Scenario::new(40,25);
    s.u.seed_initial_simulation(seed);
    s.soil(0,17,40,24,5,8);
    for x in 0..40 {s.set(x,24,Species::Wall);}
    for x in LOC {s.set(x,16,TreeSeed);}
    s.u.restore_simulation_ticks(start);
    s.u.test_shared_bed=true;
    Trial::start(&mut s.u,off);
    s
}
fn edges(i:usize,h:usize,len:usize)->[Option<usize>;4] {
    [if i%h>0{Some(i-1)}else{None}, if i%h+1<h{Some(i+1)}else{None},
     if i>=h{Some(i-h)}else{None}, if i+h<len{Some(i+h)}else{None}]
}
fn direct_bed(s:&Scenario,i:usize)->bool {
    edges(i,s.h,s.u.cells.len()).iter().flatten().copied().any(|j|
        matches!(s.u.cells[j].species,Species::Soil|Species::Organic))
}
fn support(s:&Scenario,id:usize)->(bool,bool,usize,usize,usize) {
    let u=&s.u;
    let trial=u.life_trial.as_ref().unwrap();
    let mut organ=[0;3];
    let mut queue=Vec::new();
    let mut seen=vec![false;u.cells.len()];
    let mut touching=false;
    for (i,owner) in trial.positions.iter().copied().enumerate() {
        if owner!=Some(id) {continue;}
        let part=u.cells[i].species;
        assert!(woodland::tissue(part));
        let role=if part==TreeRoot{0}else if part==TreeStem{1}else{2};
        organ[role]+=1;
        if part==TreeRoot&&direct_bed(s,i) {queue.push(i);seen[i]=true;}
        for j in edges(i,s.h,u.cells.len()).iter().flatten().copied() {
            if woodland::tissue(u.cells[j].species) && trial.positions[j]!=Some(id) {
                assert!(trial.positions[j].is_some());
                touching=true;
            }
        }
    }
    let mut cursor=0;
    let mut reached_stem=false;
    while cursor<queue.len() {
        let i=queue[cursor];cursor+=1;
        if u.cells[i].species==TreeStem {reached_stem=true;}
        for j in edges(i,s.h,u.cells.len()).iter().flatten().copied() {
            if trial.positions[j]==Some(id)&&!seen[j] {
                assert!(woodland::tissue(u.cells[j].species));
                seen[j]=true;queue.push(j);
            }
        }
    }
    (reached_stem,touching,organ[0],organ[1],organ[2])
}
fn own_sprouts(s:&Scenario,slots:&[usize;4])->[Option<usize>;4] {
    let t=s.u.life_trial.as_ref().unwrap();
    let mut out=[None;4];
    for (id,row) in t.records.iter().enumerate() {
        if row.species!=TreeStem||row.arrival {continue;}
        let Some(parent)=row.parent else{continue;};
        if let Some(p)=slots.iter().position(|&origin|origin==parent){
            assert!(out[p].replace(id).is_none(),"two trees from one true seed");
            let origin=&t.records[parent];
            assert_eq!(origin.finish,Some((row.birth,Outcome::Germinated)));
        }
    }
    out
}
#[derive(Default)]
struct Watch { observations:u32,unsupported:u32,adjacent_other:u32,first_live_connected:Option<u32>,
               first_unsupported:Option<u32>,leaf_samples:u32,largest_leaf:usize }
fn read(s:&Scenario,ids:&[usize;4],w:&mut[Watch;4],sealed:(u32,u32)) {
    let u=&s.u;let e=u.ecology_stats();
    let physical=u.ecology_water_ledger();
    assert_eq!((e[25],e[26]),sealed);
    assert_eq!(physical.iter().sum::<u32>(),e[25]);
    let t=u.life_trial.as_ref().unwrap();t.audit(u);
    for (j,tree) in own_sprouts(s,ids).iter().copied().enumerate() {
        let Some(tid)=tree else{continue;};
        let row=&t.records[tid];
        if !row.living(){continue;}
        let (own,touching,root,stem,leaves)=support(s,tid);
        assert_eq!(row.parts,[root+stem+leaves,root,stem]);
        let o=&mut w[j]; o.observations+=1;o.adjacent_other+=u32::from(touching);
        if own { if o.first_live_connected.is_none(){o.first_live_connected=Some(u.simulation_ticks);} }
        else {
            o.unsupported+=1;
            if o.first_unsupported.is_none(){o.first_unsupported=Some(u.simulation_ticks);}
        }
        o.leaf_samples+=u32::from(leaves>0);
        o.largest_leaf=o.largest_leaf.max(leaves);
    }
}
fn run(season:usize,seed:u32,off:bool)->String{
    let start=season as u32*10*DAY_TICKS;
    let last=start+DAYS*DAY_TICKS;
    let mut s=opening(seed,start,off);
    assert!(s.u.test_generous_ecology&&s.u.test_shared_bed&&s.u.test_root_contiguous_reach
        &&s.u.test_partial_leaf_grazing&&s.u.test_plant_day_cost_stride==1);
    assert!(s.u.life_trial.as_ref().unwrap().no_expiry==off);
    let t=s.u.life_trial.as_ref().unwrap();
    let slots:[usize;4]=LOC.map(|x|t.positions[s.idx(x,16)].unwrap());
    assert_eq!(slots,[0,1,2,3]);
    assert_eq!(t.records.len(),4);
    for &id in &slots {
        let r=&t.records[id];
        assert_eq!((r.species,r.parent,r.birth,r.arrival),(TreeSeed,None,start,false));
    }
    let dedup=snapshot(&s);
    let totals=s.u.ecology_stats();
    let ledger=(totals[25],totals[26]);
    let mut trace:[Watch;4]=Default::default();
    println!("WOOD_LIFE_OPEN {}",json!({"season":season,"seed":seed,"ageOff":off,"start":start,
        "hash":dedup,"water":ledger.0,"mineral":ledger.1,"sourceIds":slots,"x":LOC,
        "horizon":last,"sharedBed":s.u.test_shared_bed,"w":s.w,"h":s.h}));
    let mut dt=0;
    while dt<=DAYS*DAY_TICKS {
        assert_eq!(s.u.simulation_ticks,start+dt);
        read(&s,&slots,&mut trace,ledger);
        if dt%DAY_TICKS==0 {
            let t=s.u.life_trial.as_ref().unwrap();
            let own=own_sprouts(&s,&slots);
            let tally=s.u.ecology_stats();
            println!("WOOD_LIFE_DAILY {}",json!({"season":season,"seed":seed,"ageOff":off,
                "ticks":s.u.simulation_ticks,"water":tally[25],"mineral":tally[26],
                "physicalWater":s.u.ecology_water_ledger(),
                "originalSeedAlive":slots.iter().filter(|&&i|t.records[i].living()).count(),
                "directTreesBorn":own.iter().flatten().count(),
                "directTreesAlive":own.iter().flatten().filter(|&&i|t.records[i].living()).count(),
                "tissueCounts":[s.count(Species::TreeRoot),s.count(Species::TreeStem),s.count(Species::TreeLeaf)],
                "realMiteMeals":s.u.test_fauna_tally[0],"realPredatorMeals":s.u.test_fauna_tally[1]}));
        }
        if dt==DAYS*DAY_TICKS{break;}
        s.run(SAMPLE);
        dt+=SAMPLE;
    }
    let t=s.u.life_trial.as_ref().unwrap();
    let own=own_sprouts(&s,&slots);
    assert_eq!(s.u.simulation_ticks,last);
    for (slot,(&initial,&current)) in slots.iter().zip(own.iter()).enumerate() {
        let placed=&t.records[initial];
        assert_eq!(placed.species,TreeSeed);
        let endpoint=current.map(|i|{
            let r=&t.records[i];
            assert_eq!((r.species,r.parent,r.arrival),(TreeStem,Some(initial),false));
            let now=r.finish.map_or(last,|f|f.0);
            assert!((r.birth..=last).contains(&now));
            let young=r.birth<=start+RECRUIT;
            if off{assert!(!matches!(r.finish,Some((_,Outcome::Expired))));}
            let end_tissue=r.endpoint.map(|(_,c,temp)|json!({"role":c.species,"energy":c.ra,
                "water":botany::water(c.rb),"mineral":botany::nutrient(c.rb),"temp":temp}));
            json!({"id":i,"parent":initial,"birth":r.birth,"registered":young,
                "endpoint":r.finish,"observed":now-r.birth,"censored":r.finish.is_none(),
                "limit":lifecycle::assigned_limit_ticks(TreeStem,r.birth),"endTissue":end_tissue})
        });
        let z=&trace[slot];
        println!("WOOD_LIFE_END {}",json!({"season":season,"seed":seed,"ageOff":off,"slot":slot,
            "sourceId":initial,"origin":[LOC[slot],16],"seedEnd":placed.finish,"tree":endpoint,
            "ownRootStemSamples":z.observations-z.unsupported,"trackedLiveSamples":z.observations,
            "unsupportedSamples":z.unsupported,"adjacentOtherSamples":z.adjacent_other,
            "firstOwnConnection":z.first_live_connected,"firstUnsupported":z.first_unsupported,
            "foliarSamples":z.leaf_samples,"maxLeaves":z.largest_leaf}));
    }
    println!("WOOD_LIFE_CLOSED {}",json!({"season":season,"seed":seed,"ageOff":off,
        "ticks":last,"snapshotSamples":DAYS*8+1,"terminalDigest":snapshot(&s)}));
    dedup
}
#[test]
#[ignore]
fn four_seasons_existing_woody_grove_original_cohort() {
    let s=std::env::var("WOOD_LIFE_SEASON").unwrap().parse::<usize>().unwrap();
    let b=std::env::var("WOOD_LIFE_BATCH").unwrap().parse::<usize>().unwrap();
    assert!(s<4&&b<2);
    let seeds=&SEEDS[s][if b==0{0..3}else{3..5}];
    for &seed in seeds {
        assert_eq!(run(s,seed,false),run(s,seed,true),"starts differ beyond no_expiry");
    }
    println!("WOOD_LIFE_WITNESS {} {} {}",s,b,seeds.len());
}
