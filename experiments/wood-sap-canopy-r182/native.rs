use super::*;
use serde_json::{Value,json};
use sha2::{Digest,Sha256};
use std::{cell::RefCell,collections::{BTreeMap,BTreeSet,VecDeque},env,fs,path::PathBuf};
const DAYS:u32=21;
const K:usize=5;
#[derive(Default)]
struct Channel { first:Option<Value>,phases:BTreeSet<u32>,days:BTreeSet<u32>,last:Option<u32>,ticks:u32 }
#[derive(Default)]
struct Record{ channels:[Channel;K] }
#[derive(Default)]
struct Tape{active_fixture:bool,seed_set:BTreeSet<usize>,checks:BTreeMap<usize,Record>,post_end_tissues:[u64;K]}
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
 if p.active_fixture{return Some(o);}
 if v.arrival{return None;}
 let seed=v.parent?;
 p.seed_set.contains(&seed).then_some(o)
}
pub(crate) fn witness(u:&Universe,i:usize,j:Option<usize>,kind:usize,light:u8,e:u8,w:u8){
 use Species::*;
 let t=u.life_trial.as_ref().unwrap();let temp=u.temperatures[i];let src=u.cells[i].species;
 if let Some(k)=j {assert_ne!(i,k);}
 match kind{
   0=>{let k=j.unwrap();let c=u.cells[k];assert_eq!((src,c.species),(TreeRoot,Soil));assert!(c.ra>0&&c.rb>0&&
         u.temperatures[k]>0&&temp>=2&&w>0&&(36..66).contains(&e));}
   1=>{assert_eq!(src,TreeLeaf);assert!(j.is_none()&&(4..=44).contains(&temp)&&light>=33&&e<=80&&w>0);}
   2=>{assert_eq!((src,u.cells[j.unwrap()].species),(TreeLeaf,Empty));assert!((4..=44).contains(&temp)&&light>=33&&e<=80&&w==0);}
   3=>{assert_eq!((src,u.cells[j.unwrap()].species),(TreeLeaf,Steam));assert!((4..=44).contains(&temp)&&light>=33);}
   4=>{let k=j.unwrap();assert_eq!((src,u.cells[k].species),(TreeRoot,TreeRoot));assert_eq!(t.positions[i],t.positions[k]);}
   _=>panic!("unexpected observation channel"),
 }
 WOODY.with(|p|{
  let mut p=p.borrow_mut();let p=p.as_mut().unwrap();
  let Some(id)=owner(t,p,i)else{return;};
  // The original Trial ends a tree once it has lost a functional root
  // or stem. Native physical tissues can still act before they disappear.
  // They do not contribute any more opportunities to the living cohort.
  if let Some((ended,_))=t.records[id].finish{
      assert!(ended<=u.simulation_ticks);p.post_end_tissues[kind]+=1;return;
  }
  let age=u.simulation_ticks-t.records[id].birth;
  if age>=7*DAY_TICKS{return;}
  let r=&mut p.checks.entry(id).or_default().channels[kind];
  if r.first.is_none(){r.first=Some(json!([u.simulation_ticks,i,j,temp,light,e,w,j.map(|a|u.cells[a])]));}
  if r.last!=Some(u.simulation_ticks){r.ticks+=1;r.last=Some(u.simulation_ticks);}
  r.phases.insert(age/lifecycle::TICKS_PER_PHASE);r.days.insert(age/DAY_TICKS);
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
fn r182_wood_sap_canopy_stock_guard(){
 use Species::*;
 let mut all=vec![];
 for (name,typ,expected) in [("root-reserve-shadow",0,Some(0)),("root-too-low",0,None),
      ("wet-closed-canopy",1,Some(1)),("dry-open-canopy",1,Some(2)),
      ("true-open-paid-photo",1,Some(3)),("cold-no-warm-shadow",1,None),
      ("post-end-wet-leaf",1,None)]{
   let mut rows=vec![];
   for on in [false,true]{
    let mut s=Scenario::new(11,13);let x=5;let y=5;let seed_at=s.idx(x,y);let root_at=s.idx(x,y+1);
    s.u.temperatures.fill(17);
    s.set_with(x,y,TreeSeed,25,0);
    s.set_with(x,y+1,Soil,7,5);s.set_with(x,y+2,Soil,7,5);
    s.set_with(x,y+3,Soil,5,4);s.set_with(x-1,y+1,Soil,6,5);s.set_with(x+1,y+1,Soil,6,5);
    s.u.seed_initial_simulation(2517623189);s.u.restore_simulation_ticks(16);
    Trial::start(&mut s.u,false);lifecycle::born(&mut s.u,seed_at);s.u.marks.clear();
    let budget=s.u.ecology_stats()[25..=26].to_vec();
    let seed=s.u.life_trial.as_ref().unwrap().positions[seed_at].unwrap();
    for _ in 0..64{
     s.u.simulation_ticks+=8;s.u.marks.clear();
     woodland::step(&mut s.u,x,y,90);
     if s.u.cells[seed_at].species==TreeStem{break;}
    }
    let t=s.u.life_trial.as_ref().unwrap();let actual_owner=t.positions[seed_at].unwrap();
    assert!(s.u.cells[seed_at].species==TreeStem&&actual_owner>seed&&t.records[actual_owner].parent==Some(seed)&&
       matches!(t.records[seed].finish,Some((_,lifecycle::Outcome::Germinated))));
    let mut leaf=None;
    for _ in 0..128{
     s.u.simulation_ticks+=8;s.u.marks.clear();
     woodland::transport(&mut s.u);woodland::step(&mut s.u,x,y,90);
     if let Some(i)=s.u.cells.iter().position(|c|c.species==TreeLeaf){leaf=Some(i);break;}
    }
    let leaf=leaf.expect("original seed grew a genuine native leaf");
    let i=if typ==0{root_at}else{leaf};let (xx,yy)=(i/s.h,i%s.h);
    assert_eq!(s.u.life_trial.as_ref().unwrap().positions[i],Some(actual_owner));
    if typ==0 {
       assert_eq!(s.u.cells[i].species,TreeRoot);
       assert!(botany::water(s.u.cells[i].rb)>0);
       assert!(edges(i,s.h,s.u.cells.len())[..3].iter().flatten().any(|&j|s.u.cells[j].species==Soil&&s.u.cells[j].ra>0&&s.u.cells[j].rb>0));
       // Only the synthetic guard sets this input; field observes the genuine computed stock values.
       s.u.cells[i].ra=if name=="root-reserve-shadow"{46}else{25};
    }
    if name=="dry-open-canopy"{
       assert_eq!(botany::water(s.u.cells[i].rb),1);
       let dst=s.idx(5,8);assert_eq!(s.u.cells[dst].species,Soil);assert!(s.u.cells[dst].rb<6);
       s.u.cells[dst].rb+=1;s.u.cells[i].rb=botany::pack(0,botany::nutrient(s.u.cells[i].rb));
    }
    if matches!(name,"wet-closed-canopy"|"cold-no-warm-shadow") {
       for j in edges(i,s.h,s.u.cells.len()).iter().flatten().copied(){
         if s.u.cells[j].species==Empty{s.u.cells[j]=crate::Cell{species:Wall,ra:0,rb:0,clock:0};}
       }
    }
    if name=="cold-no-warm-shadow"{s.u.temperatures[i]=3;}
    if name=="post-end-wet-leaf"{
       assert_eq!(s.u.life_trial.as_ref().unwrap().records[actual_owner].parts[2],1);
       s.u.temperatures[seed_at]=59;s.u.simulation_ticks+=8;s.u.marks.clear();
       woodland::step(&mut s.u,x,y,90);
       let t=s.u.life_trial.as_ref().unwrap();
       assert_eq!(t.records[actual_owner].finish,Some((s.u.simulation_ticks,lifecycle::Outcome::Temperature)));
       assert_eq!((s.u.cells[seed_at].species,s.u.cells[i].species,t.positions[i]),(Organic,TreeLeaf,Some(actual_owner)));
    }
    s.u.simulation_ticks+=8;s.u.marks.clear();
    assert_eq!(&s.u.ecology_stats()[25..=26],budget.as_slice());
    let before=digest(&s.u);
    begin(on,true,BTreeSet::new());woodland::step(&mut s.u,xx,yy,90);let d=end();
    s.u.life_trial.as_ref().unwrap().audit(&s.u);
    assert_eq!(&s.u.ecology_stats()[25..=26],budget.as_slice());
    let kinds=d.checks.values().flat_map(|a|a.channels.iter().enumerate().filter(|(_,v)|v.first.is_some()).map(|(k,_)|k)).collect::<Vec<_>>();
    let want:Vec<usize> = if on{expected.into_iter().collect::<Vec<_>>()}else{vec![]};
    assert_eq!(kinds,want);
    let steam=s.u.cells.iter().filter(|c|c.species==Steam).count();
    assert_eq!(steam,usize::from(matches!(name,"true-open-paid-photo"|"post-end-wet-leaf")));
    assert_eq!(d.post_end_tissues[3],u64::from(on&&name=="post-end-wet-leaf"));
    rows.push(json!({"prior":before,"end":digest(&s.u),"budget":budget,"actualSeed":seed,"actualOwner":actual_owner,
      "actualLeaf":leaf,"actualSteam":steam,"observed":kinds,"postWholeEndTissuesExcluded":d.post_end_tissues}));
   }
   for k in ["prior","end","budget","actualSeed","actualOwner","actualLeaf","actualSteam"]{assert_eq!(rows[0][k],rows[1][k]);}
   all.push(json!({"case":name,"stock":rows[0],"observed":rows[1]}));
 }
 fs::write(env::var("R182_RESULT").unwrap(),serde_json::to_vec(&json!({"guardOnly":true,"noBehaviorChange":true,"cases":all})).unwrap()).unwrap();
}
#[test]
#[ignore]
fn r182_wood_sap_canopy_stock_field(){
 use Species::*;
 let label=env::var("R182_CASE").unwrap();let arm=env::var("R182_ARM").unwrap();
 assert!(matches!(arm.as_str(),"off"|"on"));
 let p=PathBuf::from(env::var("R182_OPEN").unwrap());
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
 let obs=p.checks.into_iter().map(|(id,v)|json!({"id":id,"channels":v.channels.iter().map(|e|json!({
   "first":e.first,"phases":e.phases,"days":e.days,"ticks":e.ticks})).collect::<Vec<_>>()})).collect::<Vec<_>>();
 fs::write(env::var("R182_RESULT").unwrap(),serde_json::to_vec(&json!({"case":label,"arm":arm,"opening":m,"days":days,
    "budget":budget,"initialTreeSeeds":init,"realOriginalPlantedDescendants":trees,"wholeOwnerBudgetWitnesses":obs,"postWholeEndTissuesExcluded":p.post_end_tissues})).unwrap()).unwrap();
}
