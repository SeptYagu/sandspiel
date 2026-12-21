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
fn opening(seed:u32,start:u32,off:bool,mixed:bool)->Scenario {
    // Frozen existing sunlit grove shape (scenarios.rs: generous_ecology_paired_samples).
    // No injected climate, scripted watering, seeded adult or artificial light.
    let mut s=Scenario::new(40,25);
    s.u.seed_initial_simulation(seed);
    s.soil(0,17,40,24,5,8);
    for x in 0..40 {s.set(x,24,Species::Wall);}
    for x in LOC {s.set(x,16,TreeSeed);}
    if mixed{mixed_opening(&mut s);}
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
fn run(lane:usize,season:usize,seed:u32,off:bool,mixed:bool)->String{
    let start=season as u32*10*DAY_TICKS;
    let last=start+DAYS*DAY_TICKS;
    let mut s=opening(seed,start,off,mixed);
    assert!(s.u.test_generous_ecology&&s.u.test_shared_bed&&s.u.test_root_contiguous_reach
        &&s.u.test_partial_leaf_grazing&&s.u.test_plant_day_cost_stride==1);
    assert!(s.u.life_trial.as_ref().unwrap().no_expiry==off);
    let t=s.u.life_trial.as_ref().unwrap();
    let slots:[usize;4]=LOC.map(|x|t.positions[s.idx(x,16)].unwrap());
    if !mixed{assert_eq!(slots,[0,1,2,3]);}
    assert_eq!(t.records.len(),if mixed{29}else{4});
    let first_look=start+DAY_TICKS*if season==3 {10}else if season==2{20}else{0};
    COLD.with(|v| {
        assert!(v.borrow_mut().replace(ControlTrace{first_look,slots,tree_tracks:Default::default()}).is_none());
    });
    MEALS.with(|v| {assert!(v.borrow_mut().replace([0;6]).is_none());});
    for &id in &slots {
        let r=&t.records[id];
        assert_eq!((r.species,r.parent,r.birth,r.arrival),(TreeSeed,None,start,false));
    }
    let dedup=snapshot(&s);
    let totals=s.u.ecology_stats();
    let ledger=(totals[25],totals[26]);
    let mut trace:[Watch;4]=Default::default();
    println!("WOOD_RECOVER_OPEN {}",json!({"lane":lane,"mixed":mixed,"season":season,"seed":seed,"ageOff":off,"start":start,
        "hash":dedup,"water":ledger.0,"mineral":ledger.1,"sourceIds":slots,"x":LOC,
        "horizon":last,"sharedBed":s.u.test_shared_bed,"w":s.w,"h":s.h}));
    let mut dt=0;
    while dt<=DAYS*DAY_TICKS {
        assert_eq!(s.u.simulation_ticks,start+dt);
        read(&s,&slots,&mut trace,ledger);
        track_own_edible_followup(&s,&slots);
        if dt%DAY_TICKS==0 {
            let t=s.u.life_trial.as_ref().unwrap();
            let own=own_sprouts(&s,&slots);
            let tally=s.u.ecology_stats();
            println!("WOOD_RECOVER_DAILY {}",json!({"lane":lane,"mixed":mixed,"season":season,"seed":seed,"ageOff":off,
                "ticks":s.u.simulation_ticks,"water":tally[25],"mineral":tally[26],
                "physicalWater":s.u.ecology_water_ledger(),
                "originalSeedAlive":slots.iter().filter(|&&i|t.records[i].living()).count(),
                "directTreesBorn":own.iter().flatten().count(),
                "directTreesAlive":own.iter().flatten().filter(|&&i|t.records[i].living()).count(),
                "tissueCounts":[s.count(Species::TreeRoot),s.count(Species::TreeStem),s.count(Species::TreeLeaf)],
                "realMiteMeals":s.u.test_fauna_tally[0],"realPredatorMeals":s.u.test_fauna_tally[1],"foodGuilds":guilds(&s,start)}));
        }
        if dt==DAYS*DAY_TICKS{break;}
        s.run(SAMPLE);
        dt+=SAMPLE;
    }
    let t=s.u.life_trial.as_ref().unwrap();
    let own=own_sprouts(&s,&slots);
    let cold=COLD.with(|v|v.borrow_mut().take().unwrap());
    MEALS.with(|v|{assert!(v.borrow_mut().take().is_some());});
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
        let a=&cold.tree_tracks[slot];
        println!("WOOD_RECOVER_END {}",json!({"lane":lane,"mixed":mixed,"season":season,"seed":seed,"ageOff":off,"slot":slot,
            "sourceId":initial,"origin":[LOC[slot],16],"seedEnd":placed.finish,"tree":endpoint,
            "ownRootStemSamples":z.observations-z.unsupported,"trackedLiveSamples":z.observations,
            "unsupportedSamples":z.unsupported,"adjacentOtherSamples":z.adjacent_other,
            "firstOwnConnection":z.first_live_connected,"firstUnsupported":z.first_unsupported,
            "foliarSamples":z.leaf_samples,"maxLeaves":z.largest_leaf,
            "paidOpportunities":a.paid_opportunities,"paidSaved":a.paid_saved,"plantPaidPhotos":a.real_leaf_photos,
            "firstRecoveryPhoto":a.first_after_cold,"actualRecovery7":a.evaluated_followup}));
    }
    println!("WOOD_RECOVER_CLOSED {}",json!({"lane":lane,"mixed":mixed,"season":season,"seed":seed,"ageOff":off,
        "ticks":last,"snapshotSamples":DAYS*8+1,"terminalDigest":snapshot(&s)}));
    dedup
}
#[test]
#[ignore]
fn independent_actual_wood_recovery_pairs() {
    let lane=std::env::var("WOOD_RECOVER_LANE").unwrap().parse::<usize>().unwrap();
    let b=std::env::var("WOOD_RECOVER_BATCH").unwrap().parse::<usize>().unwrap();
    assert!(lane<8&&b==0);
    let (s,mixed,list):(usize,bool,&[u32])=if lane<4{(lane,false,&SEEDS[lane])}else{
        match lane {
            4=>(3,false,&[2243745751, 574614001, 1424130341, 1020539915]),
            5=>(3,true,&[3971977087, 4149295111, 1747867249, 1013125702]),
            6=>(0,true,&[3394641206, 2452990489, 374626959, 250027854]),
            7=>(2,true,&[92784788, 1184464064, 31854686, 3008898894]),
            _=>unreachable!()
        }
    };
    let seeds=list;
    for &seed in seeds {
        assert_eq!(run(lane,s,seed,false,mixed),run(lane,s,seed,true,mixed),"opening differed beyond expiry mode");
    }
    println!("WOOD_RECOVER_WITNESS {} {} {}",lane,b,seeds.len());
}

use std::cell::RefCell;

#[derive(Default)]
struct ColdTrack {
    paid_opportunities:u64,
    paid_saved:u64,
    real_leaf_photos:u64,
    first_after_cold:Option<u32>,
    evaluated_followup:Option<(u32,bool)>,
}
struct ControlTrace{
    first_look:u32,
    slots:[usize;4],
    tree_tracks:[ColdTrack;4],
}
thread_local! {
    static COLD:RefCell<Option<ControlTrace>>=RefCell::new(None);
}
fn original_slot(u:&Universe,i:usize,slots:&[usize;4])->Option<usize> {
    let t=u.life_trial.as_ref()?;
    let id=t.positions[i]?;
    let r=&t.records[id];
    if r.species!=TreeStem || r.arrival || !r.living() {return None;}
    let parent=r.parent?;
    slots.iter().position(|&seed|seed==parent)
}
pub(crate) fn paid_ordinary_slot(u:&Universe,i:usize,stock:u8,paid:u8) {
    COLD.with(|cell|{
        let mut h=cell.borrow_mut();
        let Some(trace)=h.as_mut() else{return;};
        if let Some(r)=original_slot(u,i,&trace.slots) {
            assert!(u.cells[i].species==TreeStem && stock==1 && paid<=stock);
            trace.tree_tracks[r].paid_opportunities+=1;
            trace.tree_tracks[r].paid_saved+=u64::from(stock-paid);
        }
    });
}
pub(crate) fn leaf_payment(u:&Universe,i:usize,j:usize,before:(u8,u8),after:(u8,u8)) {
    COLD.with(|cell|{
        let mut h=cell.borrow_mut();
        let Some(trace)=h.as_mut() else{return;};
        if let Some(r)=original_slot(u,i,&trace.slots) {
            assert_eq!(u.cells[i].species,Species::TreeLeaf);
            assert_eq!(u.cells[j].species,Species::Steam);
            assert_eq!(u.cells[j].rb,super::super::climate::HUMID_VAPOR);
            assert!(before.1>0&&after.1+1==before.1&&after.0==(before.0+22).min(100));
            let q=&mut trace.tree_tracks[r];
            q.real_leaf_photos+=1;
            if u.simulation_ticks>=trace.first_look&&q.first_after_cold.is_none(){
                q.first_after_cold=Some(u.simulation_ticks);
            }
        }
    });
}
fn track_own_edible_followup(s:&Scenario,ids:&[usize;4]){
    let sprouts=own_sprouts(s,ids);
    COLD.with(|cell| {
        let mut h=cell.borrow_mut(); let trace=h.as_mut().unwrap();
        for (slot,track) in trace.tree_tracks.iter_mut().enumerate() {
            let Some(wake)=track.first_after_cold else{continue;};
            let eta=wake+7*DAY_TICKS;
            if s.u.simulation_ticks<eta||track.evaluated_followup.is_some(){continue;}
            assert!(s.u.simulation_ticks-eta<SAMPLE);
            let id=sprouts[slot].unwrap();
            let the_owner=&s.u.life_trial.as_ref().unwrap().records[id];
            let edible=if !the_owner.living(){false}else{
                let (connected,_,_,_,leaves)=support(s,id); connected && leaves>0
            };
            track.evaluated_followup=Some((s.u.simulation_ticks,edible));
        }
    })
}

fn mixed_opening(s:&mut Scenario) {
    for x in [2,3,8,9,12,13,18,19,22,23,28,29,32,33,37,38] {
        assert_eq!(s.u.cells[s.idx(x,16)].species,Species::Empty);
        s.set_with(x,16,Plant,82,botany::pack(2,1));
    }
    for x in [4,14,24,34] {
        s.set(x,16,Species::Wood);
        s.set_with(x,15,Fungus,52,botany::pack(2,1));
    }
    for x in [8,18,28,37] {s.set(x,15,Mite);}
    s.set(39,16,Predator);
}
thread_local! {
    static MEALS:RefCell<Option<[u64;6]>>=RefCell::new(None);
}
pub(crate) fn typed_meal(consumer:Species,source:Species) {
    MEALS.with(|m| {
        let mut m=m.borrow_mut();
        let Some(z)=m.as_mut() else{return;};
        let k=match (consumer,source){
            (Mite,Plant)=>0,(Mite,Seed)=>1,(Mite,Species::TreeLeaf)=>2,(Mite,TreeSeed)=>3,
            (Mite,Fungus)=>4,(Predator,Mite)=>5,
            other=>panic!("unexpected actual eating record: {:?}",other)
        };
        z[k]+=1;
    });
}
fn edible_supply(s:&Scenario)->[usize;2] {
    let u=&s.u;let t=u.life_trial.as_ref().unwrap();
    let mut queue=Vec::new();
    let mut seen=vec![false;u.cells.len()];
    let mut views=[0usize;2];
    // Distinguish actual accessible high-energy tissue from dormant seed /
    // physical inventory. Same-ID BFS deliberately cannot borrow another
    // original plant's contact, even though physical plants can touch.
    for (i,c) in u.cells.iter().enumerate() {
        if c.species!=Plant {continue;}
        let e=edges(i,s.h,u.cells.len());
        if e[1..].iter().flatten().any(|&j|matches!(u.cells[j].species,Species::Soil|Species::Organic)) {
            queue.push(i);seen[i]=true;
        }
    }
    let mut cursor=0;
    while cursor<queue.len() {
        let i=queue[cursor];cursor+=1;
        let edge=edges(i,s.h,u.cells.len());
        for j in edge.iter().flatten().copied() {
            if u.cells[j].species==Plant && t.positions[i]==t.positions[j] && !seen[j] {
                queue.push(j);seen[j]=true;
            }
        }
        let open=edge.iter().flatten().any(|&j|matches!(u.cells[j].species,
            Species::Empty|Mite));
        if open {
            views[0]+=1;
            views[1]+=usize::from(u.cells[i].ra>=46);
        }
    }
    views
}
fn guilds(s:&Scenario,start:u32)->Value {
    let t=s.u.life_trial.as_ref().unwrap();let u=&s.u;
    let mut n=[0u64;4];let mut live=[0u64;4];let mut ticks=[0u64;4];let mut births=[0u64;4];
    let roles=[Plant,Mite,Fungus,Predator];
    for r in &t.records {
        if r.arrival||r.parent.is_some()||r.birth!=start{continue;}
        let Some(j)=roles.iter().position(|&k|k==r.species)else{continue;};
        n[j]+=1;live[j]+=u64::from(r.living());
        ticks[j]+=u64::from(r.finish.map_or(u.simulation_ticks,|x|x.0)-r.birth);
    }
    for r in &t.records {
        let Some(p)=r.parent else{continue;};
        let q=&t.records[p];
        if r.arrival||q.arrival||q.parent.is_some()||q.birth!=start{continue;}
        let i=match (q.species,r.species) {
            (Plant,Seed)=>0,(Mite,Mite)=>1,(Fungus,Fungus)=>2,(Predator,Predator)=>3,
            _=>continue
        };
        births[i]+=1;
    }
    let m=MEALS.with(|x|x.borrow().unwrap());
    assert_eq!(m[..5].iter().sum::<u64>(),u64::from(u.test_fauna_tally[0]));
    assert_eq!(m[5],u64::from(u.test_fauna_tally[1]));
    json!({"founders":n,"alive":live,"observed":ticks,"directBirths":births,
        "typedActualMeals":m,"grassRootedExposure":edible_supply(s)})
}
