use super::*;
use serde_json::{Value,json};
use sha2::{Digest,Sha256};
use std::{cell::RefCell,collections::{BTreeMap,BTreeSet,VecDeque},env,fs,path::PathBuf};

const DAYS:u32=21;
const WINDOW:u32=32;
#[derive(Default)]
struct Events{probes:BTreeMap<u32,Value>,paid:BTreeSet<u32>,dry_open:BTreeSet<u32>}
#[derive(Default)]
struct Tape{fixture:bool,seed_ids:BTreeSet<usize>,events:BTreeMap<usize,Events>,cross_collar_stamps:u64}
thread_local!{static TAPE:RefCell<Option<Tape>>=const{RefCell::new(None)};}
pub(crate) fn enabled()->bool{TAPE.with(|p|p.borrow().is_some())}
fn begin(on:bool,fixture:bool,seeds:BTreeSet<usize>){
 TAPE.with(|p|{let mut p=p.borrow_mut();assert!(p.is_none());*p=on.then(||Tape{fixture,seed_ids:seeds,..Tape::default()});});
}
fn end()->Tape{TAPE.with(|p|p.borrow_mut().take().unwrap_or_default())}
fn owner(t:&Trial,p:&Tape,i:usize,when:u32)->Option<usize>{
 let id=t.positions[i]?;let q=&t.records[id];
 assert_eq!(q.species,Species::TreeStem);
 if q.finish.is_some()||q.arrival||when-q.birth>=7*DAY_TICKS{return None;}
 if p.fixture{return Some(id);}
 p.seed_ids.contains(&q.parent?).then_some(id)
}
pub(crate) fn before_root(u:&Universe,i:usize,d:[Option<usize>;4]){
 use Species::*;
 assert_eq!(u.cells[i].species,TreeRoot);
 if botany::water(u.cells[i].rb)>1||!matches!(lifecycle::stage_at(u,i),lifecycle::Stage::Young){return;}
 let Some(stem)=d[3]else{return;};
 if u.cells[stem].species!=TreeStem||u.birth[stem]!=u.birth[i]||
     d.iter().flatten().any(|&j|u.cells[j].species==Soil&&u.temperatures[j]>0&&u.cells[j].rb>0){return;}
 let h=u.height as usize;
 let op=d.iter().flatten().copied().filter(|&j|u.cells[j].species==Soil&&u.temperatures[j]>0&&u.cells[j].rb==0&&j%h+1<h)
   .map(|j|(j,j+1)).find(|&(_,k)|k!=i&&u.cells[k].species==Soil&&u.temperatures[k]>0&&u.cells[k].rb>=2);
 let Some((gap,donor))=op else{return;};
 let t=u.life_trial.as_ref().unwrap();let tick=u.simulation_ticks;
 TAPE.with(|p|{
  let mut p=p.borrow_mut();let p=p.as_mut().unwrap();
  let Some(id)=owner(t,p,i,tick)else{return;};
  if t.positions[stem]!=Some(id){p.cross_collar_stamps+=1;return;}
  p.events.entry(id).or_default().probes.entry(tick).or_insert_with(||json!({"root":i,"collar":stem,
    "gap":gap,"donor":donor,"actualRootW":botany::water(u.cells[i].rb),"actualGapW":u.cells[gap].rb,
    "actualDonorW":u.cells[donor].rb,"gapDegrees":u.temperatures[gap],"donorDegrees":u.temperatures[donor],
    "stockCapillaryCycle":(u.thermal_tick/8)%2==0}));
 });
}
pub(crate) fn stock_water_paid(u:&Universe,i:usize,j:usize,before:(u8,u8)){
 assert_eq!((u.cells[i].species,u.cells[j].species),(Species::TreeRoot,Species::Soil));
 assert!(before.1>0);assert_eq!((botany::water(u.cells[i].rb),u.cells[j].rb),(before.0+1,before.1-1));
 let t=u.life_trial.as_ref().unwrap();let tick=u.simulation_ticks;
 TAPE.with(|p|{let mut p=p.borrow_mut();let p=p.as_mut().unwrap();
  if let Some(id)=owner(t,p,i,tick){p.events.entry(id).or_default().paid.insert(tick);}
 });
}
pub(crate) fn dry_open_leaf(u:&Universe,i:usize,j:usize,light:u8,e:u8,w:u8){
 assert_eq!((u.cells[i].species,u.cells[j].species),(Species::TreeLeaf,Species::Empty));
 assert!((4..=44).contains(&u.temperatures[i])&&light>=33&&e<=80&&w==0);
 let t=u.life_trial.as_ref().unwrap();let tick=u.simulation_ticks;
 TAPE.with(|p|{let mut p=p.borrow_mut();let p=p.as_mut().unwrap();
  if let Some(id)=owner(t,p,i,tick){p.events.entry(id).or_default().dry_open.insert(tick);}
 });
}
fn outcome(v:&Events,tick:u32,outer_stop:u32,whole_end:Option<u32>)->(usize,bool){
 let stop=tick+WINDOW;
 let complete=stop<=outer_stop&&whole_end.map_or(true,|a|a>stop);
 let window_pay=v.paid.range(tick..=stop).next().is_some();
 let dry=v.dry_open.range(tick.saturating_sub(WINDOW)..=stop).next().is_some();
 (if !complete{2}else if window_pay{0}else{1},dry)
}
fn report(p:Tape,t:&Trial,clock:u32)->Value{
 let mut out=vec![];
 for (id,v) in p.events{
  let row=&t.records[id];let mut kinds=[0u32;3];let mut dry_persistent_days=BTreeSet::new();
  let mut dry_persistent_phases=BTreeSet::new();let mut first:[Option<Value>;3]=[None,None,None];
  let mut witness:[Option<Value>;2]=[None,None];
  for (tick,geometry) in &v.probes{
   let (k,dry)=outcome(&v,*tick,clock,row.finish.map(|(b,_)|b));
   kinds[k]+=1;
   let age=*tick-row.birth;
   let proof=json!({"tick":tick,"age":age,"geometry":geometry,"paidAtOrAfter":v.paid.range(*tick..=(*tick+WINDOW)).next(),
     "dryOpenAtWithin":v.dry_open.range(tick.saturating_sub(WINDOW)..=(*tick+WINDOW)).next()});
   if first[k].is_none(){first[k]=Some(proof.clone());}
   if k==1&&dry {
    let phase=age/lifecycle::TICKS_PER_PHASE;let day=age/DAY_TICKS;
    dry_persistent_phases.insert(phase);
    if dry_persistent_days.insert(day)&&witness[0].is_none(){witness[0]=Some(proof.clone());}
    else if dry_persistent_days.len()>=2&&witness[1].is_none(){witness[1]=Some(proof);}
   }
  }
  out.push(json!({"owner":id,"birth":row.birth,"wholeEnd":row.finish.map(|(z,c)|(z,format!("{c:?}"))),
    "probeCount":v.probes.len(),"paidTicks":v.paid.len(),"dryOpenTicks":v.dry_open.len(),
    "quickStockPaidPersistentCensored":kinds,"firstEach":first,"dryLinkedUnpaidPhases":dry_persistent_phases,
    "dryLinkedUnpaidDays":dry_persistent_days,"firstTwoDryLinkedUnpaidDays":witness}));
 }
 json!({"owners":out,"crossCollarStampsExcluded":p.cross_collar_stamps})
}
fn water(c:Cell)->u8{botany::water(c.rb)}
fn n(c:Cell)->u8{botany::nutrient(c.rb)}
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
fn r184_stock_native_recharge_guard(){
 use Species::*;
 let mut cases=vec![];
 for name in ["actual-stock-capillary-followup","last-unit-cannot-qualify","same-real-probe-early-end-censored"]{
  let mut rows=vec![];
  for on in [false,true]{
   let (mut s,seed,id,stem,root,leaf,budget)=initial();
   let h=s.h;let donor=root+2;let gap=root+1;
   let mut account=0u32;
   for i in [gap,root-h,root+h,donor,root-h+1,root+h+1]{
    assert_eq!(s.u.cells[i].species,Soil);account+=u32::from(s.u.cells[i].rb);s.u.cells[i].rb=0;
   }
   for i in [root,stem,leaf]{
    let c=s.u.cells[i];account+=u32::from(water(c));s.u.cells[i].rb=botany::pack(0,n(c));
   }
   let start=if name=="last-unit-cannot-qualify"{1}else{2};s.u.cells[donor].rb=start;account-=u32::from(start);
   for y in 1..=8{let i=s.idx(0,y);let w=account.min(4);account-=w;s.u.cells[i].rb=w as u8;}
   assert_eq!(account,0);
   assert_ledger(&s.u,&budget);let before=digest(&s.u);
   begin(on,true,BTreeSet::new());s.u.simulation_ticks+=8;s.u.thermal_tick=8;s.u.marks.clear();
   let t0=s.u.simulation_ticks;
   super::super::soil::step(&mut s.u);
   assert_eq!((s.u.cells[gap].rb,s.u.cells[donor].rb),(0,start));
   woodland::transport(&mut s.u);
   woodland::step(&mut s.u,leaf/h,leaf%h,90);
   assert_eq!(water(s.u.cells[root]),0);
   s.u.simulation_ticks+=8;s.u.thermal_tick=16;s.u.marks.clear();
   let mut actual_old_recharge=false;
   if name=="same-real-probe-early-end-censored"{
    s.u.temperatures[stem]=59;
    woodland::step(&mut s.u,stem/h,stem%h,90);
    assert_eq!(s.u.life_trial.as_ref().unwrap().records[id].finish,Some((t0+8,Outcome::Temperature)));
   }else{
    super::super::soil::step(&mut s.u);
    assert_eq!((s.u.cells[gap].rb,s.u.cells[donor].rb),(u8::from(start==2),1));
    woodland::transport(&mut s.u);actual_old_recharge=start==2;
    assert_eq!(water(s.u.cells[root]),u8::from(actual_old_recharge));
   }
   s.u.simulation_ticks=t0+WINDOW+8;
   assert_ledger(&s.u,&budget);let t=s.u.life_trial.as_ref().unwrap();
   let v=report(end(),t,s.u.simulation_ticks);
   let observed=if on{v["owners"].as_array().unwrap().iter().find(|q|q["owner"]==json!(id))}else{None};
   if on{
    let e=observed.expect("dry native leaf produced true observation");
    assert!(e["dryOpenTicks"].as_u64().unwrap()>=1);
    let counts=match name{"actual-stock-capillary-followup"=>[1,0,0],"last-unit-cannot-qualify"=>[0,0,0],_=>[0,0,1]};
    assert_eq!(e["quickStockPaidPersistentCensored"],json!(counts));
    if actual_old_recharge{
     assert_eq!(e["firstEach"][0]["tick"],json!(t0));assert_eq!(e["firstEach"][0]["paidAtOrAfter"],json!(t0+8));
    }
   }else{assert!(v["owners"].as_array().unwrap().is_empty());}
   rows.push(json!({"before":before,"after":digest(&s.u),"budget":budget,"originalSeed":seed,"originalOwner":id,
      "actualNativeStockRecharge":actual_old_recharge,"witness":v}));
  }
  for k in ["before","after","budget","originalSeed","originalOwner","actualNativeStockRecharge"]{assert_eq!(rows[0][k],rows[1][k]);}
  cases.push(json!({"case":name,"stock":rows[0],"observed":rows[1]}));
 }
 fs::write(env::var("R184_RESULT").unwrap(),serde_json::to_vec(&json!({"trueStockNativeGuardOnly":true,"noBehaviorChange":true,
  "windowTicks":WINDOW,"cases":cases})).unwrap()).unwrap();
}
#[test]
#[ignore]
fn r184_wood_stock_native_field(){
 use Species::*;
 let label=env::var("R184_CASE").unwrap();let arm=env::var("R184_ARM").unwrap();
 assert!(matches!(arm.as_str(),"off"|"on"));
 let p=PathBuf::from(env::var("R184_OPEN").unwrap());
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
 let u=&s.u;let t=u.life_trial.as_ref().unwrap();let p=report(end(),t,u.simulation_ticks);
 let endpoint=|id:usize|{
   let z=&t.records[id];
   json!([id,z.birth,z.finish.map(|(a,b)|(a,format!("{b:?}")))])
 };
 let init=seeds.iter().map(|&id|endpoint(id)).collect::<Vec<_>>();
 let trees=t.records.iter().enumerate().filter(|(_,z)|z.species==TreeStem&&!z.arrival&&z.parent.is_some_and(|i|seeds.contains(&i)))
  .map(|(id,z)|json!([endpoint(id),z.parent.unwrap(),sampled.get(&id),physically_rooted_leaf(&s,id)])).collect::<Vec<_>>();
 fs::write(env::var("R184_RESULT").unwrap(),serde_json::to_vec(&json!({"case":label,"arm":arm,"opening":m,"days":days,
    "budget":budget,"initialTreeSeeds":init,"realOriginalPlantedDescendants":trees,"wholeOwnerReach":p,"windowTicks":WINDOW})).unwrap()).unwrap();
}
