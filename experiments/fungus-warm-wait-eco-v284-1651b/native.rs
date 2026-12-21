//! Paired conditional establishment in genuine native ecology. Only the
//! exact existing producer/consumer model and test-only observations.
use super::*;
use serde_json::{json,Value};
use sha2::{Digest,Sha256};
use std::collections::VecDeque;
use std::{fs,path::PathBuf};

fn digest_bytes(b:&[u8])->String{format!("{:x}",Sha256::digest(b))}
fn v(v:&Value,k:&str)->usize {v[k].as_u64().unwrap() as usize}
fn natural(lane:usize)->(Scenario,Value){
    let dir=PathBuf::from(std::env::var("FUNGUS_WAIT_WORLD_FIXTURE").unwrap());
    let meta:Value=serde_json::from_slice(&fs::read(dir.join("meta.json")).unwrap()).unwrap();
    let n=v(&meta,"size");assert_eq!(n,if (lane-8)%2==0{300}else{450});
    let bytes=fs::read(dir.join("cells.bin")).unwrap();let h=fs::read(dir.join("heat.bin")).unwrap();
    assert_eq!((bytes.len(),h.len()),(4*n*n,2*n*n));
    let cells_digest=digest_bytes(&bytes);assert_eq!(Some(cells_digest.as_str()),meta["cells"].as_str());
    let heat_digest=digest_bytes(&h);assert_eq!(Some(heat_digest.as_str()),meta["heat"].as_str());
    let mut s=Scenario::new(n,n);
    for (i,c) in bytes.chunks_exact(4).enumerate(){
        let species=match c[0]{0=>Species::Empty,1=>Species::Wall,3=>Species::Water,13=>Species::Stone,19=>Seed,22=>Species::Soil,_=>panic!("non-v1 map material")};
        s.u.cells[i]=Cell{species,ra:c[1],rb:c[2],clock:c[3]};
        s.u.temperatures[i]=i16::from_le_bytes([h[i*2],h[i*2+1]]);
    }
    s.u.test_shared_bed=true;
    s.u.seed_initial_simulation(v(&meta,"rngSeed") as u32);
    s.u.restore_simulation_ticks(v(&meta,"startDay") as u32*DAY_TICKS);
    let e=s.u.ecology_stats();
    assert_eq!((e[Plant as usize],e[Mite as usize],e[Fungus as usize],e[Predator as usize]),(0,0,0,0));
    assert_eq!((e[25] as usize,e[26] as usize,e[Seed as usize] as usize),(v(&meta,"water"),v(&meta,"mineral"),v(&meta,"seeds")));
    Trial::start(&mut s.u,false);
    (s,meta)
}
fn faces(i:usize,h:usize,len:usize)->[Option<usize>;4]{
    [(i%h+1<h).then(||i+1),i.checked_sub(h),(i+h<len).then(||i+h),
        if i%h>0{Some(i-1)}else{None}]
}
fn rooted_food(s:&Scenario)->([u32;2],BTreeSet<usize>){
    let u=&s.u;let trial=u.life_trial.as_ref().unwrap();
    let mut conn=vec![false;u.cells.len()];
    let mut path=VecDeque::new();
    for (i,c) in u.cells.iter().enumerate(){
        if c.species==Plant&&faces(i,s.h,u.cells.len())[..3].iter().flatten().any(|&j|
            matches!(u.cells[j].species,Species::Soil|Species::Organic)) {
            assert!(trial.positions[i].is_some());conn[i]=true;path.push_back(i);
        }
    }
    let mut counts=[0,0];let mut visible=BTreeSet::new();
    while let Some(i)=path.pop_front(){
        let neighbors=faces(i,s.h,u.cells.len());
        if neighbors.iter().flatten().any(|&j|matches!(u.cells[j].species,Species::Empty|Mite|Fungus)){
            counts[0]+=1;counts[1]+=u32::from(u.cells[i].ra>=46);
            if u.cells[i].ra>=46 {visible.insert(trial.positions[i].unwrap());}
        }
        for j in neighbors.iter().flatten().copied(){
            if !conn[j]&&u.cells[j].species==Plant&&trial.positions[i]==trial.positions[j]{
                conn[j]=true;path.push_back(j);
            }
        }
    }
    (counts,visible)
}
fn initial_fingerprint(s:&Scenario)->String {
    let u=&s.u;let t=u.life_trial.as_ref().unwrap();
    let raw=json!({"ticks":u.simulation_ticks,"cells":u.cells,"temperatures":u.temperatures,
        "birth":u.birth,"winds":u.winds,"burns":u.burns,"rng":u.simulation_random_state(),"weather":u.weather_checkpoint(),
        "positions":t.positions,"living":t.records,"physical_water":u.ecology_water_ledger(),"sharedBed":u.shared_bed_checkpoint()});
    digest_bytes(&serde_json::to_vec(&raw).unwrap())
}
fn guild(s:&Scenario,t0:u32)->Value{
    let t=s.u.life_trial.as_ref().unwrap();
    let mut founders=[0u32;4];let mut ages=[0u64;4];let mut lives=[0u32;4];
    let mut births=[0u32;4];let mut appeared=[0u32;4];let mut immigrant_alive=[0u32;4];
    let roles=[Plant,Mite,Fungus,Predator];
    for a in &t.records{
        if a.arrival && a.parent.is_none() {
            if let Some(i)=roles.iter().position(|&k|k==a.species) {appeared[i]+=1;immigrant_alive[i]+=u32::from(a.living());}
            continue;
        }
        if let Some(parent)=a.parent {
            let p=&t.records[parent];
            if p.arrival||p.parent.is_some()||p.birth!=t0||a.arrival {continue;}
            let i=match(p.species,a.species){
                (Plant,Seed)=>0,(Mite,Mite)=>1,(Fungus,Fungus)=>2,(Predator,Predator)=>3,_=>continue
            };
            births[i]+=1;
        }else if !a.arrival&&a.birth==t0{
            if let Some(i)=roles.iter().position(|&k|k==a.species) {
                founders[i]+=1;lives[i]+=u32::from(a.living());
                ages[i]+=u64::from(a.finish.map_or(s.u.simulation_ticks,|z|z.0)-a.birth);
            }
        }
    }
    json!({"founders":founders,"originalAlive":lives,"originalObserved":ages,
        "originalDirectBirths":births,"arrivals":appeared,"immigrantAlive":immigrant_alive})
}

use std::cell::RefCell;
use std::collections::{BTreeMap,BTreeSet};

#[derive(Default)]
struct Fungal {
    first_eligible:Option<u32>, potential:u32, saved:u32, paid:u32,
    first_saved:Option<(u32,usize,u8,u8)>, last_saved:Option<u32>,
    digest:Vec<(u32,usize,usize,u8,u8)>,
}
#[derive(Default)]
struct Capture {meals:[u64;6], fungi:BTreeMap<usize,Fungal>, seen_fed_child:BTreeSet<usize>}
thread_local!{static MON:RefCell<Option<Capture>>=RefCell::new(None);}

pub(crate) fn record_actual_meal(u:&Universe,i:usize,b:Species) {
    MON.with(|m|{
        let mut q=m.borrow_mut();let Some(q)=q.as_mut() else{return;};
        let c=u.cells[i].species;
        let k=match(c,b){
            (Mite,Plant)=>0,(Mite,Seed)=>1,(Mite,Species::TreeLeaf)=>2,(Mite,TreeSeed)=>3,
            (Mite,Fungus)=>4,(Predator,Mite)=>5,k=>panic!("unexpected native actual meal {k:?}")
        };
        q.meals[k]+=1;
    });
}
pub(crate) fn record_wait(u:&Universe,i:usize,energy:u8,wet:u8,normal:u8,actual:u8) {
    MON.with(|m|{
        let mut q=m.borrow_mut();let Some(q)=q.as_mut() else{return;};
        let trial=u.life_trial.as_ref().unwrap();
        let who=trial.positions[i].expect("untracked original fungal tissue");
        assert_eq!((u.cells[i].species,trial.records[who].species),(Fungus,Fungus));
        assert!((1..=20).contains(&energy)&&wet>0&&actual<=normal&&normal<=1);
        let o=q.fungi.entry(who).or_default();let t=u.simulation_ticks;
        o.first_eligible.get_or_insert(t);
        o.potential+=u32::from(normal);o.paid+=u32::from(actual);
        if actual<normal {
            o.saved+=1;o.first_saved.get_or_insert((t,i,energy,wet));
            o.last_saved=Some(t);
        }
    });
}
pub(crate) fn record_digest(u:&Universe,i:usize,j:usize,kind:u8,before:u8,after:u8) {
    if after<=before {return;}
    MON.with(|m|{
        let mut q=m.borrow_mut();let Some(q)=q.as_mut() else{return;};
        let trial=u.life_trial.as_ref().unwrap();
        let who=trial.positions[i].expect("untracked feeding fungal tissue");
        assert_eq!(trial.records[who].species,Fungus);
        assert_eq!(u.cells[j].species,Species::Organic);
        assert!(kind==0||kind==1);
        q.fungi.entry(who).or_default().digest.push((u.simulation_ticks,i,j,kind,after-before));
    });
}

fn frozen()->Value{serde_json::from_str(include_str!("fungus_wait_frozen.json")).unwrap()}
fn fixture(lane:usize,off:bool)->(Scenario,Value) {
    if lane<8 {
        let f=frozen()["mixed"][lane].clone();
        let mut s=seasonal_basin_layout(v(&f,"simulationSeed") as u32,off,v(&f,"start") as u32,true);
        s.u.test_shared_bed=true;
        let c=guild(&s,v(&f,"start") as u32);
        assert_eq!(c["founders"],json!([25,4,4,1]));
        (s,f)
    } else {
        assert!(!off);
        let (s,f)=natural(lane);
        let exp=frozen()["maps"][lane-8].clone();
        assert_eq!(f["rngSeed"],exp["simulationSeed"]);
        assert_eq!(f["size"],exp["n"]);
        assert_eq!(f["seed"],exp["mapSeed"]);
        assert_eq!(f["habitat"],exp["habitat"]);
        assert_eq!(s.u.simulation_ticks,v(&exp,"start") as u32);
        (s,f)
    }
}

fn edible_later(u:&Universe,owners:BTreeSet<usize>,seen:&mut BTreeSet<usize>,t0:u32) {
    let t=u.life_trial.as_ref().unwrap();
    for id in owners {
        let r=&t.records[id];
        assert!(r.living()&&r.species==Plant);
        if u.simulation_ticks-r.birth<7*DAY_TICKS || r.arrival {continue;}
        // Parent is the actual Seed, itself committed by a real non-immigrant Plant.
        let Some(seed)=r.parent else {continue;};
        let g=&t.records[seed];
        if g.species!=Seed || g.arrival {continue;}
        let Some(parent)=g.parent else{continue;};
        let f=&t.records[parent];
        if f.species==Plant && f.birth>=t0 && !f.arrival {seen.insert(id);}
    }
}

fn watch_run(lane:usize,off:bool,days:u32,observe:bool,emit:bool)->(String,Vec<String>) {
    let (mut s,recipe)=fixture(lane,off);
    assert!(s.u.test_generous_ecology&&s.u.test_root_contiguous_reach&&s.u.test_partial_leaf_grazing&&s.u.test_shared_bed);
    assert_eq!(s.u.life_trial.as_ref().unwrap().no_expiry,off);
    let t0=s.u.simulation_ticks;
    let e=s.u.ecology_stats();let (w,n)=(e[25],e[26]);
    let input=initial_fingerprint(&s);
    let mut precise=Vec::new();
    let mut later=BTreeSet::new();
    if observe {assert!(MON.with(|m|m.borrow_mut().replace(Capture::default()).is_none()));}
    if emit {println!("FUNGUS_WAIT_OPEN {}",json!({"lane":lane,"ageOff":off,"input":input,"days":days,"start":t0,
        "w":s.w,"h":s.h,"budget":[w,n],"initial":guild(&s,t0),"recipe":recipe}));}
    for day in 0..=days {
        if day>0{s.run(DAY_TICKS);}
        let t=s.u.life_trial.as_ref().unwrap();t.audit(&s.u);
        let e=s.u.ecology_stats();let physical=s.u.ecology_water_ledger();
        assert_eq!((e[25],e[26],physical.iter().copied().sum::<u32>()),(w,n,w));
        assert_eq!(s.u.simulation_ticks,t0+day*DAY_TICKS);
        if !emit {precise.push(initial_fingerprint(&s));}
        if let Some(now)=MON.with(|m|m.borrow().as_ref().map(|x|x.meals)) {
            assert_eq!((now[..5].iter().sum::<u64>(),now[5]),
                (u64::from(s.u.test_fauna_tally[0]),u64::from(s.u.test_fauna_tally[1])));
            let (food,owners)=rooted_food(&s);edible_later(&s.u,owners,&mut later,t0);
            MON.with(|m| {
                let mut b=m.borrow_mut(); let q=b.as_mut().unwrap();
                let fed:Vec<_>=q.fungi.iter().filter_map(|(&id,a)| {
                    let row=&t.records[id];
                    (row.living()&&row.parent.is_some()&&!row.arrival&&!a.digest.is_empty()&&
                     s.u.simulation_ticks-row.birth>=DAY_TICKS).then_some(id)
                }).collect();
                q.seen_fed_child.extend(fed);
            });
            if emit {println!("FUNGUS_WAIT_DAY {}",json!({"lane":lane,"ageOff":off,"day":day,"time":s.u.simulation_ticks,
                "budget":[w,n],"waterPhases":physical,"guild":guild(&s,t0),"stock":[e[Plant as usize],e[Mite as usize],e[Predator as usize],e[Fungus as usize]],
                "meals":now,"native":s.u.test_fauna_tally,"rooted":food,"trueEdibleAtLeast7":later.len()}));}
        }
    }
    let tr=s.u.life_trial.as_ref().unwrap();let end=s.u.simulation_ticks;
    let proof=s.u.grass_seed_birth_observation();
    let actual=tr.records.iter().filter(|r|r.species==Seed&&!r.arrival&&r.parent.is_some_and(|id|tr.records[id].species==Plant)).count();
    assert_eq!(actual,proof[1..].chunks_exact(3).map(|c|c[1] as usize+c[2] as usize).sum::<usize>());
    if observe {
        let q=MON.with(|m|m.borrow_mut().take().unwrap());
        if emit {
            for (id,entry) in tr.records.iter().enumerate().filter(|(_,r)|r.species==Fungus){
                let x=q.fungi.get(&id);
                let last=entry.finish.map_or(end,|p|p.0);
                assert!(last>=entry.birth);
                if let Some(o)=x {
                    assert_eq!(o.potential,o.saved+o.paid);
                    assert!(o.digest.iter().all(|r|(entry.birth..=last).contains(&r.0)));
                }
                println!("FUNGUS_WAIT_COLONY {}",json!({"lane":lane,"ageOff":off,"id":id,"birth":entry.birth,
                    "arrival":entry.arrival,"parent":entry.parent,"end":entry.finish,"alive":entry.living(),
                    "observed":last-entry.birth,"firstEligible":x.and_then(|p|p.first_eligible),
                    "firstSaved":x.and_then(|p|p.first_saved),"lastSaved":x.and_then(|p|p.last_saved),
                    "potential":x.map_or(0,|p|p.potential),"paid":x.map_or(0,|p|p.paid),"saved":x.map_or(0,|p|p.saved),
                    "meals":x.map(|p|p.digest.as_slice()).unwrap_or(&[]),
                    "fedChildSampledAtLeast1":q.seen_fed_child.contains(&id)}));
            }
            println!("FUNGUS_WAIT_CLOSE {}",json!({"lane":lane,"ageOff":off,"days":days,"end":end,"output":initial_fingerprint(&s),
                "trueNonImmigrantSeeds":actual,"trueEdibleAtLeast7":later.len(),"realObservedFungusF1Food":q.seen_fed_child.len(),
                "naturalArrivals":s.u.natural_colony_arrivals()}));
        }
    }
    (input,precise)
}

#[test]
#[ignore]
fn independent_fungal_wait_paired_witness() {
    let lane=std::env::var("FUNGUS_WAIT_LANE").unwrap().parse::<usize>().unwrap();
    assert!(lane<12);
    println!("FUNGUS_WAIT_START {}",lane);
    if lane==0 {
        for off in [false,true] {
            assert_eq!(watch_run(lane,off,8,false,false),watch_run(lane,off,8,true,false),
                "test-only read observations altered the ecology state");
        }
        println!("FUNGUS_WAIT_PARITY on_off_exact_both_modes_day0_through_day8");
    }
    watch_run(lane,false,28,true,true);
    if lane<8 {watch_run(lane,true,28,true,true);}
    println!("FUNGUS_WAIT_COMPLETE {}",lane);
}
