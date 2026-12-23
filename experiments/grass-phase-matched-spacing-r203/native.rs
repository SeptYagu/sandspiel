use super::*;
use serde_json::{json,Value};
use sha2::{Digest,Sha256};
use std::{cell::RefCell,collections::{BTreeMap,BTreeSet,VecDeque},env,fs};
const DAY:u32=crate::climate::DAY_TICKS;
const CUTOFF:u32=42;
const END:u32=CUTOFF+7;
#[derive(Default)]
struct MealTape{meals:[u32;6],meal_energy:[u32;6]}
thread_local!{static FIELD:RefCell<Option<MealTape>>=const{RefCell::new(None)};}
pub(crate) fn tracking()->bool{FIELD.with(|q|q.borrow().is_some())}
fn start(){FIELD.with(|q|{let mut t=q.borrow_mut();assert!(t.is_none());*t=Some(MealTape::default());});}
fn clear(){FIELD.with(|q|{assert!(q.borrow_mut().take().is_some());});}

pub(crate) fn meal(u:&Universe,i:usize,j:usize,a:Cell,b:Cell,partial:bool){
 use Species::*;
 let k=match (a.species,b.species){(Mite,Plant)=>0,(Mite,Seed)=>1,(Mite,Fungus)=>2,(Mite,TreeLeaf)=>3,
     (Mite,TreeSeed)=>4,(Predator,Mite)=>5,_=>panic!("unexpected real meal type")};
 assert_eq!(a.species,u.cells[i].species);assert!(u.cells[i].ra>=a.ra);
 if partial{assert_eq!((u.cells[j].species,u.cells[j].ra),(b.species,b.ra-24));}
 else{assert!(matches!(u.cells[j].species,Empty|Organic));}
 FIELD.with(|p|{let mut p=p.borrow_mut();let p=p.as_mut().unwrap();p.meals[k]+=1;p.meal_energy[k]+=u32::from(u.cells[i].ra-a.ra);});
}
fn state(u:&Universe)->String{
 let data=json!({"cells":u.cells,"temp":u.temperatures,"birth":u.birth,"wind":u.winds,"burn":u.burns,
   "tick":[u.simulation_ticks,u.generation as u32,u.thermal_tick as u32],"weather":u.weather_checkpoint(),
   "rng":u.simulation_random_state(),"bed":u.shared_bed_checkpoint(),"trial":u.life_trial,
   "seedBirth":u.grass_seed_birth_observation(),"seedGermination":u.grass_germination_observation()});
 format!("{:x}",Sha256::digest(serde_json::to_vec(&data).unwrap()))
}
fn meals()->([u32;6],[u32;6]){FIELD.with(|p|{let p=p.borrow();let a=p.as_ref().unwrap();(a.meals,a.meal_energy)})}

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
    let data=json!({"physicalAndLineage":state(u),"waterFlow":u.water_flow_observation(),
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
type Roster=BTreeMap<usize,(usize,usize)>;
fn open(label:&str,arm:&str)->(Scenario,Value,Roster){
 use Species::*;
 let (rng,day,mirror,temp,web)=match label{
  "spring-east"=>(3427305169u32,1u32,false,18i16,false),
  "spring-west"=>(1877633011u32,3u32,true,19i16,false),
  "autumn-east"=>(2764158693u32,22u32,false,18i16,true),
  "autumn-west"=>(1073298481u32,24u32,true,19i16,true),
  _=>panic!("frozen paired block")
 };
 let b=fs::read(env::var("R203_LAYOUT").unwrap()).unwrap();
 let cfg:Value=serde_json::from_slice(&b).unwrap();
 let (w,h,y)=(449usize,41usize,14usize);
 assert_eq!((cfg["width"].as_u64().unwrap(),cfg["height"].as_u64().unwrap(),cfg["row"].as_u64().unwrap()),(449,41,14));
 let map=|tag:&str|cfg[tag].as_array().unwrap().iter().map(|v|v.as_u64().unwrap() as usize).map(|x|if mirror {w-1-x}else{x}).collect::<Vec<_>>();
 let base=map("base");let spread=map("spread");
 assert_eq!(base.len(),100);assert_eq!(spread.len(),100);
 for (a,b) in base.iter().zip(&spread){assert_eq!(a%192,b%192);}
 assert_eq!(base.iter().sum::<usize>(),spread.iter().sum::<usize>());
 let x_by_label=match arm{"uniform3"=>base,"unclustered"=>spread,_=>panic!("frozen comparison")};
 assert_eq!(x_by_label.iter().copied().collect::<BTreeSet<_>>().len(),100);
 let mut s=Scenario::new(w,h);s.u.test_shared_bed=true;
 s.u.seed_initial_simulation(rng);s.u.restore_simulation_ticks(day*DAY);
 s.soil(0,y+1,w,h-1,4,crate::soil::INITIAL_FERTILITY);
 for x in 0..w{s.set(x,h-1,Wall);}
 if web{
  let mx=|x:usize| if mirror {w-1-x}else{x};
  for j in 0..14{
   let x=6+30*j;s.set(mx(x),y,Wood);s.set_with(mx(x+6),y,Organic,botany::pack(2,4),0);
   let z=s.idx(mx(x+12),y+1);assert_eq!((s.u.cells[z].species,s.u.cells[z].rb),(Soil,4));
   s.u.cells[z].rb-=1;s.set(mx(x+12),y,Water);s.set(mx(x+18),y-1,Mite);
  }
  for x in [75,225,375]{s.set(mx(x),y-2,Predator);}
 }
 s.u.temperatures.fill(temp);
 let pre_hash=state(&s.u);
 let finite=s.u.ecology_stats()[25..=26].to_vec();
 for &x in &x_by_label{
   assert_eq!(s.u.cells[s.idx(x,y)].species,Empty);
   assert_eq!(s.u.cells[s.idx(x,y+1)].species,Soil);
   s.set_with(x,y,Plant,55,botany::pack(1,1));
 }
 assert_eq!(s.count(Plant),100);
 Trial::start(&mut s.u,false);
 let mut r=Roster::new();
 for (label,&x) in x_by_label.iter().enumerate(){
  let i=s.idx(x,y);lifecycle::born(&mut s.u,i);
  let t=s.u.life_trial.as_ref().unwrap();let z=t.positions[i].unwrap();
  assert!(r.insert(z,(label,x)).is_none());
  assert_eq!(t.records[z].birth,day*DAY);
 }
 let t=s.u.life_trial.as_ref().unwrap();t.audit(&s.u);
 let m=s.u.ecology_stats();
 assert_eq!([m[25]-finite[0],m[26]-finite[1]],[100,200]);
 let mut positions=x_by_label.clone();positions.sort_unstable();
 let close=positions.windows(2).filter(|q|q[1]-q[0]<=3).count();
 let layout_max=positions.windows(2).map(|q|q[1]-q[0]).max().unwrap();
 assert_eq!((close,layout_max),if arm=="uniform3"{(99,3)}else{(72,9)});
 let meta=json!({"label":label,"width":w,"height":h,"row":y,"background":pre_hash,"beforeW":finite[0],"beforeN":finite[1],
  "afterW":m[25],"afterN":m[26],"mapLayout":format!("{:x}",Sha256::digest(b)),"initialTemp":temp,
  "seed":rng,"start":day*DAY,"mirror":mirror,"web":web,"maxGap":layout_max,"closePairs":close,"byLabel":x_by_label,
  "phaseResiduesByLabel":x_by_label.iter().map(|a|a%192).collect::<Vec<_>>()});
 (s,meta,r)
}
fn direct(t:&Trial,id:usize,r:&Roster)->bool{
 let a=&t.records[id];
 a.species==Species::Seed&&!a.arrival&&a.parent.is_some_and(|p|r.contains_key(&p))
}
#[test]
#[ignore]
fn r203_native_matched_layout(){
 let bands=["spring-east","spring-west","autumn-east","autumn-west"];
 let mut checked=Vec::new();
 for x in bands{
  let (mut a,m,p)=open(x,"uniform3");let (mut b,n,q)=open(x,"unclustered");
  for k in ["width","height","row","background","beforeW","beforeN","afterW","afterN","mapLayout","initialTemp","seed","start",
           "mirror","web","phaseResiduesByLabel"]{assert_eq!(m[k],n[k]);}
  assert_eq!(p.len(),q.len());assert_eq!(p.len(),100);
  assert!(m["byLabel"]!=n["byLabel"]);
  let budget=a.u.ecology_stats()[25..=26].to_vec();
  a.run(192);b.run(192);
  a.u.life_trial.as_ref().unwrap().audit(&a.u);
  b.u.life_trial.as_ref().unwrap().audit(&b.u);
  assert_eq!(&a.u.ecology_stats()[25..=26],budget.as_slice());assert_eq!(&b.u.ecology_stats()[25..=26],budget.as_slice());
  checked.push(json!({"stock":m,"unclustered":n,"closedAfterActualNativeTicks":192,"actualOwners":[p.len(),q.len()]}));
 }
 let result=json!({"native":true,"identicalStockEngine":true,"closed":true,"caseCount":checked.len(),"cases":checked});
 fs::write(env::var("R203_GUARD").unwrap(),serde_json::to_vec(&result).unwrap()).unwrap();
}
#[test]
#[ignore]
fn r203_true_normal_spacing(){
 use Species::*;
 let label=env::var("R203_CASE").unwrap();let arm=env::var("R203_ARM").unwrap();
 let (mut s,opening,roster)=open(&label,&arm);
 let begin=s.u.simulation_ticks;
 let budget=s.u.ecology_stats()[25..=26].to_vec();
 let mut days=Vec::new();let mut durable=BTreeMap::new();
 start();
 for d in 0..=END{
   if d>0{s.run(DAY);}
   let u=&s.u;let tr=u.life_trial.as_ref().unwrap();tr.audit(u);
   let now=u.simulation_ticks;assert_eq!(now,begin+d*DAY);assert!(!tr.no_expiry);
   let ec=u.ecology_stats();let water=u.ecology_water_ledger();let n=u.ecology_mineral_ledger();
   assert_eq!(&ec[25..=26],budget.as_slice());assert_eq!([water.iter().sum::<u32>(),n.iter().sum::<u32>()],[ec[25],ec[26]]);
   let (rooted,food,foliage)=rooted_food(&s);
   for (id,w) in tr.records.iter().enumerate(){
    if w.species!=Plant||w.arrival||!(7*DAY..8*DAY).contains(&(now-w.birth))||w.birth>begin+CUTOFF*DAY||!rooted.contains(&id){continue;}
    if let Some(g)=w.parent{
     if direct(tr,g,&roster){
      assert!(durable.insert(id,json!([id,g,w.birth,now,food.contains(&id),tr.records[g].parent.unwrap()])).is_none());
     }
    }
   }
   let births=|role:Species|tr.records.iter().filter(|r|r.species==role&&!r.arrival&&r.parent.is_some_and(|p|tr.records[p].species==role)).count();
   let (m,energy)=meals();
   let seed=tr.records.iter().enumerate().filter(|(id,r)|r.birth<=begin+CUTOFF*DAY&&direct(tr,*id,&roster)).count();
   let living:Vec<_>=roster.keys().filter(|&&g|tr.records[g].finish.is_none()).copied().collect();
   days.push(json!({"day":d,"tick":now,"state":full_field_state(u),"water":water,"minerals":n,
     "foliage":foliage,"livingParents":living,"edibleOriginal":living.iter().filter(|&&id|food.contains(&id)).count(),
     "fungi":ec[Fungus as usize],"mites":ec[Mite as usize],"predators":ec[Predator as usize],"typedMeals":m,"typedMealEnergy":energy,
     "fungalBirths":births(Fungus),"miteBirths":births(Mite),"predatorBirths":births(Predator),"directSeeds":seed,
     "wetFertileSurface":active_surface(&s),"arrivals":u.natural_colony_arrivals()}));
 }
 clear();
 let u=&s.u;let t=u.life_trial.as_ref().unwrap();
 let mothers=roster.iter().map(|(&id,&(label,x))|{
   let (end,cause)=t.records[id].finish.expect("complete original cohort; no substitution or censor");
   assert!((begin..=begin+CUTOFF*DAY).contains(&end));assert_eq!(t.records[id].birth,begin);
   json!([id,label,x,x%192,end,format!("{cause:?}")])
 }).collect::<Vec<_>>();
 let seeds=t.records.iter().enumerate().filter(|(id,r)|r.birth<=begin+CUTOFF*DAY&&direct(t,*id,&roster))
  .map(|(id,r)|json!([id,r.parent.unwrap(),r.birth,r.finish.map(|(t,z)|(t,format!("{z:?}")))])).collect::<Vec<_>>();
 let children=t.records.iter().enumerate().filter_map(|(i,r)|{
   let s=r.parent?;
   (r.species==Plant&&!r.arrival&&direct(t,s,&roster)).then(||json!([i,s,r.birth]))
 }).collect::<Vec<_>>();
 let result=json!({"arm":arm,"case":label,"opening":opening,"budget":budget,"normalAge":true,
    "days":days,"mothers":mothers,"seeds":seeds,"children":children,"durable":durable.values().collect::<Vec<_>>()});
 fs::write(env::var("R203_RESULT").unwrap(),serde_json::to_vec(&result).unwrap()).unwrap();
}
