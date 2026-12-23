use super::*;
use serde_json::{Value,json};
use sha2::{Digest,Sha256};
use std::{cell::RefCell,collections::{BTreeMap,BTreeSet,VecDeque},env,fs,path::PathBuf};
const DAYS:u32=14;
#[derive(Default)]
struct Record{
 first_leaf:Option<Value>,first_photo:Option<Value>,first_cold:Option<Value>,
 cold_phases:BTreeSet<u32>,cold_relative_days:BTreeSet<u32>,last_cold:Option<u32>,cold_ticks:u32,
}
#[derive(Default)]
struct Tape{active_fixture:bool,seed_set:BTreeSet<usize>,checks:BTreeMap<usize,Record>}
thread_local!{static WOODY:RefCell<Option<Tape>>=const{RefCell::new(None)};}
fn begin(on:bool,fixture:bool,seed_set:BTreeSet<usize>){
 WOODY.with(|p|{assert!(p.borrow().is_none());*p.borrow_mut()=on.then(||Tape{active_fixture:fixture,seed_set,..Tape::default()});});
}
fn end()->Tape{WOODY.with(|p|p.borrow_mut().take().unwrap_or_default())}
pub(crate) fn enabled()->bool{WOODY.with(|p|p.borrow().is_some())}
fn owner(t:&Trial,p:&Tape,i:usize)->Option<usize>{
 let o=t.positions[i]?;
 let v=&t.records[o];
 assert_eq!(v.species,Species::TreeStem);
 assert!(v.finish.is_none());
 if p.active_fixture{return Some(o);}
 if v.arrival{return None;}
 let seed=v.parent?;
 p.seed_set.contains(&seed).then_some(o)
}
pub(crate) fn paid_leaf(u:&Universe,i:usize,j:usize,b:[u8;3],a:[u8;3]){
 use Species::*;
 let t=u.life_trial.as_ref().unwrap();
 assert_eq!((u.cells[i].species,u.cells[j].species),(TreeStem,TreeLeaf));
 assert!(j!=i&&b[0]==a[0]+1&&b[1]==a[1]+1&&b[2]>a[2]);
 assert_eq!(u.cells[j].rb,botany::pack(1,0));assert_eq!(u.temperatures[i],u.temperatures[j]);
 WOODY.with(|p|{
  let mut p=p.borrow_mut();let p=p.as_mut().unwrap();
  let Some(id)=owner(t,p,i)else{return;};
  assert_eq!(t.positions[j],Some(id));
  let r=p.checks.entry(id).or_default();
  if r.first_leaf.is_none(){r.first_leaf=Some(json!([u.simulation_ticks,i,j,u.temperatures[j],b,a,u.cells[j]]));}
 });
}
pub(crate) fn cold(u:&Universe,i:usize,j:usize,light:u8,e:u8,w:u8){
 let t=u.life_trial.as_ref().unwrap();
 assert_eq!((u.cells[i].species,u.cells[j].species),(Species::TreeLeaf,Species::Empty));
 assert!((2..=3).contains(&u.temperatures[i])&&light>=33&&e<=80&&w>0);
 WOODY.with(|p|{
  let mut p=p.borrow_mut();let p=p.as_mut().unwrap();
  let Some(id)=owner(t,p,i)else{return;};
  let age=u.simulation_ticks-t.records[id].birth;
  if age>=7*DAY_TICKS{return;}
  let r=p.checks.entry(id).or_default();
  if r.first_cold.is_none(){r.first_cold=Some(json!([u.simulation_ticks,i,j,u.temperatures[i],light,e,w]));}
  if r.last_cold!=Some(u.simulation_ticks){r.cold_ticks+=1;r.last_cold=Some(u.simulation_ticks);}
  r.cold_phases.insert(age/lifecycle::TICKS_PER_PHASE);
  r.cold_relative_days.insert(age/DAY_TICKS);
 });
}
pub(crate) fn paid_photo(u:&Universe,i:usize,j:usize,light:u8,b:(u8,u8),a:(u8,u8)){
 use Species::*;
 let t=u.life_trial.as_ref().unwrap();
 assert_eq!((u.cells[i].species,u.cells[j].species),(TreeLeaf,Steam));
 assert!((4..=44).contains(&u.temperatures[i])&&light>=33&&b.0==a.0+1&&a.1==(b.1+22).min(100));
 WOODY.with(|p|{
  let mut p=p.borrow_mut();let p=p.as_mut().unwrap();
  let Some(id)=owner(t,p,i)else{return;};
  let r=p.checks.entry(id).or_default();
  if r.first_photo.is_none(){r.first_photo=Some(json!([u.simulation_ticks,i,j,u.temperatures[i],light,b,a,u.cells[j]]));}
 });
}
fn digest(u:&Universe)->String{
 let v=json!({"cells":u.cells,"heat":u.temperatures,"birth":u.birth,"tick":u.simulation_ticks,
  "generation":u.generation as u32,"thermalTick":u.thermal_tick as u32,"wind":u.winds,"burns":u.burns,
  "rng":u.simulation_random_state(),"weather":u.weather_checkpoint(),"bank":u.shared_bed_checkpoint(),
  "arrivals":u.natural_colony_arrivals(),"life":u.life_trial.as_ref().unwrap()});
 format!("{:x}",Sha256::digest(serde_json::to_vec(&v).unwrap()))
}
fn edges(i:usize,h:usize,n:usize)->[Option<usize>;4]{
 [if i%h+1<h{Some(i+1)}else{None},i.checked_sub(h),if i+h<n{Some(i+h)}else{None},if i%h>0{Some(i-1)}else{None}]
}
fn physically_rooted_leaf(s:&Scenario,id:usize)->(usize,usize){
 use Species::*;
 let u=&s.u;let t=u.life_trial.as_ref().unwrap();let mut seen=BTreeSet::new();let mut q=VecDeque::new();
 for (i,&p) in t.positions.iter().enumerate() {
  if p==Some(id)&&u.cells[i].species==TreeRoot&&edges(i,s.h,u.cells.len()).iter().flatten()
     .any(|&k|matches!(u.cells[k].species,Soil|Organic)){seen.insert(i);q.push_back(i);}
 }
 let roots=seen.len();let mut leaves=0;
 while let Some(i)=q.pop_front(){
  leaves+=usize::from(u.cells[i].species==TreeLeaf);
  for j in edges(i,s.h,u.cells.len()).iter().flatten().copied(){
   if woodland::tissue(u.cells[j].species)&&t.positions[j]==Some(id)&&seen.insert(j){q.push_back(j);}
  }
 }
 (roots,leaves)
}
#[test]
#[ignore]
fn r181_woody_cold_window_stock_guard(){
 use Species::*;
 let mut a=vec![];
 for (name,temp,light,water,closed,need_cold,need_photo) in [
  ("actual-two",2,90,1,false,true,false),("actual-three",3,90,1,false,true,false),
  ("actual-four",4,90,1,false,false,true),("dark",3,20,1,false,false,false),
  ("no-stored-water",3,90,0,false,false,false),("physical-closed",3,90,1,true,false,false),
  ("dormant-one",1,90,1,false,false,false)]{
   let mut proofs=vec![];
   for mode in [false,true]{
    let mut s=Scenario::new(11,13);let x=5;let y=5;let seed_at=s.idx(x,y);
    s.u.temperatures.fill(17);
    s.set_with(x,y,TreeSeed,25,0);
    s.set_with(x,y+1,Soil,6,4);s.set_with(x,y+2,Soil,6,4);
    s.set_with(x,y+3,Soil,5,4);s.set_with(x+1,y+2,Soil,5,2);
    s.u.seed_initial_simulation(2473791811);s.u.restore_simulation_ticks(8);
    Trial::start(&mut s.u,false);lifecycle::born(&mut s.u,seed_at);s.u.marks.clear();
    let budget=s.u.ecology_stats()[25..=26].to_vec();
    let seed=s.u.life_trial.as_ref().unwrap().positions[seed_at].unwrap();
    for _ in 0..64{
      s.u.simulation_ticks+=8;s.u.marks.clear();
      woodland::step(&mut s.u,x,y,90);
      if s.u.cells[seed_at].species==TreeStem{break;}
    }
    let t=s.u.life_trial.as_ref().unwrap();
    let actual_owner=t.positions[seed_at].unwrap();
    assert_eq!(s.u.cells[seed_at].species,TreeStem);
    assert!(actual_owner>seed&&t.records[actual_owner].parent==Some(seed)&&
      matches!(t.records[seed].finish,Some((_,lifecycle::Outcome::Germinated))));
    let mut leaf=None;
    for _ in 0..128{
      s.u.simulation_ticks+=8;s.u.marks.clear();
      woodland::transport(&mut s.u);woodland::step(&mut s.u,x,y,90);
      if let Some(i)=s.u.cells.iter().position(|c|c.species==TreeLeaf){
        leaf=Some(i);break;
      }
    }
    let i=leaf.expect("real stock seed first produced a genuinely paid TreeLeaf");
    assert_eq!(s.u.life_trial.as_ref().unwrap().positions[i],Some(actual_owner));
    let (x,y)=(i/s.h,i%s.h);
    let t=s.u.life_trial.as_ref().unwrap();t.audit(&s.u);
    assert_eq!(&s.u.ecology_stats()[25..=26],budget.as_slice());
    s.u.temperatures[i]=temp;
    let body_water=botany::water(s.u.cells[i].rb);assert_eq!(body_water,1);
    if water==0{
      let reserve_site=s.idx(5,8);assert_eq!(s.u.cells[reserve_site].species,Soil);
      assert!(s.u.cells[reserve_site].rb<=5);s.u.cells[reserve_site].rb+=body_water;
      s.u.cells[i].rb=botany::pack(0,botany::nutrient(s.u.cells[i].rb));
    }
    if closed {
      for j in edges(i,s.h,s.u.cells.len()).iter().flatten().copied(){
        if s.u.cells[j].species==Empty{s.u.cells[j]=crate::Cell{species:Wall,ra:0,rb:0,clock:0};}
      }
    }
    s.u.simulation_ticks+=8;s.u.marks.clear();
    assert_eq!(&s.u.ecology_stats()[25..=26],budget.as_slice());
    let before=digest(&s.u);
    begin(mode,true,BTreeSet::new());woodland::step(&mut s.u,x,y,light);let p=end();
    s.u.life_trial.as_ref().unwrap().audit(&s.u);
    assert_eq!(&s.u.ecology_stats()[25..=26],budget.as_slice());
    let real_steam=s.u.cells.iter().filter(|c|c.species==Steam).count();
    assert_eq!(real_steam,usize::from(need_photo));
    assert_eq!(botany::water(s.u.cells[i].rb),water-u8::from(need_photo));
    assert_eq!(p.checks.values().any(|x|x.first_cold.is_some()),mode&&need_cold);
    assert_eq!(p.checks.values().any(|x|x.first_photo.is_some()),mode&&need_photo);
    proofs.push(json!({"before":before,"after":digest(&s.u),"realSteam":real_steam,"remainingWater":botany::water(s.u.cells[i].rb),
     "budget":budget,"cold":mode&&need_cold,"photo":mode&&need_photo,
     "actualSeed":seed,"actualOwner":actual_owner,"realFirstLeaf":i}));
   }
   for k in ["before","after","realSteam","remainingWater","budget","actualSeed","actualOwner","realFirstLeaf"]{assert_eq!(proofs[0][k],proofs[1][k]);}
   a.push(json!({"mode":name,"stock":proofs[0],"observed":proofs[1]}));
 }
 fs::write(env::var("R181_RESULT").unwrap(),serde_json::to_vec(&json!({"guardOnly":true,"rulesUnchanged":true,"witnesses":a})).unwrap()).unwrap();
}
#[test]
#[ignore]
fn r181_woody_cold_window_stock_field(){
 use Species::*;
 let label=env::var("R181_CASE").unwrap();let arm=env::var("R181_ARM").unwrap();
 assert!(matches!(arm.as_str(),"off"|"on"));
 let p=PathBuf::from(env::var("R181_OPEN").unwrap());
 let m:Value=serde_json::from_slice(&fs::read(p.join("open.json")).unwrap()).unwrap();
 assert_eq!(m["label"],json!(&label));
 let (b,h)=(fs::read(p.join("cells.bin")).unwrap(),fs::read(p.join("heat.bin")).unwrap());
 let n=m["n"].as_u64().unwrap() as usize;
 assert_eq!((b.len(),h.len()),(n*n*4,n*n*2));
 for (q,k) in [(&b,"openCellsSha"),(&h,"heatSha")]{assert_eq!(m[k],json!(format!("{:x}",Sha256::digest(q))));}
 let mut s=Scenario::new(n,n);
 for (i,c) in b.chunks_exact(4).enumerate(){
    let sp=match c[0]{0=>Empty,1=>Wall,2=>Sand,3=>Water,13=>Stone,19=>Seed,22=>Soil,25=>TreeSeed,_=>panic!("unexpected open material")};
    assert_eq!(c[3],0);
    s.u.cells[i]=crate::Cell{species:sp,ra:c[1],rb:c[2],clock:c[3]};
    s.u.temperatures[i]=i16::from_le_bytes([h[i*2],h[i*2+1]]);
 }
 s.u.test_shared_bed=true;s.u.seed_initial_simulation(m["evolution"].as_u64().unwrap() as u32);
 s.u.restore_simulation_ticks(m["openingTick"].as_u64().unwrap() as u32);
 Trial::start(&mut s.u,false);
 let t=s.u.life_trial.as_ref().unwrap();let start=s.u.simulation_ticks;
 let marks=m["authoredTreeSeeds"].as_array().unwrap();
 let seeds=marks.iter().map(|z|{
   let j=z["at"].as_u64().unwrap() as usize;
   let k=z["mineralsDebitAt"].as_u64().unwrap() as usize;
   assert_eq!(s.u.cells[j].species,TreeSeed);assert_eq!((s.u.cells[j].ra,s.u.cells[j].rb),(25,0));
   assert_eq!(s.u.cells[k].species,Soil);assert_eq!(u64::from(s.u.cells[k].ra)+1,z["beforeMineral"].as_u64().unwrap());
   let id=t.positions[j].unwrap();let v=&t.records[id];
   assert!(v.species==TreeSeed&&!v.arrival&&v.birth==start&&v.parent.is_none());id
 }).collect::<BTreeSet<_>>();
 assert_eq!(seeds.len(),marks.len());
 let budget=s.u.ecology_stats()[25..=26].to_vec();
 assert_eq!(budget,[m["W"].as_u64().unwrap() as u32,m["N"].as_u64().unwrap() as u32]);
 begin(arm=="on",false,seeds.clone());
 let mut days=vec![];let mut sampled=BTreeMap::new();
 for d in 0..=DAYS{
  if d>0{s.run(DAY_TICKS);}
  let u=&s.u;let t=u.life_trial.as_ref().unwrap();t.audit(u);assert!(!t.no_expiry);
  assert_eq!(u.simulation_ticks,start+d*DAY_TICKS);
  assert_eq!(&u.ecology_stats()[25..=26],budget.as_slice());
  let w=u.ecology_water_ledger();let q=u.ecology_mineral_ledger();
  assert_eq!([w.iter().sum::<u32>(),q.iter().sum::<u32>()],[budget[0],budget[1]]);
  for (id,v) in t.records.iter().enumerate(){
   if v.species==TreeStem&&!v.arrival&&v.parent.is_some_and(|p|seeds.contains(&p))&&
      (7*DAY_TICKS..8*DAY_TICKS).contains(&(u.simulation_ticks-v.birth)){
    assert!(sampled.insert(id,json!([u.simulation_ticks,physically_rooted_leaf(&s,id)])).is_none());
   }
  }
  let kinds=[TreeSeed,TreeRoot,TreeStem,TreeLeaf,Seed,Plant,Fungus,Mite,Predator].map(|sp|u.cells.iter().filter(|z|z.species==sp).count());
  days.push(json!({"day":d,"tick":u.simulation_ticks,"digest":digest(u),"water":w,"mineral":q,"actualCellsBySpecies":kinds}));
 }
 let u=&s.u;let t=u.life_trial.as_ref().unwrap();let p=end();
 let endpoint=|id:usize|{
   let z=&t.records[id];
   json!([id,z.birth,z.finish.map(|(a,b)|(a,format!("{b:?}")))])
 };
 let init=seeds.iter().map(|&id|endpoint(id)).collect::<Vec<_>>();
 let trees=t.records.iter().enumerate().filter(|(_,z)|z.species==TreeStem&&!z.arrival&&z.parent.is_some_and(|i|seeds.contains(&i)))
  .map(|(id,z)|json!([endpoint(id),z.parent.unwrap(),sampled.get(&id),physically_rooted_leaf(&s,id)])).collect::<Vec<_>>();
 let obs=p.checks.into_iter().map(|(id,v)|json!({"id":id,"firstLeaf":v.first_leaf,"firstCold":v.first_cold,
   "firstPhoto":v.first_photo,"coldPhases":v.cold_phases,"coldDays":v.cold_relative_days,"actualDistinctColdTicks":v.cold_ticks})).collect::<Vec<_>>();
 fs::write(env::var("R181_RESULT").unwrap(),serde_json::to_vec(&json!({"case":label,"arm":arm,"opening":m,"days":days,
    "budget":budget,"initialTreeSeeds":init,"realOriginalPlantedDescendants":trees,"readOnlyAnchoredLeafObservation":obs})).unwrap()).unwrap();
}
