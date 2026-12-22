use super::*;
use serde_json::{json,Value};
use sha2::{Digest,Sha256};
use std::cell::RefCell;
use std::collections::{BTreeSet,VecDeque};
use std::{env,fs,path::PathBuf};
const DAY:u32=crate::climate::DAY_TICKS;
const END:u32=42;
thread_local!{static MEALS:RefCell<Option<[u32;6]>>=const{RefCell::new(None)};}
pub(crate) fn bite(a:Species,b:Species){
    use Species::*;
    let i=match (a,b){(Mite,Plant)=>0,(Mite,Seed)=>1,(Mite,Fungus)=>2,(Mite,TreeLeaf)=>3,
        (Mite,TreeSeed)=>4,(Predator,Mite)=>5,_=>return};
    MEALS.with(|m|{if let Some(ref mut v)=*m.borrow_mut(){v[i]+=1;}});
}
fn edges(i:usize,h:usize,len:usize)->[Option<usize>;4]{
    [if i%h+1<h{Some(i+1)}else{None},i.checked_sub(h),
     if i+h<len{Some(i+h)}else{None},if i%h>0{Some(i-1)}else{None}]
}
fn rooted_food(s:&Scenario)->(BTreeSet<usize>,BTreeSet<usize>,u32) {
    use Species::*;
    let u=&s.u;let t=u.life_trial.as_ref().unwrap();let mut visited=vec![false;u.cells.len()];let mut q=VecDeque::new();
    for (i,c) in u.cells.iter().enumerate(){
        if c.species==Plant && edges(i,s.h,u.cells.len())[..3].iter().flatten().any(|&j|
           matches!(u.cells[j].species,Soil|Organic)){
            visited[i]=true;q.push_back(i);
        }
    }
    let mut owners=BTreeSet::new();let mut food=BTreeSet::new();let mut edible=0;
    while let Some(i)=q.pop_front(){
        let owner=t.positions[i].expect("rooted true owner");
        owners.insert(owner);let n=edges(i,s.h,u.cells.len());
        if u.cells[i].ra>=46&&n.iter().flatten().any(|&j|matches!(u.cells[j].species,Empty|Mite|Fungus)){
            food.insert(owner);edible+=1;
        }
        for j in n.iter().flatten().copied(){
            if !visited[j]&&u.cells[j].species==Plant&&t.positions[j]==Some(owner) {
                visited[j]=true;q.push_back(j);
            }
        }
    }
    (owners,food,edible)
}
fn digest(u:&Universe)->String{
    let v=json!({"cells":u.cells,"temp":u.temperatures,"birth":u.birth,"wind":u.winds,"burn":u.burns,
      "tick":u.simulation_ticks,"rng":u.simulation_random_state(),"weather":u.weather_checkpoint(),
      "track":u.life_trial,"sharedBed":u.shared_bed_checkpoint(),
      "animalBirth":u.animal_birth_observation(),"grassBirth":u.grass_seed_birth_observation(),
      "germ":u.grass_germination_observation(),"arrivals":u.natural_colony_arrivals()});
    format!("{:x}",Sha256::digest(serde_json::to_vec(&v).unwrap()))
}
fn physical_open()->(Scenario,Value){
    use Species::*;
    let p=PathBuf::from(env::var("R125_LAYOUT").unwrap());
    let m:Value=serde_json::from_slice(&fs::read(p.join("meta.json")).unwrap()).unwrap();
    let b=fs::read(p.join("cells.bin")).unwrap();let heat=fs::read(p.join("heat.bin")).unwrap();
    let n=m["n"].as_u64().unwrap() as usize;
    assert!(m["valid"].as_bool().unwrap());
    assert_eq!((b.len(),heat.len()),(4*n*n,2*n*n));
    assert_eq!(m["cells"],json!(format!("{:x}",Sha256::digest(&b))));
    assert_eq!(m["sameHeat"],json!(format!("{:x}",Sha256::digest(&heat))));
    let mut s=Scenario::new(n,n);
    for (i,c) in b.chunks_exact(4).enumerate(){
        let species=match c[0]{0=>Species::Empty,1=>Species::Wall,2=>Species::Sand,3=>Species::Water,
            13=>Species::Stone,19=>Species::Seed,22=>Species::Soil,23=>Species::Organic,
            _=>panic!("nonopening material")};
        s.u.cells[i]=Cell{species,ra:c[1],rb:c[2],clock:c[3]};
        s.u.temperatures[i]=i16::from_le_bytes([heat[i*2],heat[i*2+1]]);
    }
    let arm=m["arm"].as_str().unwrap();
    for pocket in m["pockets"].as_array().unwrap(){
        for t in pocket.as_array().unwrap(){
            let i=t["i"].as_u64().unwrap() as usize/4;
            let role=match arm{"v1"=>Empty,"litter"=>Organic,"soil"=>Soil,_=>panic!("invalid arm")};
            assert_eq!(s.u.cells[i].species,role);
            assert_eq!(s.u.cells[i+1].species,Soil);assert!(s.u.temperatures[i+1]>0);
            if arm=="litter"{assert_eq!(s.u.cells[i].ra,crate::botany::pack(2,3));}
            if arm=="soil"{assert_eq!((s.u.cells[i].ra,s.u.cells[i].rb),(3,2));}
        }
    }
    s.u.test_shared_bed=true;
    s.u.seed_initial_simulation(m["evolution"].as_u64().unwrap() as u32);
    s.u.restore_simulation_ticks(m["tick"].as_u64().unwrap() as u32);
    let v=s.u.ecology_stats();
    assert_eq!([v[25],v[26],v[Seed as usize],v[Water as usize],v[Organic as usize]].map(u64::from),
       [m["start"]["W"].as_u64().unwrap(),m["start"]["N"].as_u64().unwrap(),m["openedSeeds"].as_u64().unwrap(),
       m["start"]["liquid"].as_u64().unwrap(),m["start"]["organicCells"].as_u64().unwrap()]);
    Trial::start(&mut s.u,false);
    (s,m)
}
fn largest_liquid(s:&Scenario)->u32 {
    let n=s.u.cells.len();let mut visited=vec![false;n];let mut top=0;
    for first in 0..n{
        if visited[first]||s.u.cells[first].species!=Species::Water{continue;}
        visited[first]=true;let mut q=vec![first];let mut pos=0;
        while pos<q.len(){
            for j in edges(q[pos],s.h,n).iter().flatten().copied(){
                if !visited[j]&&s.u.cells[j].species==Species::Water{visited[j]=true;q.push(j);}
            }
            pos+=1;
        }
        top=top.max(q.len() as u32);
    }
    top
}

#[test]
#[ignore]
fn r125_three_initial_resources_same_native_ecology(){
    use Species::*;
    let (mut s,m)=physical_open();
    MEALS.with(|x|*x.borrow_mut()=Some([0;6]));
    let tick0=s.u.simulation_ticks();let dims=[s.w,s.h];
    let opening_rng=s.u.simulation_random_state();
    let open_roster:BTreeSet<_>=s.u.life_trial.as_ref().unwrap().records.iter().enumerate().map(|(i,a)|{
        assert_eq!((a.species,a.birth,a.parent,a.arrival),(Seed,tick0,None,false));i}).collect();
    assert_eq!(open_roster.len(),m["openedSeeds"].as_u64().unwrap() as usize);
    let mut days=Vec::new();let mut actual_roots=BTreeSet::new();let mut open4=BTreeSet::new();
    let mut retained12=BTreeSet::new();let mut edible12=BTreeSet::new();
    let mut durable=Vec::new();let mut repeated=BTreeSet::new();
    let input=s.u.ecology_stats();let wn=[input[25],input[26]];
    for d in 0..=END{
        if d>0{s.run(DAY);}
        let (roots,food,count)=rooted_food(&s);
        let u=&s.u;let t=u.life_trial.as_ref().unwrap();let q=u.ecology_stats();
        assert!(!t.no_expiry);assert_eq!([q[25],q[26]],wn);t.audit(u);
        let tick=u.simulation_ticks();
        let mut true_seeds=BTreeSet::new();let mut true_seeds_from_open=BTreeSet::new();
        let mut wild=0;let mut true_mite_brood=0;
        let physical_open_born = |i:usize|->bool {
            let r=&t.records[i];
            r.species==Plant && !r.arrival && r.parent.is_some_and(|p|open_roster.contains(&p))
        };
        for (i,r) in t.records.iter().enumerate(){
            if r.birth<tick0{continue;}
            if physical_open_born(i){
                if d<=4&&roots.contains(&i){actual_roots.insert(i);}
                if d==4&&roots.contains(&i){open4.insert(i);}
                if d==12&&open4.contains(&i)&&roots.contains(&i){
                    retained12.insert(i);if food.contains(&i){edible12.insert(i);}
                }
            }
            if r.species==Seed{
                if r.arrival{wild+=1;continue;}
                if let Some(k)=r.parent{if t.records[k].species==Plant{
                    true_seeds.insert(i);if physical_open_born(k){true_seeds_from_open.insert(i);}
                }}
            }
            if r.species==Mite&&!r.arrival&&r.parent.is_some_and(|p|t.records[p].species==Mite){true_mite_brood+=1;}
        }
        for &k in &roots{
           let r=&t.records[k];if r.species!=Plant || r.arrival || r.birth>tick0+35*DAY||
              !(7*DAY..8*DAY).contains(&tick.saturating_sub(r.birth)){continue;}
           if let Some(p)=r.parent{
             if true_seeds_from_open.contains(&p){
                assert!(repeated.insert(k));
                let mother=t.records[p].parent.unwrap();let original=t.records[mother].parent.unwrap();
                durable.push(json!([k,p,r.birth,tick,food.contains(&k),mother,original,t.records[p].birth]));
             }
           }
        }
        days.push(json!({"d":d,"tick":tick,"hash":digest(u),"rootedEdibleCells":count,"rootedOwners":roots.len(),
          "openFirst4EverRoot":actual_roots.len(),"openAt4Root":open4.len(),"openAt4RootRetainedD12":retained12.len(),
          "openAt4RootEdibleD12":edible12.len(),"paidAllPlantSeeds":true_seeds.len(),"paidSeedsFromOriginalG1":true_seeds_from_open.len(),
          "arrivingSeedsNotFromParents":wild,"mites":q[Mite as usize],"fungi":q[Fungus as usize],"actualMiteOffspring":true_mite_brood,
          "liquidCells":q[Water as usize],"largestWater":largest_liquid(&s),"wn":wn,
          "meals":MEALS.with(|p|(*p.borrow()).unwrap()),"realColonyArrivals":u.natural_colony_arrivals()}));
    }
    let end=s.u.simulation_ticks();
    let original_plants:Vec<_>=s.u.life_trial.as_ref().unwrap().records.iter().enumerate().filter_map(|(i,r)|{
      let p=r.parent?;if r.species!=Plant||r.arrival||!open_roster.contains(&p){return None;}
      let death=r.finish.map(|(t,_)|t);Some(json!([i,p,r.birth,death.unwrap_or(end),death.is_none()]))
    }).collect();
    let report=json!({"layout":m,"dims":dims,"days":days,"normalAges":true,"registeredInitialSeeds":open_roster,
        "originalSeedPlantsAtD4":open4,"sameAt12":retained12,"sameEdibleAt12":edible12,
        "g2RealRootedAtSeven":durable,"inputWN":wn,"openingRng":opening_rng,"originalPlants":original_plants});
    fs::write(env::var("R125_EVENTS").unwrap(),format!("{}\n",serde_json::to_string(&report).unwrap())).unwrap();
    println!("R125_NATIVE {}",json!({"arm":report["layout"]["arm"],"case":report["layout"]["label"],"waterN":wn,"days":END+1}));
    MEALS.with(|x|*x.borrow_mut()=None);
}
