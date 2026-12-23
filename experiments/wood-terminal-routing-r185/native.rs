use super::*;
use serde_json::{Value,json};
use sha2::{Digest,Sha256};
use std::{cell::RefCell,collections::{BTreeMap,BTreeSet,VecDeque},env,fs,path::PathBuf};
const DAYS:u32=21;
#[derive(Default)]
struct Tape{fixture:bool,seeds:BTreeSet<usize>,ends:BTreeMap<usize,Value>,residual:[u64;3],
  edge:BTreeMap<(usize,usize),Vec<(u32,usize,u8,u8,u8)>>,recent_photo:BTreeMap<usize,(u32,usize,u8,u8)>,
  positive_low_e_payments:u64 }
thread_local!{static TAPE:RefCell<Option<Tape>>=const{RefCell::new(None)};}
pub(crate) fn enabled()->bool{TAPE.with(|a|a.borrow().is_some())}
fn begin(on:bool,fixture:bool,seeds:BTreeSet<usize>){
 TAPE.with(|p|{let mut p=p.borrow_mut();assert!(p.is_none());*p=on.then(||Tape{fixture,seeds,..Tape::default()});});
}
fn end()->Tape{TAPE.with(|p|p.borrow_mut().take().unwrap_or_default())}
fn relevant(t:&Trial,p:&Tape,i:usize,tick:u32)->Option<usize>{
 let id=t.positions[i]?;let v=&t.records[id];assert_eq!(v.species,Species::TreeStem);
 if v.arrival||tick-v.birth>=7*DAY_TICKS{return None;}
 if p.fixture{return Some(id);}
 p.seeds.contains(&v.parent?).then_some(id)
}
pub(crate) fn edge(u:&Universe,i:usize,j:usize,a:Cell,b:Cell,q:i16){
 let t=u.life_trial.as_ref().unwrap();let tick=u.simulation_ticks;
 assert!(woodland::tissue(a.species)&&woodland::tissue(b.species));
 assert_eq!(q,(i16::from(a.ra)-i16::from(b.ra))/5);
 assert_eq!((u.cells[i].ra,u.cells[j].ra),((i16::from(a.ra)-q) as u8,(i16::from(b.ra)+q) as u8));
 let (recipient,donor,recipient_e,donor_e)=if a.ra==1{(i,j,a.ra,b.ra)}else{(j,i,b.ra,a.ra)};
 if !matches!(u.cells[recipient].species,Species::TreeRoot|Species::TreeStem){return;}
 let paid_e=q.unsigned_abs() as u8;
 TAPE.with(|p|{let mut p=p.borrow_mut();let p=p.as_mut().unwrap();
  let Some(id)=relevant(t,p,recipient,tick)else{return;};
  if t.records[id].finish.is_some()||t.positions[donor]!=Some(id){return;}
  if paid_e>0{p.positive_low_e_payments+=1;return;}
  let matches=p.edge.entry((id,recipient)).or_default();
  matches.retain(|e|e.0==tick);
  matches.push((tick,donor,recipient_e,donor_e,paid_e));
 });
}
pub(crate) fn photo_paid(u:&Universe,i:usize,j:usize,light:u8,held:u8,e:u8){
 let t=u.life_trial.as_ref().unwrap();let tick=u.simulation_ticks;
 assert_eq!((u.cells[i].species,u.cells[j].species),(Species::TreeLeaf,Species::Steam));
 assert_eq!(held+1,botany::water(u.cells[i].rb));
 assert!(light>=33&&(4..=44).contains(&u.temperatures[i])&&e>=22);
 TAPE.with(|p|{let mut p=p.borrow_mut();let p=p.as_mut().unwrap();
  let Some(id)=relevant(t,p,i,tick)else{return;};
  if t.records[id].finish.is_none(){p.recent_photo.insert(id,(tick,i,held,e));}
 });
}
pub(crate) fn about_to_lose(u:&Universe,i:usize,cause:Outcome){
 use Species::*;
 let h=u.height as usize;let t=u.life_trial.as_ref().unwrap();let tick=u.simulation_ticks;let c=u.cells[i];
 if !woodland::tissue(c.species){return;}
 let kind=match c.species{TreeRoot=>0,TreeStem=>1,TreeLeaf=>2,_=>unreachable!()};
 TAPE.with(|p|{
  let mut p=p.borrow_mut();let p=p.as_mut().unwrap();
  let Some(id)=relevant(t,p,i,tick)else{return;};let a=&t.records[id];
  if a.finish.is_some(){p.residual[kind]+=1;return;}
  if kind==2||a.parts[kind+1]!=1{return;}
  // This original event now removes the last living functional Root or Stem.
  // Examine the truly connected same-owner part before stock removes it.
  let mut connected=BTreeSet::from([i]);let mut queue=VecDeque::from([(i,0usize)]);
  let mut res=[0u32;4];let mut roles=[0u32;3];let mut real_root_touches=0u32;
  let mut nearest_meaningful:Option<(usize,usize,Cell)>=None;
  while let Some((k,d))=queue.pop_front(){
   let z=u.cells[k];let n=match z.species{TreeRoot=>0,TreeStem=>1,TreeLeaf=>2,_=>unreachable!()};
   roles[n]+=1;res[0]+=u32::from(z.ra);res[1]+=u32::from(botany::water(z.rb));res[2]+=u32::from(botany::nutrient(z.rb));
   res[3]+=u32::from(d>0&&z.ra>=8);
   if d>0&&z.ra>=8&&nearest_meaningful.is_none(){nearest_meaningful=Some((d,k,z));}
   let edges=edges(k,h,u.cells.len());
   if n==0&&edges.iter().flatten().any(|&a|matches!(u.cells[a].species,Soil|Organic)){real_root_touches+=1;}
   for j in edges.iter().flatten().copied(){
    if woodland::tissue(u.cells[j].species)&&t.positions[j]==Some(id)&&connected.insert(j){queue.push_back((j,d+1));}
   }
  }
  if cause==Outcome::Exhausted{assert!(c.ra<=1);}
  let no_pay=p.edge.get(&(id,i)).into_iter().flat_map(|v|v.iter()).filter(|(at,k,own,donor,gain)|
      *at==tick&&*own==1&&*gain==0&&(4..=5).contains(donor)&&connected.contains(k)&&
      u.cells[*k].ra>=4&&t.positions[*k]==Some(id)).collect::<Vec<_>>();
  let prior=p.recent_photo.get(&id).copied();
  let same_owner_local_debit_gap=cause==Outcome::Exhausted&&c.ra==1&&
    (2..=44).contains(&u.temperatures[i])&&real_root_touches>0&&!no_pay.is_empty();
  let route_energy_elsewhere=cause==Outcome::Exhausted&&real_root_touches>0&&nearest_meaningful.is_some();
  let systemic_depletion=cause==Outcome::Exhausted&&res[0]<=8&&res[1]==0&&prior.is_some();
  let row=json!({"owner":id,"tick":tick,"born":a.birth,"cause":format!("{cause:?}"),"finalNativeCell":c,
   "i":i,"degrees":u.temperatures[i],"lastRole":format!("{:?}",c.species),"realOriginalParts":a.parts,
   "realConnectedRootsStemsLeaves":roles,"connectedEWaterNAndOtherE8Cells":res,"realRootSoilOrLitterTouches":real_root_touches,
   "recentLastTruePaidPhoto":prior,"closestOwnConnectedE8Cell":nearest_meaningful,"actualSamePassStockZeroTransferEdges":no_pay,
   "actualLocalQuantizationWindow":same_owner_local_debit_gap,"actualEnergyElsewhere":route_energy_elsewhere,
   "actualConnectedDepletionAfterEarlierPaidPhoto":systemic_depletion});
  assert!(p.ends.insert(id,row).is_none());
 });
}
fn report(p:Tape,t:&Trial)->Value{
 for (&id,w) in &p.ends {
  let a=&t.records[id];let (i,c,ta)=a.endpoint.expect("stock native endpoint");
  assert_eq!((w["i"].as_u64().unwrap(),w["finalNativeCell"].clone(),w["degrees"].as_i64().unwrap()),(i as u64,json!(c),i64::from(ta)));
  let (time,cause)=a.finish.unwrap();
  assert_eq!(w["tick"],json!(time));assert_eq!(w["cause"],json!(format!("{cause:?}")));
 }
 json!({"firstWholeEnds":p.ends,"laterResidualLossesByRole":p.residual,"actualStockPositiveTransfersToSameFamilyE1":p.positive_low_e_payments})
}
fn digest(u:&Universe)->String{
 let v=json!({"cells":u.cells,"heat":u.temperatures,"birth":u.birth,"tick":u.simulation_ticks,
  "generation":u.generation as u32,"thermalTick":u.thermal_tick as u32,"wind":u.winds,"burns":u.burns,
  "rng":u.simulation_random_state(),"weather":u.weather_checkpoint(),"bank":u.shared_bed_checkpoint(),
  "arrivals":u.natural_colony_arrivals(),"life":u.life_trial.as_ref().unwrap()});
 format!("{:x}",Sha256::digest(serde_json::to_vec(&v).unwrap()))
}
fn budget(u:&Universe)->Vec<u32>{u.ecology_stats()[25..=26].to_vec()}
fn assert_ledger(u:&Universe,expected:&[u32]){
 assert_eq!(budget(u).as_slice(),expected);
 assert_eq!([u.ecology_water_ledger().iter().sum::<u32>(),u.ecology_mineral_ledger().iter().sum::<u32>()].as_slice(),expected);
 u.life_trial.as_ref().unwrap().audit(u);
}
fn edges(i:usize,h:usize,n:usize)->[Option<usize>;4]{
 [if i%h+1<h{Some(i+1)}else{None},i.checked_sub(h),if i+h<n{Some(i+h)}else{None},if i%h>0{Some(i-1)}else{None}]
}
fn initial()->(Scenario,usize,usize,usize,usize,usize,Vec<u32>){
 use Species::*;
 let mut s=Scenario::new(11,13);let x=5;let y=5;let seed_at=s.idx(x,y);let root=s.idx(x,y+1);
 s.u.temperatures.fill(17);s.set_with(x,y,TreeSeed,25,0);
 s.set_with(x,y+1,Soil,7,5);s.set_with(x,y+2,Soil,7,5);
 s.set_with(x,y+3,Soil,5,4);s.set_with(x-1,y+1,Soil,6,5);s.set_with(x+1,y+1,Soil,6,5);
 // Both alternate donors and isolated real storage already exist before germination.
 s.set_with(x-1,y+2,Soil,5,0);s.set_with(x+1,y+2,Soil,5,0);
 for y in 1..=8{s.set_with(0,y,Soil,0,0);}
 s.u.seed_initial_simulation(2517623189);s.u.restore_simulation_ticks(16);
 Trial::start(&mut s.u,false);lifecycle::born(&mut s.u,seed_at);s.u.marks.clear();
 let baseline=budget(&s.u);let seed=s.u.life_trial.as_ref().unwrap().positions[seed_at].unwrap();
 for _ in 0..64{
  s.u.simulation_ticks+=8;s.u.marks.clear();woodland::step(&mut s.u,x,y,90);
  if s.u.cells[seed_at].species==TreeStem{break;}
 }
 let t=s.u.life_trial.as_ref().unwrap();let owner=t.positions[seed_at].unwrap();
 assert!(s.u.cells[seed_at].species==TreeStem&&owner>seed&&t.records[owner].parent==Some(seed)&&
  matches!(t.records[seed].finish,Some((_,lifecycle::Outcome::Germinated))));
 let mut leaf=None;
 for _ in 0..128{
  s.u.simulation_ticks+=8;s.u.marks.clear();woodland::transport(&mut s.u);woodland::step(&mut s.u,x,y,90);
  if let Some(i)=s.u.cells.iter().position(|c|c.species==TreeLeaf){leaf=Some(i);break;}
 }
 let leaf=leaf.expect("original planted TreeSeed must grow real first leaf");
 let t=s.u.life_trial.as_ref().unwrap();
 for i in [root,seed_at,leaf]{assert_eq!(t.positions[i],Some(owner));}
 assert_eq!((s.u.cells[root].species,s.u.cells[leaf].species),(TreeRoot,TreeLeaf));
 assert_eq!(s.u.cells.iter().filter(|c|c.species==TreeRoot).count(),1);
 assert_eq!(s.u.cells.iter().filter(|c|c.species==TreeLeaf).count(),1);
 assert_ledger(&s.u,&baseline);
 (s,seed,owner,seed_at,root,leaf,baseline)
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
fn r185_actual_last_organ_budget_stock_guard(){
 use Species::*;
 let mut cases=vec![];
 for name in ["root-last-warm-real-stock-zero-pay","stock-positive-quantum-real-root-stays",
   "stem-last-then-real-residual-root","root-temperature-not-energy-quantum"]{
  let mut rows=vec![];
  for on in [false,true]{
   let (mut s,seed,id,stem,root,leaf,budget)=initial();
   let when=(s.u.simulation_ticks/384+1)*384;
   let h=s.h;
   let i=if name=="stem-last-then-real-residual-root"{stem}else{root};
   let donor_e=if name=="stock-positive-quantum-real-root-stays"{6}else{5};
   s.u.cells[stem].ra=if i==stem{1}else{donor_e};
   s.u.cells[root].ra=1;s.u.cells[leaf].ra=if i==stem{1}else{donor_e};
   s.u.simulation_ticks=when;s.u.marks.clear();
   assert_eq!(s.u.life_trial.as_ref().unwrap().records[id].parts,[3,1,1]);
   assert_ledger(&s.u,&budget);let before=digest(&s.u);
   begin(on,true,BTreeSet::new());woodland::transport(&mut s.u);
   let carried=s.u.cells[root].ra;
   assert_eq!(carried,if donor_e==6{2}else{1});
   if name=="root-temperature-not-energy-quantum"{s.u.temperatures[root]=59;}
   woodland::step(&mut s.u,i/h,i%h,90);
   let same_alive=name=="stock-positive-quantum-real-root-stays";
   assert_eq!(s.u.life_trial.as_ref().unwrap().records[id].finish.is_none(),same_alive);
   assert_eq!(s.u.cells[i].species,if same_alive{TreeRoot}else{Organic});
   if name=="stem-last-then-real-residual-root"{
    s.u.simulation_ticks=when+384;s.u.marks.clear();
    assert_eq!(s.u.life_trial.as_ref().unwrap().records[id].finish,Some((when,Outcome::Exhausted)));
    assert_eq!(s.u.cells[root].species,TreeRoot);
    assert_eq!(s.u.life_trial.as_ref().unwrap().positions[root],Some(id));
    woodland::step(&mut s.u,root/h,root%h,90);
    assert_eq!(s.u.cells[root].species,Organic);
   }
   assert_ledger(&s.u,&budget);
   let actual=s.u.life_trial.as_ref().unwrap().records[id].finish.map(|(a,b)|json!([a,format!("{b:?}")]));
   let v=report(end(),s.u.life_trial.as_ref().unwrap());let found=v["firstWholeEnds"].get(id.to_string().as_str());
   assert_eq!(found.is_some(),on&&!same_alive);
   if let Some(f)=found {
    assert_eq!(f["i"],json!(i));assert_eq!(f["tick"],json!(when));
    assert_eq!(f["actualLocalQuantizationWindow"],json!(name=="root-last-warm-real-stock-zero-pay"));
    assert_eq!(f["lastRole"],json!(if i==root{"TreeRoot"}else{"TreeStem"}));
   }
   assert_eq!(v["actualStockPositiveTransfersToSameFamilyE1"],json!(u64::from(on&&same_alive)));
   assert_eq!(v["laterResidualLossesByRole"][0],json!(u64::from(on&&i==stem)));
   rows.push(json!({"before":before,"after":digest(&s.u),"originalSeed":seed,"originalOwner":id,
    "pairedBudget":budget,"stockNativeWholeEnd":actual,"energyAtOriginalRootAfterSap":carried,"observer":v}));
  }
  for k in ["before","after","originalSeed","originalOwner","pairedBudget","stockNativeWholeEnd","energyAtOriginalRootAfterSap"]{
   assert_eq!(rows[0][k],rows[1][k]);
  }
  cases.push(json!({"case":name,"stock":rows[0],"observed":rows[1]}));
 }
 fs::write(env::var("R185_RESULT").unwrap(),serde_json::to_vec(&json!({"stockOnly":true,"normalAge":true,"observerParity":true,
  "fixtureDirectNativeNotField":true,"actualSameBodyPaidOrTruncated":true,"cases":cases})).unwrap()).unwrap();
}
#[test]
#[ignore]
fn r185_actual_last_organ_budget_stock_field(){
 use Species::*;
 let label=env::var("R185_CASE").unwrap();let arm=env::var("R185_ARM").unwrap();
 assert!(matches!(arm.as_str(),"off"|"on"));
 let p=PathBuf::from(env::var("R185_OPEN").unwrap());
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
 let u=&s.u;let t=u.life_trial.as_ref().unwrap();let p=report(end(),t);
 let endpoint=|id:usize|{
   let z=&t.records[id];
   json!([id,z.birth,z.finish.map(|(a,b)|(a,format!("{b:?}")))])
 };
 let init=seeds.iter().map(|&id|endpoint(id)).collect::<Vec<_>>();
 let trees=t.records.iter().enumerate().filter(|(_,z)|z.species==TreeStem&&!z.arrival&&z.parent.is_some_and(|i|seeds.contains(&i)))
  .map(|(id,z)|json!([endpoint(id),z.parent.unwrap(),sampled.get(&id),physically_rooted_leaf(&s,id)])).collect::<Vec<_>>();
 fs::write(env::var("R185_RESULT").unwrap(),serde_json::to_vec(&json!({"case":label,"arm":arm,"opening":m,"days":days,
    "budget":budget,"initialTreeSeeds":init,"realOriginalPlantedDescendants":trees,"terminalOrganAudit":p,"nativeEarlyCutoff":7*DAY_TICKS})).unwrap()).unwrap();
}
