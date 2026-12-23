use super::*;
use serde_json::{Value,json};
use sha2::{Digest,Sha256};
use std::{collections::{BTreeMap,BTreeSet,VecDeque},env,fs,path::PathBuf};
const DIRECT_DAYS:u32=42;
const ALL_DAYS:u32=49;
const DAY:u32=crate::climate::DAY_TICKS;
use std::cell::RefCell;
#[derive(Default)]
struct Tape{rows:Vec<Row>,active:BTreeMap<usize,usize>,by_food:BTreeMap<usize,Vec<usize>>,wood:u64,litter:u64,
 meals:[u32;6],offers:u64,first_offer:Option<Value>}
struct Row{b:Value,food:Option<Value>,ended:Option<Value>,live:Option<u32>,food_displaced:bool}
thread_local!{static TAPE:RefCell<Option<Tape>>=const{RefCell::new(None)};}
fn num(q:&Value,key:&str)->usize{q[key].as_u64().unwrap() as usize}
fn close(t:&mut Tape,i:usize,tick:u32,reason:&str){
 if let Some(row)=t.active.remove(&i){
   let q=&mut t.rows[row];assert!(q.ended.replace(json!([tick,reason])).is_none());
   let food=num(&q.b,"food");
   if let Some(items)=t.by_food.get_mut(&food){items.retain(|&k|k!=row);if items.is_empty(){t.by_food.remove(&food);}}
 }
}
pub(crate) fn offered(u:&Universe,i:usize,j:usize){
 TAPE.with(|p|{
  let mut p=p.borrow_mut();let Some(t)=p.as_mut()else{return;};
  t.offers+=1;
  if t.first_offer.is_none(){
   let owner=u.life_trial.as_ref().unwrap().positions[i].unwrap();
   t.first_offer=Some(json!([u.simulation_ticks,i,j,owner]));
  }
 });
}
pub(crate) fn born(u:&Universe,i:usize){
 TAPE.with(|p|{
  let mut p=p.borrow_mut();let Some(t)=p.as_mut()else{return;};
  let b=super::fungus_paid_food_frontier_r207::r208_last_paid();
  let j=num(&b,"tip");assert_eq!(num(&b,"mother"),i);
  assert_eq!(u.life_trial.as_ref().unwrap().positions[j],Some(num(&b,"owner")));
  let food=num(&b,"food");let row=t.rows.len();
  assert!(t.active.insert(j,row).is_none());
  t.by_food.entry(food).or_default().push(row);
  t.rows.push(Row{b,food:None,ended:None,live:None,food_displaced:false});
 });
}
pub(crate) fn movement(u:&Universe,src:usize,dst:usize){
 TAPE.with(|p|{
  let mut p=p.borrow_mut();let Some(t)=p.as_mut()else{return;};
  for s in [src,dst]{
   close(t,s,u.simulation_ticks,"physical_transfer");
   if let Some(rows)=t.by_food.remove(&s){for r in rows{t.rows[r].food_displaced=true;}}
  }
 });
}
pub(crate) fn lost(i:usize,id:usize,tick:u32,outcome:Outcome){
 TAPE.with(|p|{
  let mut p=p.borrow_mut();let Some(t)=p.as_mut()else{return;};
  if let Some(&k)=t.active.get(&i){
    assert_eq!(num(&t.rows[k].b,"owner"),id);
    close(t,i,tick,&format!("{outcome:?}"));
  }
 });
}
pub(crate) fn digest(u:&Universe,i:usize,j:usize,wood:bool,progress:u8){
 TAPE.with(|p|{
  let mut p=p.borrow_mut();let Some(t)=p.as_mut()else{return;};
  let next=u.cells[j];
  assert_eq!(next.species,Species::Organic);
  let quantity=if wood{4}else{next.rb-progress};
  assert!((1..=4).contains(&quantity));
  if wood{assert_eq!(botany::nutrient(next.ra),quantity);t.wood+=1;}else{t.litter+=1;}
  let Some(&k)=t.active.get(&i)else{return;};
  let q=&mut t.rows[k];
  if q.food.is_some()||q.food_displaced||num(&q.b,"food")!=j||
     q.b["foodSpecies"]!=(if wood{"Wood"}else{"Organic"}){return;}
  let owner=u.life_trial.as_ref().unwrap().positions[i].unwrap();
  assert_eq!(num(&q.b,"owner"),owner);
  assert!(num(&q.b,"tick")<(u.simulation_ticks as usize));
  q.food=Some(json!({"t":u.simulation_ticks,"i":i,"j":j,"owner":owner,
     "wood":wood,"quantity":quantity,"originalLitterProgress":progress,"afterLitterProgress":next.rb}));
 });
}
pub(crate) fn meal(a:Species,b:Species){
 use Species::*;
 let k=match(a,b){(Mite,Plant)=>0,(Mite,Seed)=>1,(Mite,Fungus)=>2,(Mite,TreeLeaf)=>3,(Mite,TreeSeed)=>4,
   (Predator,Mite)=>5,_=>return};
 TAPE.with(|p|{if let Some(t)=p.borrow_mut().as_mut(){t.meals[k]+=1;}});
}
fn daily(u:&Universe)->[u32;6]{
 TAPE.with(|p|{
  let mut p=p.borrow_mut();let t=p.as_mut().unwrap();
  let trial=u.life_trial.as_ref().unwrap();
  for (&i,&k) in &t.active{
   let row=&mut t.rows[k];
   assert_eq!(trial.positions[i],Some(num(&row.b,"owner")));
   assert_eq!(u.cells[i].species,Species::Fungus);
   let birth=num(&row.b,"tick") as u32;
   if row.live.is_none()&&u.simulation_ticks>=birth+DAY{
    assert!(u.simulation_ticks<birth+2*DAY);row.live=Some(u.simulation_ticks);
   }
  }
  t.meals
 })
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
fn open(label:&str)->(Scenario,Value,bool){
    use Species::*;
    if label.starts_with("f0-"){
       let (rng,day,offset,web)=match label {
          "f0-g-s"=>(2826945611u32,0,0,false),"f0-g-a"=>(3670159349u32,20,0,true),
          _=>panic!("unknown frozen 100-founder case")};
       let (n,h,y)=(341,17,9);
       let mut s=Scenario::new(n,h);s.u.test_shared_bed=true;
       s.u.seed_initial_simulation(rng);
       s.soil(0,y+1,n,16,4,crate::soil::INITIAL_FERTILITY);
       for x in 0..n {s.set(x,16,Wall);}
       for k in 0..100 {s.set_with(1+3*k,y,Plant,55,crate::botany::pack(1,1));}
       if web{
          for patch in 0..10{
              let x=3+30*patch;s.set(x,y,Wood);
              s.set_with(x+6,y,Organic,crate::botany::pack(2,4),0);
              s.set(x+12,y,Water);s.set(x+18,y-1,Mite);
          }
          for x in [35,185]{s.set(x,y-1,Predator);}
       }
       const FUNGI:[usize;4]=[303,312,321,330];
       for (k,x) in FUNGI.iter().copied().enumerate(){
          s.set_with(x,y,Fungus,58,botany::pack(2,1));
          let remote=if k==3{x+1}else if k%2==0{x+2}else{x-2};
          if k%2==0{s.set(remote,y,Wood);}
          else{s.set_with(remote,y,Organic,botany::pack(2,4),1);}
       }
       if web {s.set(316,y-1,Mite);}
       s.u.temperatures.fill(18+offset);
       s.u.restore_simulation_ticks(day*DAY);
       Trial::start(&mut s.u,false);
       for k in 0..100{let i=s.idx(1+3*k,y);lifecycle::born(&mut s.u,i);}
       for x in FUNGI.iter().copied(){let i=s.idx(x,y);lifecycle::born(&mut s.u,i);}
       assert_eq!(s.count(Plant),100);assert_eq!(s.count(Fungus),4);
       let q=s.u.ecology_stats();
       let m=json!({"label":label,"n":n,"height":h,"controlled":true,"evolution":rng,"openingTick":day*DAY,
         "startTemp":18+offset,"initialAnimals":web,"W":q[25],"N":q[26],"carriedOrganic":q[Organic as usize]});
       return(s,m,true);
    }
    let p=PathBuf::from(env::var("R208_OPEN").unwrap());
    let m:Value=serde_json::from_slice(&fs::read(p.join("open.json")).unwrap()).unwrap();
    assert_eq!(m["label"],json!(label));
    let (b,heat)=(fs::read(p.join("cells.bin")).unwrap(),fs::read(p.join("heat.bin")).unwrap());
    let n=m["n"].as_u64().unwrap() as usize;
    assert_eq!((b.len(),heat.len()),(4*n*n,2*n*n));
    assert_eq!(m["ShaCells"],json!(format!("{:x}",Sha256::digest(&b))));
    assert_eq!(m["ShaHeat"],json!(format!("{:x}",Sha256::digest(&heat))));
    let mut s=Scenario::new(n,n);
    for (i,c) in b.chunks_exact(4).enumerate(){
        let species=match c[0]{0=>Empty,1=>Wall,2=>Sand,3=>Water,13=>Stone,19=>Seed,22=>Soil,
            _=>panic!("not a stock initial terrain material")};
        assert_eq!(c[3],0);
        s.u.cells[i]=crate::Cell{species,ra:c[1],rb:c[2],clock:c[3]};
        s.u.temperatures[i]=i16::from_le_bytes([heat[i*2],heat[i*2+1]]);
    }
    s.u.test_shared_bed=true;
    s.u.seed_initial_simulation(m["evolution"].as_u64().unwrap() as u32);
    s.u.restore_simulation_ticks(m["openingTick"].as_u64().unwrap() as u32);
    Trial::start(&mut s.u,false);
    let v=s.u.ecology_stats();
    assert_eq!([v[25],v[26],v[Seed as usize],v[Water as usize]].map(u64::from),
        ["W","N","Seed","Water"].map(|k|m[k].as_u64().unwrap()));
    (s,m,false)
}
fn true_grass_seed(t:&Trial,j:usize,f0:bool,roster:&BTreeSet<usize>)->bool {
    use Species::*;
    let a=&t.records[j];
    if a.species!=Seed||a.arrival{return false;}
    let Some(parent)=a.parent else{return false;};
    let b=&t.records[parent];
    if b.species!=Plant||b.arrival{return false;}
    if f0 {roster.contains(&parent)} else {b.parent.is_some_and(|p|roster.contains(&p))}
}
#[test]
#[ignore]
fn r208_field_fungus_foraging(){
 use Species::*;
 let label=env::var("R208_CASE").unwrap();
 let arm=env::var("R208_ARM").unwrap();
 assert!(matches!(arm.as_str(),"off"|"on"));
 let (mut s,m,f0)=open(&label);
    super::fungus_paid_food_frontier_r207::r208_begin(arm=="on");
    TAPE.with(|p|{assert!(p.borrow().is_none());*p.borrow_mut()=Some(Tape::default());});
 s.u.start_grass_mineral_flow_observation();
 let start=s.u.simulation_ticks();
 let role=if f0{Plant}else{Seed};
 let roster:BTreeSet<_>=s.u.life_trial.as_ref().unwrap().records.iter().enumerate().filter_map(|(i,r)|
    (!r.arrival&&r.birth==start&&r.parent.is_none()&&r.species==role).then_some(i)).collect();
 assert_eq!(roster.len(),if f0{100}else{m["Seed"].as_u64().unwrap() as usize});
 let budget=s.u.ecology_stats()[25..=26].to_vec();
 let mut days=Vec::new();let mut durable=Vec::new();let mut seen=BTreeSet::new();
 for d in 0..=ALL_DAYS{
    if d>0{s.run(DAY);}
    let (roots,edible,foliage)=rooted_food(&s);
    let u=&s.u;let t=u.life_trial.as_ref().unwrap();t.audit(u);
    assert!(!t.no_expiry);
    let q=u.ecology_stats();let tick=u.simulation_ticks;let water=u.ecology_water_ledger();let m_ledger=u.ecology_mineral_ledger();
    assert_eq!(tick,start+d*DAY);assert_eq!(&q[25..=26],budget.as_slice());
    assert_eq!([water.iter().sum::<u32>(),m_ledger.iter().sum::<u32>()],[q[25],q[26]]);
    for (id,c) in t.records.iter().enumerate(){
       if c.species!=Plant||c.arrival||c.birth<=start||c.birth>start+DIRECT_DAYS*DAY
          ||!(7*DAY..8*DAY).contains(&(tick-c.birth))||!roots.contains(&id){continue;}
       if let Some(j)=c.parent{
          if true_grass_seed(t,j,f0,&roster){
             assert!(seen.insert(id));
             durable.push(json!([id,j,c.birth,tick,edible.contains(&id),t.records[j].parent.unwrap(),t.records[j].birth]));
          }
       }
    }
    let direct=t.records.iter().enumerate().filter(|(i,r)|r.birth<=start+DIRECT_DAYS*DAY&&true_grass_seed(t,*i,f0,&roster)).count();
    let animal=|kind:Species|t.records.iter().filter(|r|r.species==kind&&!r.arrival&&r.parent.is_some_and(|k|t.records[k].species==kind)).count();
    let meals=daily(u);
    days.push(json!({"day":d,"tick":tick,"state":full_field_state(u),"budget":budget,"seeds":direct,"foliage":foliage,
        "grass":q[Plant as usize],"seedsInStock":q[Seed as usize],"fungi":q[Fungus as usize],"mites":q[Mite as usize],
        "predators":q[Predator as usize],"fungalBirths":animal(Fungus),"miteBirths":animal(Mite),"predatorBirths":animal(Predator),
        "typedMeals":meals,"actualMineralFlows":u.grass_mineral_flow_observation(),"water":water,"minerals":m_ledger,"wetFertileSurface":active_surface(&s),
        "organic":q[Organic as usize],"naturalArrivalsNotOffspring":u.natural_colony_arrivals()}));
 }
 let u=&s.u;let t=u.life_trial.as_ref().unwrap();
 let parents:Vec<_>=if f0{roster.iter().map(|&id|{
    let (end,reason)=t.records[id].finish.expect("inactive shelf cannot censor a true 100 original parent cohort");
    assert!((start..=start+DIRECT_DAYS*DAY).contains(&end));
    json!([id,end,format!("{reason:?}")])
 }).collect()}else{vec![]};
 let bodies=t.records.iter().enumerate().filter(|(id,r)|r.birth<=start+DIRECT_DAYS*DAY&&true_grass_seed(t,*id,f0,&roster))
   .map(|(id,r)|{let p=r.parent.unwrap();json!([id,p,r.birth,t.records[p].birth,r.finish.map(|(a,b)|(a,format!("{b:?}")))])}).collect::<Vec<_>>();
 let mut germs=BTreeMap::<usize,(usize,u32)>::new();
 for (id,r) in t.records.iter().enumerate(){
    if r.species==Plant&&!r.arrival {
       if let Some(j)=r.parent{if true_grass_seed(t,j,f0,&roster){assert!(germs.insert(j,(id,r.birth)).is_none());}}
    }
 }
 let is_original=|&owner:&usize|{
     let m=&t.records[owner]; !m.arrival && m.species==Plant &&
       if f0 {roster.contains(&owner)} else {m.parent.is_some_and(|g|roster.contains(&g))}
 };
 let parental=t.records.iter().enumerate().filter(|(i,_)|is_original(i))
    .map(|(i,x)|json!([i,x.birth,x.finish.map(|(q,o)|(q,format!("{o:?}")))]))
    .collect::<Vec<_>>();
 let tape=TAPE.with(|p|p.borrow_mut().take().unwrap());
 assert_eq!(super::fungus_paid_food_frontier_r207::r208_remove_tape(),tape.rows.len());
 let fungal_origins=t.records.iter().enumerate().filter(|(_,r)|r.species==Fungus&&!r.arrival&&r.parent.is_none()&&r.birth==start)
     .map(|(id,r)|json!([id,r.finish.map(|(time,reason)|(time,format!("{reason:?}")))]))
     .collect::<Vec<_>>();
 assert_eq!(fungal_origins.len(),if f0{4}else{0});
 let effect=tape.rows.iter().map(|a|{
     let id=a.b["owner"].as_u64().unwrap() as usize;
     let r=&t.records[id];assert_eq!(r.species,Fungus);
     json!({"placement":a.b,"food":a.food,"ended":a.ended,"retainedSample":a.live,
       "ownerBorn":r.birth,"isArrival":r.arrival,"colonyParent":r.parent,
       "ownerEnd":r.finish.map(|(tick,reason)|(tick,format!("{reason:?}")))})
 }).collect::<Vec<_>>();
 let out=json!({"case":label,"arm":arm,"f0":f0,"normalAge":true,"opening":m,"budget":budget,
     "fungalFounders":fungal_origins,"clonalForagingEffects":effect,"allNativeMeals":[tape.wood,tape.litter],
     "realAdditionalLotteryEntrances":tape.offers,"firstAdditionalLottery":tape.first_offer,
     "roster":roster,"days":days,"parents":parents,"actualCohortLifetimes":parental,"trueSeeds":bodies,"durable":durable,"realGerms":germs});
 fs::write(env::var("R208_RESULT").unwrap(),serde_json::to_vec(&out).unwrap()).unwrap();
}
