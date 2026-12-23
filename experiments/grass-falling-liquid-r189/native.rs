use super::*;
use rand::Rng;
use serde_json::{json,Value};
use sha2::{Digest,Sha256};
use std::{cell::RefCell,collections::{BTreeMap,BTreeSet,VecDeque},env,fs,path::PathBuf};

#[derive(Default)]
struct Tape{on:bool,rolls:u64,eligible:u64,held:u64,sites:BTreeSet<usize>,parents:BTreeSet<usize>,
 first:Option<Value>,first_held:Option<Value>,meals:[u32;6],meal_energy:[u32;6]}
thread_local!{static FALL:RefCell<Option<Tape>>=const{RefCell::new(None)};}
pub(crate) fn tracking()->bool{FALL.with(|p|p.borrow().is_some())}
fn begin(on:bool){FALL.with(|p|{let mut p=p.borrow_mut();assert!(p.is_none());*p=Some(Tape{on,..Tape::default()});});}
fn end()->Tape{FALL.with(|p|p.borrow_mut().take().unwrap())}
fn target(u:&Universe,i:usize)->Option<(usize,usize,usize)>{
 let h=u.height as usize;
 for gap in 1..=4 {
  if i%h+gap>=h {return None;}
  let j=i+gap;let cell=u.cells[j];
  if matches!(cell.species,Species::Empty|Species::Gas|Species::Steam|Species::Cloud) {continue;}
  if gap<2||cell.species!=Species::Soil||cell.rb>1||cell.ra==0||u.temperatures[j]<=0{return None;}
  let t=u.life_trial.as_ref().unwrap();
  let sides=[j.checked_sub(h),(j+h<u.cells.len()).then_some(j+h)];
  if let Some(root)=sides.iter().flatten().copied().find(|&k|{
    let c=u.cells[k];
    c.species==Species::Plant&&botany::water(c.rb)<=1&&u.rooted_plants.get(k)==Some(&true)&&
      t.positions[k].is_some_and(|id|t.records[id].finish.is_none())
  }){return Some((j,root,t.positions[root].unwrap()));}
  return None;
 }
 None
}
pub(crate) fn observe_actual_roll(u:&Universe,i:usize)->bool{
 FALL.with(|state|{
  let mut state=state.borrow_mut();let Some(s)=state.as_mut() else{return false;};
  assert_eq!(u.cells[i].species,Species::Water);
  s.rolls+=1;
  if let Some((soil,root,parent))=target(u,i){
   s.eligible+=1;
   let make=||json!({"tick":u.simulation_ticks,"physicalStateBefore":guard_state(u),"source":i,"soil":soil,
     "root":root,"realRootOwner":parent,"h":u.height,"soilCell":u.cells[soil],"sourceCell":u.cells[i],
     "rootBefore":u.cells[root],"sourceTemp":u.temperatures[i],"soilTemp":u.temperatures[soil]});
   if s.first.is_none(){s.first=Some(make());}
   if s.on{
    s.held+=1;s.sites.insert(soil);s.parents.insert(parent);
    if s.first_held.is_none(){s.first_held=Some(make());}
    return true;
   }
  }
  false
 })
}
fn report(s:Tape)->Value{
 json!({"allActualNativeFallingVaporRolls":s.rolls,"actualEligibleFallingRolls":s.eligible,
  "actualRetainedLiquid":s.held,"distinctActualSoilSites":s.sites.len(),"distinctActualDryRootOwners":s.parents.len(),
  "firstOpportunity":s.first,"firstHold":s.first_held,"actualMeals":s.meals,"actualMealEnergy":s.meal_energy})
}
pub(crate) fn meal(u:&Universe,i:usize,j:usize,a:Cell,b:Cell,partial:bool){
 use Species::*;
 let k=match (a.species,b.species){(Mite,Plant)=>0,(Mite,Seed)=>1,(Mite,Fungus)=>2,(Mite,TreeLeaf)=>3,
     (Mite,TreeSeed)=>4,(Predator,Mite)=>5,_=>panic!("unexpected real meal type")};
 assert_eq!(a.species,u.cells[i].species);assert!(u.cells[i].ra>=a.ra);
 if partial{assert_eq!((u.cells[j].species,u.cells[j].ra),(b.species,b.ra-24));}
 else{assert!(matches!(u.cells[j].species,Empty|Organic));}
 FALL.with(|p|{let mut p=p.borrow_mut();let p=p.as_mut().unwrap();p.meals[k]+=1;p.meal_energy[k]+=u32::from(u.cells[i].ra-a.ra);});
}
fn meals()->([u32;6],[u32;6]){FALL.with(|p|{let p=p.borrow();let a=p.as_ref().unwrap();(a.meals,a.meal_energy)})}
fn guard_state(u:&Universe)->String{
 let v=json!({"cells":u.cells,"heat":u.temperatures,"birth":u.birth,"tick":u.simulation_ticks,
  "generation":u.generation as u32,"thermalTick":u.thermal_tick as u32,"wind":u.winds,"burns":u.burns,
  "rng":u.simulation_random_state(),"weather":u.weather_checkpoint(),"bank":u.shared_bed_checkpoint(),
  "arrivals":u.natural_colony_arrivals(),"life":u.life_trial.as_ref().unwrap()});
 format!("{:x}",Sha256::digest(serde_json::to_vec(&v).unwrap()))
}
fn check_native(s:&Scenario,expected:&[u32]) {
 let u=&s.u;let r=u.life_trial.as_ref().unwrap();r.audit(u);
 assert_eq!(&u.ecology_stats()[25..=26],expected);
 assert_eq!([u.ecology_water_ledger().iter().sum::<u32>(),u.ecology_mineral_ledger().iter().sum::<u32>()].as_slice(),expected);
}
#[test]
#[ignore]
fn r189_real_native_falling_liquid_guard(){
 use Species::*;
 let seed=(1..=2048u32).find(|&seed|{
  let mut u=Universe::new(13,17);u.seed_initial_simulation(seed);
  u.rng.gen_range(0..8)==0
 }).unwrap();
 let mut out=Vec::new();
 for name in ["true-west-root","true-east-root","whole-surface","hard-barrier","frozen-bed","wet-bed","sterile-bed","no-grass","hydrated-root","climate-would-not-evaporate"]{
  let positive=matches!(name,"true-west-root"|"true-east-root");
  let rx=if name=="true-east-root"{6}else{4};
  let ry=if name=="whole-surface"{8}else{10};
  let mut rows=vec![];
  for on in [false,true]{
   let mut s=Scenario::new(13,17);
   let (i,j,k)=(s.idx(5,7),s.idx(5,ry),s.idx(rx,ry));
   s.set_with(5,7,Water,110,0);
   s.set_with(5,ry,Soil,if name=="sterile-bed"{0}else{6},if name=="wet-bed"{4}else{0});
   for x in 0..13{s.set(x,ry+1,Wall);s.set(x,ry+2,Wall);}
   // Block the final drop's actual diagonal/horizontal alternatives in this
   // finite physical fixture, not in ordinary worlds.
   s.set(4,ry-1,Wall);s.set(6,ry-1,Wall);
   s.set(if rx==4{6}else{4},ry,Wall);
   if name!="no-grass"{
    s.set_with(rx,ry,Plant,45,botany::pack(if name=="hydrated-root"{2}else{0},0));
    s.set_with(rx,ry+1,Soil,2,0);s.set(rx,ry+2,Wall);
   }
   if name=="hard-barrier"{s.set(5,9,Stone);}
   // A placed Steam/Water/etc resets local heat; author the controlled thermal state after all cells.
   s.u.temperatures.fill(16);
   s.u.temperatures[i]=if name=="climate-would-not-evaporate"{4}else{28};
   if name=="frozen-bed"{s.u.temperatures[j]=0;}
   s.u.seed_initial_simulation(seed);s.u.restore_simulation_ticks(3840);
   Trial::start(&mut s.u,false);
   if name!="no-grass"{lifecycle::born(&mut s.u,k);}
   let owner=s.u.life_trial.as_ref().unwrap().positions[k];
   assert_eq!(owner.is_some(),name!="no-grass");
   let budget=s.u.ecology_stats()[25..=26].to_vec();
   botany::transport(&mut s.u);
   if name=="wet-bed"{assert!(s.u.cells[j].rb>1);}
   let pre=guard_state(&s.u);
   begin(on);
   crate::climate::step(&mut s.u);
   let after=guard_state(&s.u);
   let atm=s.u.cells[i].species;
   let rng=s.u.simulation_random_state();
   let v=end();
   assert_eq!(v.eligible,u64::from(positive),"actual old falling roll: {name}");
   assert_eq!(v.held,u64::from(positive&&on),"actual retained physical liquid: {name}");
   check_native(&s,&budget);
   if positive{
    assert_eq!(atm,if on{Water}else{Steam});
    if !on{assert_eq!(s.u.cells[i].rb,crate::climate::HUMID_VAPOR);}
    assert_eq!(botany::water(s.u.cells[k].rb),0);
    // Execute normal native particles and soil/botany for two passes. The only
    // real W is this actual droplet, and the trace is OFF for both.
    s.run(16);
    check_native(&s,&budget);
    assert_eq!(s.u.life_trial.as_ref().unwrap().positions[k],owner);
    assert_eq!(botany::water(s.u.cells[k].rb),u8::from(on),"real normal root moisture: {name}");
   }
   rows.push((pre,after,rng,json!({"actualNext":atm,"sameRoot":owner,"rootWaterAfterNativeTicks":botany::water(s.u.cells[k].rb),
    "trueWholeBudget":budget,"actualRoll":report(v)})));
  }
  assert_eq!(rows[0].0,rows[1].0);
  assert_eq!(rows[0].2,rows[1].2,"both arms took the same old RNG draw");
  if !positive{assert_eq!((&rows[0].1,&rows[0].3),(&rows[1].1,&rows[1].3));}
  out.push(json!({"case":name,"positive":positive,"off":rows[0].3,"on":rows[1].3}));
 }
 fs::write(env::var("R189_RESULT").unwrap(),serde_json::to_vec(&json!({"guardOnly":true,
        "gameplayUnchangedInNegative":true,"oldActualVaporVersusTrueChargedRoot":true,"cases":out})).unwrap()).unwrap();
}
const R189_DAY:u32=crate::climate::DAY_TICKS;
const R189_CUT:u32=42;
const R189_END:u32=R189_CUT+7;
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
    let data=json!({"physicalAndLineage":guard_state(u),"waterFlow":u.water_flow_observation(),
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
          "f0-g-s"=>(2861737337u32,0,0,false),"f0-g-a"=>(302198171u32,20,0,true),
          _=>panic!("unknown frozen 100-founder case")};
       let (n,h,y)=(301,17,9);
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
       s.u.temperatures.fill(18+offset);
       s.u.restore_simulation_ticks(day*R189_DAY);
       Trial::start(&mut s.u,false);
       for k in 0..100{let i=s.idx(1+3*k,y);lifecycle::born(&mut s.u,i);}
       assert_eq!(s.count(Plant),100);
       let q=s.u.ecology_stats();
       let m=json!({"label":label,"n":n,"height":h,"controlled":true,"evolution":rng,"openingTick":day*R189_DAY,
         "startTemp":18+offset,"initialAnimals":web,"W":q[25],"N":q[26],"carriedOrganic":q[Organic as usize]});
       return(s,m,true);
    }
    let p=PathBuf::from(env::var("R189_OPEN").unwrap());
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
fn r189_falling_liquid_normal_ecosystem(){
 use Species::*;
 let label=env::var("R189_CASE").unwrap();
 let arm=env::var("R189_ARM").unwrap();
 let using=match arm.as_str(){"off"=>false,"on"=>true,_=>panic!("frozen field mode")};
 let (mut s,m,f0)=open(&label);
 begin(using);
 let start=s.u.simulation_ticks();
 let role=if f0{Plant}else{Seed};
 let roster:BTreeSet<_>=s.u.life_trial.as_ref().unwrap().records.iter().enumerate().filter_map(|(i,r)|
    (!r.arrival&&r.birth==start&&r.parent.is_none()&&r.species==role).then_some(i)).collect();
 assert_eq!(roster.len(),if f0{100}else{m["Seed"].as_u64().unwrap() as usize});
 let budget=s.u.ecology_stats()[25..=26].to_vec();
 let mut days=Vec::new();let mut durable=Vec::new();let mut seen=BTreeSet::new();
 for d in 0..=R189_END{
    if d>0{s.run(R189_DAY);}
    let (roots,edible,foliage)=rooted_food(&s);
    let u=&s.u;let t=u.life_trial.as_ref().unwrap();t.audit(u);
    assert!(!t.no_expiry);
    let q=u.ecology_stats();let tick=u.simulation_ticks;let water=u.ecology_water_ledger();let m_ledger=u.ecology_mineral_ledger();
    assert_eq!(tick,start+d*R189_DAY);assert_eq!(&q[25..=26],budget.as_slice());
    assert_eq!([water.iter().sum::<u32>(),m_ledger.iter().sum::<u32>()],[q[25],q[26]]);
    for (id,c) in t.records.iter().enumerate(){
       if c.species!=Plant||c.arrival||c.birth<=start||c.birth>start+R189_CUT*R189_DAY
          ||!(7*R189_DAY..8*R189_DAY).contains(&(tick-c.birth))||!roots.contains(&id){continue;}
       if let Some(j)=c.parent{
          if true_grass_seed(t,j,f0,&roster){
             assert!(seen.insert(id));
             durable.push(json!([id,j,c.birth,tick,edible.contains(&id),t.records[j].parent.unwrap(),t.records[j].birth]));
          }
       }
    }
    let direct=t.records.iter().enumerate().filter(|(i,r)|r.birth<=start+R189_CUT*R189_DAY&&true_grass_seed(t,*i,f0,&roster)).count();
    let animal=|kind:Species|t.records.iter().filter(|r|r.species==kind&&!r.arrival&&r.parent.is_some_and(|k|t.records[k].species==kind)).count();
    let (meal_count,meal_energy)=meals();
    days.push(json!({"day":d,"tick":tick,"state":full_field_state(u),"budget":budget,"seeds":direct,"foliage":foliage,
        "grass":q[Plant as usize],"seedsInStock":q[Seed as usize],"fungi":q[Fungus as usize],"mites":q[Mite as usize],
        "predators":q[Predator as usize],"fungalBirths":animal(Fungus),"miteBirths":animal(Mite),"predatorBirths":animal(Predator),
        "typedMeals":meal_count,"typedMealEnergy":meal_energy,"water":water,"minerals":m_ledger,"wetFertileSurface":active_surface(&s),
        "organic":q[Organic as usize],"naturalArrivalsNotOffspring":u.natural_colony_arrivals()}));
 }
 let u=&s.u;let t=u.life_trial.as_ref().unwrap();
 let parents:Vec<_>=if f0{roster.iter().map(|&id|{
    let (end,reason)=t.records[id].finish.expect("inactive shelf cannot censor a true 100 original parent cohort");
    assert!((start..=start+R189_CUT*R189_DAY).contains(&end));
    json!([id,end,format!("{reason:?}")])
 }).collect()}else{vec![]};
 let bodies=t.records.iter().enumerate().filter(|(id,r)|r.birth<=start+R189_CUT*R189_DAY&&true_grass_seed(t,*id,f0,&roster))
   .map(|(id,r)|{let p=r.parent.unwrap();json!([id,p,r.birth,t.records[p].birth,r.finish.map(|(a,b)|(a,format!("{b:?}")))])}).collect::<Vec<_>>();
 let mut germs=BTreeMap::<usize,(usize,u32)>::new();
 for (id,r) in t.records.iter().enumerate(){
    if r.species==Plant&&!r.arrival {
       if let Some(j)=r.parent{if true_grass_seed(t,j,f0,&roster){assert!(germs.insert(j,(id,r.birth)).is_none());}}
    }
 }
 let liquid=report(end());
 let qualifies=|&owner:&usize|{
     let m=&t.records[owner]; !m.arrival && m.species==Plant &&
       if f0 {roster.contains(&owner)} else {m.parent.is_some_and(|g|roster.contains(&g))}
 };
 let life=t.records.iter().enumerate().filter(|(i,_)|qualifies(i)).map(|(i,x)|json!([i,x.birth,x.finish.map(|(q,o)|(q,format!("{o:?}")))]))
    .collect::<Vec<_>>();
 let out=json!({"case":label,"arm":arm,"f0":f0,"normalAge":true,"opening":m,"budget":budget,"roster":roster,
     "days":days,"parents":parents,"actualCohortLifetimes":life,"trueSeeds":bodies,"durable":durable,"realGerms":germs,
     "nativeFallingLiquid":liquid});
 fs::write(env::var("R189_RESULT").unwrap(),serde_json::to_vec(&out).unwrap()).unwrap();
}
