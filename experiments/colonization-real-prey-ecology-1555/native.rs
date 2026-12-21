//! Paired conditional establishment in genuine native ecology. Only the
//! exact existing producer/consumer model and test-only observations.
use super::*;
use serde_json::{json,Value};
use sha2::{Digest,Sha256};
use std::collections::VecDeque;
use std::{fs,path::PathBuf};

fn digest_bytes(b:&[u8])->String{format!("{:x}",Sha256::digest(b))}
fn mixed_grove(rng:u32,start:u32)->Scenario{
    let mut s=Scenario::new(40,25);
    s.u.seed_initial_simulation(rng);
    s.soil(0,17,40,24,5,8);
    for x in 0..40{s.set(x,24,Species::Wall);}
    for x in [6,16,26,36]{s.set(x,16,TreeSeed);}
    for x in [2,3,8,9,12,13,18,19,22,23,28,29,32,33,37,38]{
        s.set_with(x,16,Plant,82,botany::pack(2,1));
    }
    for x in [4,14,24,34] {
        s.set(x,16,Species::Wood);
        s.set_with(x,15,Fungus,52,botany::pack(2,1));
    }
    for x in [8,18,28,37]{s.set(x,15,Mite);}
    s.u.restore_simulation_ticks(start);
    s.u.test_shared_bed=true;
    Trial::start(&mut s.u,false);
    s
}
fn v(v:&Value,k:&str)->usize {v[k].as_u64().unwrap() as usize}
fn natural(lane:usize)->(Scenario,Value){
    let dir=PathBuf::from(std::env::var("COLONY_WORLD_FIXTURE").unwrap());
    let meta:Value=serde_json::from_slice(&fs::read(dir.join("meta.json")).unwrap()).unwrap();
    let n=v(&meta,"size");assert_eq!(n,if (lane-6)%2==0{300}else{450});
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
fn start(lane:usize)->(Scenario,u32,Value){
    match lane{
        0|1=>{
            let mut s=seasonal_basin_layout(8,false,20*DAY_TICKS,false);
            s.u.test_shared_bed=lane==1;
            (s,50,json!({"kind":"knownAutumn8","engineRngSeed":8,"productionSharedBed":lane==1}))
        }
        2..=5=>{
            const FOUR:[(u32,u32);4]=[(4281490869, 0), (2015791296, 10), (1358750495, 10), (3152495650, 20)];
            let (seed,start)=FOUR[lane-2];
            (mixed_grove(seed,start*DAY_TICKS),38,json!({"kind":"freshOccupiedGrove","engineRngSeed":seed,"startDay":start}))
        }
        6..=9=>{let (s,m)=natural(lane);(s,35,m)}
        _=>unreachable!(),
    }
}
fn faces(i:usize,h:usize,len:usize)->[Option<usize>;4]{
    [(i%h+1<h).then(||i+1),i.checked_sub(h),(i+h<len).then(||i+h),
        if i%h>0{Some(i-1)}else{None}]
}
fn rooted_food(s:&Scenario)->[u32;2]{
    let u=&s.u;let trial=u.life_trial.as_ref().unwrap();
    let mut conn=vec![false;u.cells.len()];
    let mut path=VecDeque::new();
    for (i,c) in u.cells.iter().enumerate(){
        if c.species==Plant&&faces(i,s.h,u.cells.len())[..3].iter().flatten().any(|&j|
            matches!(u.cells[j].species,Species::Soil|Species::Organic)) {
            assert!(trial.positions[i].is_some());conn[i]=true;path.push_back(i);
        }
    }
    let mut counts=[0,0];
    while let Some(i)=path.pop_front(){
        let neighbors=faces(i,s.h,u.cells.len());
        if neighbors.iter().flatten().any(|&j|matches!(u.cells[j].species,Species::Empty|Mite|Fungus)){
            counts[0]+=1;counts[1]+=u32::from(u.cells[i].ra>=46);
        }
        for j in neighbors.iter().flatten().copied(){
            if !conn[j]&&u.cells[j].species==Plant&&trial.positions[i]==trial.positions[j]{
                conn[j]=true;path.push_back(j);
            }
        }
    }
    counts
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
#[test]
#[ignore]
fn paired_real_colony_food_and_producer_outcomes(){
    let id=std::env::var("COLONY_LANE").unwrap().parse::<usize>().unwrap();
    let (mut s,days,recipe)=start(id);
    assert!(s.u.test_generous_ecology&&s.u.test_root_contiguous_reach&&s.u.test_partial_leaf_grazing);
    assert!(!s.u.life_trial.as_ref().unwrap().no_expiry);
    assert!(MON.with(|m|m.borrow_mut().replace(Capture::default()).is_none()));
    let t0=s.u.simulation_ticks;
    let e=s.u.ecology_stats();
    let (w,n)=(e[25],e[26]);
    println!("COLONY_SWEEP_OPEN {}",json!({"lane":id,"input":initial_fingerprint(&s),
        "ticks":t0,"days":days,"w":s.w,"h":s.h,"material":[w,n],"recipe":recipe,
        "productionSharedBed":s.u.test_shared_bed,"initialGuilds":guild(&s,t0)}));
    for day in 0..=days{
        if day>0{s.run(DAY_TICKS);}
        let t=s.u.life_trial.as_ref().unwrap();
        t.audit(&s.u);
        let e=s.u.ecology_stats();let physical=s.u.ecology_water_ledger();
        assert_eq!((e[25],e[26],physical.iter().copied().sum::<u32>()),(w,n,w));
        let now=MON.with(|m|m.borrow().as_ref().unwrap().meals);
        assert_eq!((now[..5].iter().sum::<u64>(),now[5]),(u64::from(s.u.test_fauna_tally[0]),u64::from(s.u.test_fauna_tally[1])));
        assert_eq!(s.u.simulation_ticks,t0+day*DAY_TICKS);
        let seed_observations=s.u.grass_seed_birth_observation();
        let all_real_seeds=seed_observations[1..].chunks_exact(3).map(|row|u64::from(row[1])+u64::from(row[2])).sum::<u64>();
        println!("COLONY_SWEEP_DAY {}",json!({"lane":id,"day":day,"ticks":s.u.simulation_ticks,
          "material":[w,n],"waterPhases":physical,"guild":guild(&s,t0),
          "rootedExposedFood":rooted_food(&s),"foodMeals":now,
          "realSeedEvents":all_real_seeds,"seedWindow":[seed_observations[1],seed_observations[seed_observations.len()-3]],
          "physicalStocks":[e[Plant as usize],e[Mite as usize],e[Fungus as usize],e[Predator as usize]]}));
    }
    let captured=MON.with(|m|m.borrow_mut().take().unwrap());
    let trial=s.u.life_trial.as_ref().unwrap();
    assert_eq!(captured.arrived.len(),trial.records.iter().filter(|r|r.species==Predator&&r.arrival&&r.parent.is_none()).count());
    let end=s.u.simulation_ticks;
    for r in captured.arrived {
        let who=&trial.records[r.id];let did=captured.pred_meals.get(&r.id);
        assert_eq!((who.arrival,who.species,who.parent,who.birth),(true,Predator,None,r.tick));
        let terminal=who.finish.map_or(end,|z|z.0);
        if let Some(f)=did {assert!(f.first.is_some_and(|start|start>=r.tick&&start<=terminal));}
        println!("COLONY_SWEEP_REAL_ARRIVAL {}",json!({"lane":id,"id":r.id,"ticks":r.tick,"position":r.site,
            "firstFood":did.and_then(|f|f.first),"realFood":did.map_or(0,|f|f.n),
            "adjacentMites":r.adjacent,"end":who.finish,"observed":terminal-r.tick,
            "observed7":terminal-r.tick>=7*DAY_TICKS,"original":false,"parent":null}));
    }
    let seed_events=s.u.grass_seed_birth_observation();
    let from_engine=seed_events[1..].chunks_exact(3).map(|row|u64::from(row[1])+u64::from(row[2])).sum::<u64>();
    let physical_parent_seeds=trial.records.iter().filter(|r|r.species==Seed&&!r.arrival&&
        r.parent.is_some_and(|i|trial.records[i].species==Plant)).count() as u64;
    assert_eq!(physical_parent_seeds,from_engine);
    println!("COLONY_SWEEP_CLOSED {}",json!({"lane":id,"ticks":end,"output":initial_fingerprint(&s),
        "days":days,"trueNonImmigrantGrassSeeds":physical_parent_seeds,"independentObservedGrassSeeds":from_engine}));
}

use std::cell::RefCell;
use std::collections::BTreeMap;

#[derive(Clone)]
struct Entry {id:usize,tick:u32,site:usize,adjacent:u8}
#[derive(Default)]
struct Feed {first:Option<u32>,n:u32}
#[derive(Default)]
struct Capture {arrived:Vec<Entry>,pred_meals:BTreeMap<usize,Feed>,meals:[u64;6]}
thread_local!{static MON:RefCell<Option<Capture>>=RefCell::new(None);}

pub(crate) fn record_actual_predator_arrival(u:&Universe,site:usize) {
    MON.with(|m|{
        let mut q=m.borrow_mut();let Some(q)=q.as_mut() else{return;};
        let t=u.life_trial.as_ref().unwrap();
        let id=t.positions[site].unwrap();let r=&t.records[id];
        assert_eq!((r.species,r.arrival,r.parent,r.birth),(Predator,true,None,u.simulation_ticks));
        assert_eq!(u.cells[site].species,Predator);
        assert!(q.arrived.last().map_or(true,|a|a.id<id));
        let h=u.height as usize;
        let (x,y)=((site/h) as i32,(site%h) as i32);
        let mut n=0;
        for xx in (x-1).max(0)..=(x+1).min(u.width-1) {
          for yy in (y-1).max(0)..=(y+1).min(u.height-1) {
           if (xx!=x||yy!=y)&&u.cells[u.get_index(xx,yy)].species==Mite {n+=1;}
          }
        }
        q.arrived.push(Entry{id,tick:u.simulation_ticks,site,adjacent:n});
    });
}
pub(crate) fn record_actual_meal(u:&Universe,i:usize,b:Species) {
    MON.with(|m|{
        let mut q=m.borrow_mut();let Some(q)=q.as_mut() else{return;};
        let c=u.cells[i].species;
        let ix=match(c,b){
            (Mite,Plant)=>0,(Mite,Seed)=>1,(Mite,Species::TreeLeaf)=>2,(Mite,TreeSeed)=>3,
            (Mite,Fungus)=>4,(Predator,Mite)=>5,k=>panic!("unexpected native actual meal {k:?}")
        };
        q.meals[ix]+=1;
        if c==Predator {
            let t=u.life_trial.as_ref().unwrap();let idx=t.positions[i].unwrap();
            let o=&t.records[idx];
            assert_eq!(o.species,Predator);
            if o.arrival {
                let f=q.pred_meals.entry(idx).or_default();
                if f.first.is_none(){f.first=Some(u.simulation_ticks);}
                f.n+=1;
            }
        }
    });
}
