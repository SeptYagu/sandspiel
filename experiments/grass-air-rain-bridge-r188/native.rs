use super::*;
use serde_json::{json,Value};
use sha2::{Digest,Sha256};
use std::{cell::RefCell,collections::BTreeSet,env,fs,path::PathBuf};

const DAY:u32=9600; const DAYS:u32=21;
#[derive(Default)]
struct Tape{start:u32,low_open:u64,cooled:u64,route:u64,rooted:u64,rows:BTreeSet<(u32,usize,usize)>,
  stock_rain:u64,stock_over_route:u64,stock_dry_root:u64,first:Option<Value>,first_rain:Option<Value>}
thread_local!{static READ:RefCell<Option<Tape>>=const{RefCell::new(None)};}
pub(crate) fn on()->bool {READ.with(|x|x.borrow().is_some())}
fn begin(start:u32){READ.with(|x|{let mut x=x.borrow_mut();assert!(x.is_none());*x=Some(Tape{start,..Tape::default()});});}
fn end()->Tape{READ.with(|x|x.borrow_mut().take().unwrap())}

fn route(u:&Universe,i:usize)->Option<(usize,usize)>{
 let h=u.height as usize;
 for depth in 1..=8 {
  if i%h+depth>=h {return None;}
  let j=i+depth;let c=u.cells[j];
  if matches!(c.species,Species::Empty|Species::Gas|Species::Steam|Species::Cloud){continue;}
  if depth>=2&&c.species==Species::Soil&&c.rb<=1&&c.ra>0&&u.temperatures[j]>0{
   return Some((j,depth));
  }
  return None;
 }
 None
}
fn owner(u:&Universe,soil:usize)->Option<usize>{
 let h=u.height as usize;let t=u.life_trial.as_ref().unwrap();
 let flank=[soil.checked_sub(h),(soil+h<u.cells.len()).then_some(soil+h),(soil%h>0).then_some(soil.saturating_sub(1))];
 flank.iter().flatten().copied().filter(|&j|u.cells[j].species==Species::Plant&&
   botany::water(u.cells[j].rb)<=1&&u.rooted_plants.get(j)==Some(&true))
   .filter_map(|j|t.positions[j]).filter(|&id|t.records[id].finish.is_none()).min()
}
pub(crate) fn cooled_tagged(u:&Universe,i:usize,air:i16,old_dew:i16,trapped:bool){
 let h=u.height as usize;
 if i%h<h/3||trapped{return;}
 assert_eq!(u.cells[i].species,Species::Steam);
 assert_eq!(u.cells[i].rb,crate::climate::HUMID_VAPOR);
 assert_eq!(u.temperatures[i],air);
 READ.with(|x|{
  let mut x=x.borrow_mut();let x=x.as_mut().unwrap();
  x.low_open+=1;
  if air<=0||air>old_dew{return;}
  x.cooled+=1;
  if let Some((soil,gap))=route(u,i){
   x.route+=1;
   if let Some(id)=owner(u,soil){
    x.rooted+=1;x.rows.insert(((u.simulation_ticks-x.start).saturating_sub(1)/DAY,soil,id));
    if x.first.is_none(){
     x.first=Some(json!({"tick":u.simulation_ticks,"source":i,"soil":soil,"h":h,"gap":gap,"actualAir":air,"stockDew":old_dew,
       "rootOwner":id,"soilCell":u.cells[soil],"soilTemp":u.temperatures[soil],"sourceCell":u.cells[i]}));
    }
   }
  }
 });
}
pub(crate) fn actual_rain(u:&Universe,i:usize){
 assert_eq!(u.cells[i].species,Species::Water);
 READ.with(|x|{
  let mut x=x.borrow_mut();let x=x.as_mut().unwrap();x.stock_rain+=1;
  if let Some((soil,gap))=route(u,i){
   x.stock_over_route+=1;
   if let Some(id)=owner(u,soil){
    x.stock_dry_root+=1;
    if x.first_rain.is_none(){
     x.first_rain=Some(json!({"tick":u.simulation_ticks,"releaseCell":i,"soil":soil,"gap":gap,"actualActiveOwner":id}));
    }
   }
  }
 });
}
fn report(a:Tape)->Value{json!({
 "lowOpenTaggedStockSteamVisits":a.low_open,"positiveAtStockDewVisits":a.cooled,
 "openAirRouteToActualWarmDryFertileSoilVisits":a.route,"routeFacingIdentifiedDryRootVisits":a.rooted,
 "distinctDaySoilOwnerOpportunities":a.rows,"firstBlockedRoute":a.first,
 "stockCloudBecameLiquid":a.stock_rain,"stockLiquidReleaseOverPhysicalRoute":a.stock_over_route,
 "stockLiquidReleaseOverDryRootRoute":a.stock_dry_root,"firstStockLiquidOverDryRoot":a.first_rain})}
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
fn open(label:&str)->(Scenario,Value){
 use Species::*;
    let p=PathBuf::from(env::var("R188_OPEN").unwrap());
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
    (s,m)
}

#[test]
#[ignore]
fn r188_native_read_only_air_rain_bridge_guard(){
 use Species::*;
 let mut out=Vec::new();
 for mode in ["old-low-veto","true-old-rain","no-air-gap","stone-break","frozen-receiver","ungrounded-grass","hot-parcel","untagged","stock-high-cloud","stock-solid-roof"]{
  let mut rows=vec![];
  for watch in [false,true]{
   let mut s=Scenario::new(13,17);
   let i=s.idx(5,if mode=="stock-high-cloud"{3}else{7});
   let soil=s.idx(5,if mode=="no-air-gap"{8}else{10});
   let root=s.idx(6,soil%s.h);
   s.set_with(5,soil%s.h,Soil,6,0);
   s.set_with(6,soil%s.h,Plant,55,0);
   if mode!="ungrounded-grass"{s.set_with(6,soil%s.h+1,Soil,1,0);}
   if mode=="stone-break"{s.set(5,8,Stone);}
   if mode=="stock-solid-roof"{s.set(5,6,Stone);}
   s.set_with(5,i%s.h,if mode=="true-old-rain"{Cloud}else{Steam},110,
      if mode=="true-old-rain"{20}else if mode=="untagged"{0}else{crate::climate::HUMID_VAPOR});
   // Scenario::set_with resets thermal state: author actual air/soil temperature after setting every cell.
   s.u.temperatures.fill(11);
   if mode=="frozen-receiver"{s.u.temperatures[soil]=0;}
   if mode=="hot-parcel"{s.u.temperatures[i]=42;}
   assert_eq!(s.u.temperatures[i],if mode=="hot-parcel"{42}else{11});
   assert_eq!(s.u.temperatures[soil],if mode=="frozen-receiver"{0}else{11});
   s.u.climate.soak(5,i%s.h,90);
   s.u.seed_initial_simulation(2141278104); s.u.restore_simulation_ticks(3840);
   Trial::start(&mut s.u,false);lifecycle::born(&mut s.u,root);
   let expected=s.u.ecology_stats()[25..=26].to_vec();
   if mode=="ungrounded-grass"{
    s.u.rooted_plants.resize(s.u.cells.len(),false); // Authored unrelated suspended tissue negative, not passed as grounded.
   }else{botany::transport(&mut s.u);}
   let pre=guard_state(&s.u);
   if watch{begin(s.u.simulation_ticks);}
   crate::climate::step(&mut s.u);
   check_native(&s,&expected);
   let after=s.u.cells[i].species;
   if matches!(mode,"stock-high-cloud"|"stock-solid-roof"){assert_eq!(after,Cloud);}
   else if mode=="true-old-rain"{assert_eq!(after,Water);}
   else{assert_eq!(after,Steam);}
   let observation=if watch{
    let p=end();
    assert_eq!(p.rooted,u64::from(mode=="old-low-veto"));
    assert_eq!(p.rows.len(),usize::from(mode=="old-low-veto"));
    assert_eq!(p.stock_rain,u64::from(mode=="true-old-rain"));
    assert_eq!(p.stock_dry_root,u64::from(mode=="true-old-rain"));
    Some(report(p))
   }else{None};
   rows.push((pre,guard_state(&s.u),observation));
  }
  assert_eq!((&rows[0].0,&rows[0].1),(&rows[1].0,&rows[1].1));
  out.push(json!({"case":mode,"initial":rows[1].0,"final":rows[1].1,"actualReadOnly":rows[1].2}));
 }
 fs::write(env::var("R188_RESULT").unwrap(),serde_json::to_vec(&json!({"guardOnly":true,"exactReadParity":true,"cases":out})).unwrap()).unwrap();
}

fn field_state(u:&Universe)->String{
 let a=json!({"physicalAndExactLineage":guard_state(u),"waterFlow":u.water_flow_observation(),
       "mineralFlow":u.grass_mineral_flow_observation(),"animalBirth":u.animal_birth_observation(),
       "animalDeath":u.animal_death_observation()});
 format!("{:x}",Sha256::digest(serde_json::to_vec(&a).unwrap()))
}
#[test]
#[ignore]
fn r188_air_rain_bridge_stock_fields(){
 let case=env::var("R188_CASE").unwrap();
 let arm=env::var("R188_ARM").unwrap();
 let watch=match arm.as_str(){"off"=>false,"on"=>true,_=>panic!("bad mode")};
 let (mut s,opening)=open(&case);
 let start=s.u.simulation_ticks;
 let expected=s.u.ecology_stats()[25..=26].to_vec();
 if watch{begin(start);}
 let mut checkpoints=Vec::new();
 for day in 0..=DAYS {
  if day>0{s.run(DAY);}
  check_native(&s,&expected);
  assert_eq!(s.u.simulation_ticks,start+DAY*day);
  assert!(!s.u.life_trial.as_ref().unwrap().no_expiry);
  let q=s.u.ecology_stats();
  checkpoints.push(json!({"day":day,"tick":s.u.simulation_ticks,"fullState":field_state(&s.u),
     "W":q[25],"N":q[26],"grassTissues":q[Species::Plant as usize],"rainCounter":s.u.climate.precipitation,
     "water":s.u.ecology_water_ledger(),"minerals":s.u.ecology_mineral_ledger()}));
 }
 let result=json!({"case":case,"arm":arm,"opening":opening,"normalAge":true,"marks":checkpoints,
    "observation":if watch{Some(report(end()))}else{None}});
 fs::write(env::var("R188_RESULT").unwrap(),serde_json::to_vec(&result).unwrap()).unwrap();
}
