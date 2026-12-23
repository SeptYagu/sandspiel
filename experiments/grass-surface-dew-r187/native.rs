use super::*;
use serde_json::{json,Value};
use sha2::{Digest,Sha256};
use std::{cell::RefCell,collections::{BTreeMap,BTreeSet,VecDeque},env,fs,path::PathBuf};

#[derive(Default)]
struct Tape{on:bool,first:Option<Value>,opportunities:u64,real_paid:u64,root_facing:u64,
  sites:BTreeSet<usize>,first_paid:Option<Value>,contacts:u64,closed_flags:[u64;6],meals:[u32;6],meal_energy:[u32;6]}
thread_local!{static DEW:RefCell<Option<Tape>>=const{RefCell::new(None)};}
pub(crate) fn tracking()->bool{DEW.with(|p|p.borrow().is_some())}
fn begin(on:bool){DEW.with(|p|{let mut p=p.borrow_mut();assert!(p.is_none());*p=Some(Tape{on,..Tape::default()});});}
fn end()->Tape{DEW.with(|p|p.borrow_mut().take().unwrap())}
pub(crate) fn surface_contact(gates:[bool;6]) {
 DEW.with(|a|{let mut a=a.borrow_mut();let a=a.as_mut().unwrap();a.contacts+=1;
  for (n,b) in a.closed_flags.iter_mut().zip(gates.iter()){*n+=u64::from(!*b);}
 });
}
pub(crate) fn admit(u:&Universe,i:usize,j:usize,air:i16,dew:i16,sun:u8)->bool{
 let p=u.cells[i];let g=u.cells[j];let h=u.height as usize;
 assert_eq!((i+1,p.species,g.species),(j,Species::Steam,Species::Soil));
 assert_eq!(p.rb,super::super::climate::HUMID_VAPOR);
 assert!(i%h>=h/3&&i/h==j/h&&sun<=32&&air>0&&air<=dew&&g.rb<=1&&
     u.temperatures[j]>0&&u.temperatures[j]<=dew&&u.climate.humidity_at(i/h,i%h)>=55);
 DEW.with(|a|{let mut a=a.borrow_mut();let a=a.as_mut().unwrap();a.opportunities+=1;
  if a.first.is_none(){a.first=Some(json!({"tick":u.simulation_ticks,"physicalStateBefore":guard_state(u),
    "stemFreeSource":i,"physicalSoil":j,"airDegrees":air,"dewPoint":dew,"sun":sun,
    "relativeHumidity":u.climate.humidity_at(i/h,i%h),"oldSoil":g,"actualExistingAtmosphericWater":p}));}
  a.on
 })
}
pub(crate) fn paid(u:&Universe,i:usize,j:usize,source:Cell,ground:Cell,air:i16,dew:i16,sun:u8){
 let h=u.height as usize;let t=u.life_trial.as_ref().unwrap();
 assert_eq!((source.species,u.cells[i].species,ground.species,u.cells[j].species),(Species::Steam,Species::Empty,Species::Soil,Species::Soil));
 assert_eq!((ground.ra,ground.rb+1),(u.cells[j].ra,u.cells[j].rb));
 assert_eq!(source.rb,super::super::climate::HUMID_VAPOR);
 assert_eq!(t.positions[j],None);assert_eq!(t.positions[i],None);
 let flank=faces(j,h,u.cells.len()).iter().flatten().copied()
     .filter(|&k|u.cells[k].species==Species::Plant&&t.positions[k].is_some())
     .map(|k|(k,t.positions[k].unwrap())).collect::<Vec<_>>();
 DEW.with(|a|{let mut a=a.borrow_mut();let a=a.as_mut().unwrap();a.real_paid+=1;
  a.sites.insert(j);if !flank.is_empty(){a.root_facing+=1;}
  if a.first_paid.is_none(){a.first_paid=Some(json!({"tick":u.simulation_ticks,"sourceSteam":source,
      "soilBefore":ground,"soilAfter":u.cells[j],"sourceAfter":u.cells[i],
      "air":air,"threshold":dew,"sun":sun,"ground":j,"source":i,"actualRootFacingPlantTissues":flank}));}
 });
}
pub(crate) fn meal(u:&Universe,i:usize,j:usize,a:Cell,b:Cell,partial:bool){
 use Species::*;
 let k=match (a.species,b.species){(Mite,Plant)=>0,(Mite,Seed)=>1,(Mite,Fungus)=>2,(Mite,TreeLeaf)=>3,
     (Mite,TreeSeed)=>4,(Predator,Mite)=>5,_=>panic!("unexpected real meal type")};
 assert_eq!(a.species,u.cells[i].species);assert!(u.cells[i].ra>=a.ra);
 if partial{assert_eq!((u.cells[j].species,u.cells[j].ra),(b.species,b.ra-24));}
 else{assert!(matches!(u.cells[j].species,Empty|Organic));}
 DEW.with(|p|{let mut p=p.borrow_mut();let p=p.as_mut().unwrap();p.meals[k]+=1;p.meal_energy[k]+=u32::from(u.cells[i].ra-a.ra);});
}
fn meals()->([u32;6],[u32;6]){DEW.with(|p|{let p=p.borrow();let a=p.as_ref().unwrap();(a.meals,a.meal_energy)})}
fn report(v:Tape)->Value{
 json!({"actualOpenTaggedVaporOverDrySoil":v.contacts,"overlappingFailedNightAirPositiveAirDewSoilPositiveSoilDewHumidity":v.closed_flags,"firstOpportunity":v.first,"trueEligibleCycles":v.opportunities,"paidAtmosphericToActualSoil":v.real_paid,
   "distinctSoilRecipients":v.sites.len(),"paidNearExistingActualGrass":v.root_facing,
   "firstActualPayment":v.first_paid,"actualMeals":v.meals,"actualMealEnergy":v.meal_energy})
}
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
fn grow_old(s:&mut Scenario,x:usize,y:usize,seed:usize)->usize{
 let i=s.idx(x,y);let last=s.u.simulation_ticks+512;
 while s.u.simulation_ticks<last {
    s.u.simulation_ticks+=8;s.u.marks.clear();botany::step_cell(&mut s.u,x,y,90);
    if s.u.cells[i].species==Species::Plant{break;}
 }
 let t=s.u.life_trial.as_ref().unwrap();
 assert_eq!(s.u.cells[i].species,Species::Plant);let id=t.positions[i].unwrap();
 assert_eq!(t.records[id].parent,Some(seed));assert_eq!(t.records[seed].finish.unwrap().1,Outcome::Germinated);id
}
#[test]
#[ignore]
fn r187_real_native_surface_dew_guard(){
 use Species::*;
 let mut rows=vec![];
 for name in ["west-native-root","east-native-root","midday","dry-air","warm-air","already-wet-soil",
    "cold-soil","not-soil","untagged-steam","old-solid-roof-cloud","old-sky-cloud"]{
  let pos=matches!(name,"west-native-root"|"east-native-root");
  let mut a=vec![];
  for on in [false,true]{
   let mut s=Scenario::new(13,15);let h=s.h;
   let x=9;let y=if name=="old-sky-cloud"{3}else{8};
   let rx=if name=="east-native-root"{x+1}else{x-1};let ry=9;
   let source=s.idx(x,y);let soil=source+1;let r=s.idx(rx,ry);let support=r+1;
   s.u.temperatures.fill(17);s.set_with(3,7,Seed,34,0);s.set_with(3,8,Soil,6,4);
   s.set_with(rx,ry,Seed,34,0);s.set_with(rx,ry+1,Soil,6,4);s.set_with(x,y+1,Soil,5,0);
   for j in 5..=12{s.set_with(0,j,Soil,0,0);}
   s.u.seed_initial_simulation(2540301701);s.u.restore_simulation_ticks(16);Trial::start(&mut s.u,false);
   let ei=s.idx(3,7);lifecycle::born(&mut s.u,ei);lifecycle::born(&mut s.u,r);
   let h0=s.u.life_trial.as_ref().unwrap();
   let eid=h0.positions[ei].unwrap();let sid=h0.positions[r].unwrap();let total=s.u.ecology_stats()[25..=26].to_vec();
   let emitter=grow_old(&mut s,3,7,eid);let receiver=grow_old(&mut s,rx,ry,sid);
   assert_ne!(emitter,receiver);check_native(&s,&total);
   // Choose an actual original position-based vent time during a real
   // daytime opening of the authored emission fixture, not a new rule or RNG roll.
   let base=s.u.simulation_ticks;
   let vent=(base+8..base+7*DAY_TICKS).step_by(8).find(|&t|
     super::super::climate::daylight(t)>=65&&botany::transpiration_window(ei,(t/8) as usize)).unwrap();
   s.u.simulation_ticks=vent;s.u.marks.clear();
   let stock_light=super::super::climate::light_at(&s.u,3,7);
   assert!(stock_light>=65&&botany::transpiration_window(ei,(vent/8) as usize));
   botany::transport(&mut s.u);
   assert_eq!(s.u.life_trial.as_ref().unwrap().positions[ei],Some(emitter));
   assert!(botany::water(s.u.cells[ei].rb)>0&&(1..=76).contains(&s.u.cells[ei].ra));
   botany::step_cell(&mut s.u,3,7,stock_light);
   let air_cell=s.u.cells.iter().position(|c|c.species==Steam).expect("true planted emitter physically paid during original light and vent");
   assert_eq!(s.u.cells[air_cell].rb,super::super::climate::HUMID_VAPOR);
   assert_eq!(s.u.cells[source].species,Empty);
   // Explicit authored placement in both guards: use only the already-paid
   // authentic atmospheric unit, do not create or replenish water mid-fixture.
   s.u.cells.swap(air_cell,source);s.u.temperatures.swap(air_cell,source);
   let own=s.u.cells[r];let direct=s.u.cells[support];let mut reservoir=u32::from(botany::water(own.rb))+u32::from(direct.rb);
   s.u.cells[r].rb=botany::pack(0,botany::nutrient(own.rb));s.u.cells[support].rb=0;
   if name=="already-wet-soil"{assert!(reservoir>=2);s.u.cells[soil].rb=2;reservoir-=2;}
   for k in 5..=12{
    let i=s.idx(0,k);let w=reservoir.min(4);reservoir-=w;s.u.cells[i].rb=w as u8;
   }
   assert_eq!(reservoir,0);
   if name=="not-soil"{
    let q=s.idx(0,12);s.u.cells[q].ra=s.u.cells[soil].ra;
    s.u.cells[soil]=Cell{species:Wall,ra:0,rb:0,clock:0};
   }
   if name=="old-solid-roof-cloud"{
     assert!(y>0);let k=source-1;s.u.cells[k]=Cell{species:Wall,ra:0,rb:0,clock:0};
   }
   let after=s.u.simulation_ticks;
   let is_day=name=="midday";
   let when=(after+8..after+2*DAY_TICKS).step_by(8).find(|&t|
        if is_day{super::super::climate::daylight(t)>=65}else{super::super::climate::daylight(t)<=16}).unwrap();
   s.u.simulation_ticks=when;s.u.marks.clear();
   let humidity=if name=="dry-air"{0}else{92};
   s.u.climate.soak(x,y,humidity);
   s.u.temperatures[source]=if name=="warm-air"{44}else{10};
   s.u.temperatures[soil]=if name=="cold-soil"{0}else{9};
   if name=="untagged-steam"{s.u.cells[source].rb=0;}
   assert_eq!(s.u.cells[r].species,Plant);
   check_native(&s,&total);let pre=guard_state(&s.u);
   begin(on);super::super::climate::step(&mut s.u);let trace=report(end());
   check_native(&s,&total);
   let treated=on&&pos;let old_cloud=matches!(name,"old-solid-roof-cloud"|"old-sky-cloud");
   assert_eq!(trace["paidAtmosphericToActualSoil"],json!(u64::from(treated)));
   if pos{
     assert_eq!(s.u.cells[source].species,if treated{Empty}else{Steam});
     assert_eq!(s.u.cells[soil].rb,u8::from(treated));
   }
   if old_cloud{assert_eq!(s.u.cells[source].species,Cloud);}
   let delivered_before_transport=botany::water(s.u.cells[r].rb);
   if pos{assert_eq!(delivered_before_transport,0);}
   botany::transport(&mut s.u);check_native(&s,&total);
   let real_old_root_w=botany::water(s.u.cells[r].rb);
   if pos{
    assert_eq!(real_old_root_w,u8::from(treated));
    assert_eq!(s.u.life_trial.as_ref().unwrap().positions[r],Some(receiver));
    assert_eq!(s.u.cells[soil].rb,0);
   }
   a.push(json!({"source":source,"actualPhysicalSoil":soil,"before":pre,"end":guard_state(&s.u),"bothLedger":total,
     "actualNativeEmitter":emitter,"actualNativeRecipient":receiver,"actualOldVaporTick":vent,"actualOldVaporLight":stock_light,"realOldRootWaterAfter":real_old_root_w,"trace":trace}));
  }
  for k in ["before","bothLedger","source","actualPhysicalSoil","actualNativeEmitter","actualNativeRecipient","actualOldVaporTick","actualOldVaporLight"]{assert_eq!(a[0][k],a[1][k]);}
  assert_eq!(a[0]["trace"]["firstOpportunity"],a[1]["trace"]["firstOpportunity"]);
  if !pos{assert_eq!(a[0],a[1]);}
  rows.push(json!({"case":name,"positive":pos,"none":a[0],"dew":a[1]}));
 }
 fs::write(env::var("R187_RESULT").unwrap(),serde_json::to_vec(&json!({"guardOnly":true,"realOldGrassPaidVapor":true,
  "rootDrankThroughActualOldSoil":true,"keepsPriorStockCloudRoutes":true,"fullWaterMineralsBalance":true,"cases":rows})).unwrap()).unwrap();
}
const R187_DAY:u32=crate::climate::DAY_TICKS;
const R187_CUT:u32=42;
const R187_END:u32=R187_CUT+7;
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
          "f0-g-s"=>(1979887132u32,0,0,false),"f0-g-a"=>(458934521u32,20,0,true),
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
       s.u.restore_simulation_ticks(day*R187_DAY);
       Trial::start(&mut s.u,false);
       for k in 0..100{let i=s.idx(1+3*k,y);lifecycle::born(&mut s.u,i);}
       assert_eq!(s.count(Plant),100);
       let q=s.u.ecology_stats();
       let m=json!({"label":label,"n":n,"height":h,"controlled":true,"evolution":rng,"openingTick":day*R187_DAY,
         "startTemp":18+offset,"initialAnimals":web,"W":q[25],"N":q[26],"carriedOrganic":q[Organic as usize]});
       return(s,m,true);
    }
    let p=PathBuf::from(env::var("R187_OPEN").unwrap());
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
fn r187_actual_dew_grass_and_normal_ecosystem(){
 use Species::*;
 let label=env::var("R187_CASE").unwrap();
 let arm=env::var("R187_ARM").unwrap();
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
 for d in 0..=R187_END{
    if d>0{s.run(R187_DAY);}
    let (roots,edible,foliage)=rooted_food(&s);
    let u=&s.u;let t=u.life_trial.as_ref().unwrap();t.audit(u);
    assert!(!t.no_expiry);
    let q=u.ecology_stats();let tick=u.simulation_ticks;let water=u.ecology_water_ledger();let m_ledger=u.ecology_mineral_ledger();
    assert_eq!(tick,start+d*R187_DAY);assert_eq!(&q[25..=26],budget.as_slice());
    assert_eq!([water.iter().sum::<u32>(),m_ledger.iter().sum::<u32>()],[q[25],q[26]]);
    for (id,c) in t.records.iter().enumerate(){
       if c.species!=Plant||c.arrival||c.birth<=start||c.birth>start+R187_CUT*R187_DAY
          ||!(7*R187_DAY..8*R187_DAY).contains(&(tick-c.birth))||!roots.contains(&id){continue;}
       if let Some(j)=c.parent{
          if true_grass_seed(t,j,f0,&roster){
             assert!(seen.insert(id));
             durable.push(json!([id,j,c.birth,tick,edible.contains(&id),t.records[j].parent.unwrap(),t.records[j].birth]));
          }
       }
    }
    let direct=t.records.iter().enumerate().filter(|(i,r)|r.birth<=start+R187_CUT*R187_DAY&&true_grass_seed(t,*i,f0,&roster)).count();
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
    assert!((start..=start+R187_CUT*R187_DAY).contains(&end));
    json!([id,end,format!("{reason:?}")])
 }).collect()}else{vec![]};
 let bodies=t.records.iter().enumerate().filter(|(id,r)|r.birth<=start+R187_CUT*R187_DAY&&true_grass_seed(t,*id,f0,&roster))
   .map(|(id,r)|{let p=r.parent.unwrap();json!([id,p,r.birth,t.records[p].birth,r.finish.map(|(a,b)|(a,format!("{b:?}")))])}).collect::<Vec<_>>();
 let mut germs=BTreeMap::<usize,(usize,u32)>::new();
 for (id,r) in t.records.iter().enumerate(){
    if r.species==Plant&&!r.arrival {
       if let Some(j)=r.parent{if true_grass_seed(t,j,f0,&roster){assert!(germs.insert(j,(id,r.birth)).is_none());}}
    }
 }
 let dew=report(end());
 let qualifies=|&owner:&usize|{
     let m=&t.records[owner]; !m.arrival && m.species==Plant &&
       if f0 {roster.contains(&owner)} else {m.parent.is_some_and(|g|roster.contains(&g))}
 };
 let life=t.records.iter().enumerate().filter(|(i,_)|qualifies(i)).map(|(i,x)|json!([i,x.birth,x.finish.map(|(q,o)|(q,format!("{o:?}")))]))
    .collect::<Vec<_>>();
 let out=json!({"case":label,"arm":arm,"f0":f0,"normalAge":true,"opening":m,"budget":budget,"roster":roster,
     "days":days,"parents":parents,"actualCohortLifetimes":life,"trueSeeds":bodies,"durable":durable,"realGerms":germs,
     "nativeDewStocks":dew});
 fs::write(env::var("R187_RESULT").unwrap(),serde_json::to_vec(&out).unwrap()).unwrap();
}
