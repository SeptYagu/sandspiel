use super::*;
use serde_json::{Value,json};
use sha2::{Digest,Sha256};
use std::{cell::RefCell,collections::{BTreeMap,BTreeSet,VecDeque},env,fs,path::PathBuf};
const DAY:u32=crate::climate::DAY_TICKS;
thread_local!{static REAL_MEALS:RefCell<Option<[u32;6]>>=const{RefCell::new(None)};}
pub(crate) fn meal(a:Species,b:Species){
 use Species::*;
 let k=match(a,b){(Mite,Plant)=>0,(Mite,Seed)=>1,(Mite,Fungus)=>2,(Mite,TreeLeaf)=>3,(Mite,TreeSeed)=>4,
   (Predator,Mite)=>5,_=>return};
 REAL_MEALS.with(|p|{if let Some(t)=p.borrow_mut().as_mut(){t[k]+=1;}});
}
fn faces(i:usize,h:usize,len:usize)->[Option<usize>;4]{
    [if i%h+1<h{Some(i+1)}else{None},i.checked_sub(h),
     if i+h<len{Some(i+h)}else{None},if i%h>0{Some(i-1)}else{None}]
}
fn rooted_food(s:&Scenario)->(BTreeSet<usize>,BTreeSet<usize>,u32) {
    use Species::*;
    let u=&s.u; let r=u.life_trial.as_ref().unwrap();
    let mut seen=vec![false;u.cells.len()];let mut q=VecDeque::new();
    for (i,c) in u.cells.iter().enumerate(){
        if c.species==Plant&&faces(i,s.h,u.cells.len())[..3].iter().flatten().any(|&j|matches!(u.cells[j].species,Soil|Organic)){
            seen[i]=true;q.push_back(i);
        }
    }
    let mut rooted=BTreeSet::new();let mut food=BTreeSet::new();let mut cells=0;
    while let Some(i)=q.pop_front(){
      let owner=r.positions[i].expect("real rooted owner");rooted.insert(owner);
      let n=faces(i,s.h,u.cells.len());
      if u.cells[i].ra>=46 && n.iter().flatten().any(|&j|matches!(u.cells[j].species,Empty|Mite|Fungus)){
          food.insert(owner);cells+=1;
      }
      for j in n.iter().flatten().copied(){
        if !seen[j]&&u.cells[j].species==Plant&&r.positions[j]==Some(owner){seen[j]=true;q.push_back(j);}
      }
    }
    (rooted,food,cells)
}
fn full_field_state(u:&Universe)->String{
    let data=json!({"seedBirth":u.grass_seed_birth_observation(),"grassGermination":u.grass_germination_observation(),"physical":[u.simulation_ticks,u.generation as u32,u.thermal_tick as u32],
       "cells":u.cells,"heat":u.temperatures,"birth":u.birth,"wind":u.winds,"burns":u.burns,
       "weather":u.weather_checkpoint(),"parked":u.shared_bed_checkpoint(),"rng":u.simulation_random_state(),
       "actualLineage":u.life_trial.as_ref().unwrap(),"waterFlow":u.water_flow_observation(),
       "mineralFlow":u.grass_mineral_flow_observation(),"animalBirth":u.animal_birth_observation(),
       "animalDeath":u.animal_death_observation(),"trueAmbients":u.natural_colony_arrivals()});
    format!("{:x}",Sha256::digest(serde_json::to_vec(&data).unwrap()))
}
fn active_surface(s:&Scenario)->u32{
    s.u.cells.iter().enumerate().filter(|(i,c)|{
     i%s.h>0&&c.species==Species::Soil&&c.ra>0&&c.rb>0&&s.u.temperatures[*i]>0
       &&matches!(s.u.cells[*i-1].species,Species::Empty|Species::Seed|Species::Plant|Species::Organic)
    }).count() as u32
}
fn open(label:&str,arm:&str)->(Scenario,Value){
    use Species::*;
    let p=PathBuf::from(env::var("R217_OPEN").unwrap());
    let m:Value=serde_json::from_slice(&fs::read(p.join("open.json")).unwrap()).unwrap();
    assert_eq!((m["label"].as_str(),m["arm"].as_str()),(Some(label),Some(arm)));
    let (b,heat)=(fs::read(p.join("cells.bin")).unwrap(),fs::read(p.join("heat.bin")).unwrap());
    let n=m["n"].as_u64().unwrap() as usize;
    assert!(matches!(n,300|450));
    assert_eq!((b.len(),heat.len()),(4*n*n,2*n*n));
    assert_eq!(m["ShaCells"],json!(format!("{:x}",Sha256::digest(&b))));
    assert_eq!(m["ShaHeat"],json!(format!("{:x}",Sha256::digest(&heat))));
    let mut s=Scenario::new(n,n);
    for (i,c) in b.chunks_exact(4).enumerate(){
        let species=match c[0]{0=>Empty,1=>Wall,2=>Sand,3=>Water,13=>Stone,22=>Soil,23=>Organic,
            _=>panic!("unexpected material in untouched seed-free stock field")};
        assert_eq!(c[3],0);
        s.u.cells[i]=Cell{species,ra:c[1],rb:c[2],clock:c[3]};
        s.u.temperatures[i]=i16::from_le_bytes([heat[i*2],heat[i*2+1]]);
    }
    s.u.test_shared_bed=true; // Match the actual non-test production gate.
    s.u.seed_initial_simulation(m["evolution"].as_u64().unwrap() as u32);
    s.u.restore_simulation_ticks(m["openingTick"].as_u64().unwrap() as u32);
    Trial::start(&mut s.u,false);
    assert!(s.u.life_trial.as_ref().unwrap().records.is_empty());
    let pre=s.u.ecology_stats();
    assert_eq!([pre[25],pre[26],pre[Seed as usize],pre[Water as usize]].map(u64::from),
        [m["W"].as_u64().unwrap(),m["N"].as_u64().unwrap(),0,m["Water"].as_u64().unwrap()]);
    assert_eq!(pre[Organic as usize] as u64,m["Organic"].as_u64().unwrap());
    (s,m)
}

#[test]
#[ignore]
fn r217_ordinary_seedless_real_reentry(){
 use Species::*;
 let label=env::var("R217_CASE").unwrap();let arm=env::var("R217_ARM").unwrap();
 assert!(matches!(label.as_str(),"g300-s"|"w300-a"|"g450-u"|"w450-s"));
 assert!(matches!(arm.as_str(),"bare"|"soil"|"litter"));
 let (mut s,m)=open(&label,&arm);let start=s.u.simulation_ticks;
 const END:u32=28;const CUT:u32=21;
 REAL_MEALS.with(|t|*t.borrow_mut()=Some([0;6]));
 let budget=s.u.ecology_stats()[25..=26].to_vec();
 let mut days=Vec::new();let mut rooted_age7=BTreeMap::new();
 for d in 0..=END{
   if d>0{s.run(DAY);}
   let u=&s.u;let life=u.life_trial.as_ref().unwrap();life.audit(u);
   assert!(!life.no_expiry);
   assert_eq!(start+DAY*d,u.simulation_ticks);
   let q=u.ecology_stats();let w=u.ecology_water_ledger();let n=u.ecology_mineral_ledger();
   assert_eq!(&q[25..=26],budget.as_slice());
   assert_eq!([w.iter().sum::<u32>(),n.iter().sum::<u32>()],[q[25],q[26]]);
   let (root,food,foliage)=rooted_food(&s);
   let tick=u.simulation_ticks;
   for (i,c) in life.records.iter().enumerate(){
      if c.species!=Plant||c.finish.is_some()||c.birth>start+CUT*DAY||
         !(7*DAY..8*DAY).contains(&(tick-c.birth)){continue;}
      assert!(rooted_age7.insert(i,(root.contains(&i),food.contains(&i),tick)).is_none());
   }
   let children=|sp:Species|life.records.iter().filter(|r|r.species==sp&&!r.arrival&&
          r.parent.is_some_and(|i|life.records[i].species==sp)).count();
   days.push(json!({"day":d,"tick":tick,"state":full_field_state(u),"budget":budget,"water":w,"minerals":n,
     "literalWater":q[Water as usize],"warmFertileSurface":active_surface(&s),"foliage":foliage,"livingSeed":q[Seed as usize],
     "grass":q[Plant as usize],"fungi":q[Fungus as usize],"mites":q[Mite as usize],"predators":q[Predator as usize],
     "trueMiteBirths":children(Mite),"trueFungalBirths":children(Fungus),"truePredatorBirths":children(Predator),
     "ambientOnly":u.natural_colony_arrivals(),"realMeals":REAL_MEALS.with(|p|(*p.borrow()).unwrap())}));
 }
 let u=&s.u;let life=u.life_trial.as_ref().unwrap();
 let genuine=|sp:Species|life.records.iter().enumerate().filter_map(move |(id,r)|{
   (r.species==sp&&r.arrival&&r.parent.is_none()).then_some(id)
 }).collect::<BTreeSet<_>>();
 let ambient=genuine(Seed);
 assert_eq!(ambient.len(),u.natural_colony_arrivals()[2] as usize);
 assert_eq!(genuine(Fungus).len(),u.natural_colony_arrivals()[3] as usize);
 let mut founders=BTreeSet::new();
 let mut first=Vec::new();
 for (id,r) in life.records.iter().enumerate(){
    if r.species!=Plant{continue;}
    let Some(starting)=r.parent else{continue;};
    if !ambient.contains(&starting){continue;}
    // Trial::germinate inherits the source marker even for a genuine independent new Plant.
    assert!(r.arrival&&life.records[starting].arrival);
    assert_eq!(life.records[starting].finish,Some((r.birth,Outcome::Germinated)));
    assert!(founders.insert(id));
    first.push(json!([id,starting,r.birth,r.finish,rooted_age7.get(&id)]));
 }
 let mut distinct=BTreeSet::new();
 let mut direct=Vec::new();let mut descendants=Vec::new();
 for (id,r) in life.records.iter().enumerate(){
    if r.species!=Seed||r.arrival||r.birth>start+CUT*DAY{continue;}
    let Some(parent)=r.parent else{continue;};
    if !founders.contains(&parent){continue;}
    let mom=&life.records[parent];assert!(mom.birth<=r.birth&&mom.finish.is_none_or(|(tick,_)|r.birth<=tick));
    assert!(distinct.insert(id)&&!ambient.contains(&id));
    direct.push(json!([id,parent,r.birth,r.finish]));
 }
 for (id,r) in life.records.iter().enumerate(){
    if r.species!=Plant||r.arrival{continue;}
    let Some(seed)=r.parent else{continue;};
    if !distinct.contains(&seed){continue;}
    assert_eq!(life.records[seed].finish,Some((r.birth,Outcome::Germinated)));
    descendants.push(json!([id,seed,r.birth,r.finish,rooted_age7.get(&id)]));
 }
 if arm!="litter"{assert!(life.records.is_empty());}
 let report=json!({"case":label,"arm":arm,"opening":m,"normalAge":true,"nativeStock":true,
    "budget":budget,"days":days,"rawAmbientSeedIds":ambient,"actualOriginalPioneerPlants":first,
    "actualDirectParentedSeeds":direct,"trueDirectGerminatedChildren":descendants});
 fs::write(env::var("R217_RESULT").unwrap(),serde_json::to_vec(&report).unwrap()).unwrap();
}
