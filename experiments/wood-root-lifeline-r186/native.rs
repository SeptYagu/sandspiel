use super::*;
use serde_json::{Value,json};
use sha2::{Digest,Sha256};
use std::{cell::RefCell,collections::{BTreeMap,BTreeSet,VecDeque},env,fs,path::PathBuf};
const DAYS:u32=42;
#[derive(Default)]
struct Paid{n:u32,first:Option<Value>,at:u32,later_real_photo:Option<Value>}
#[derive(Default)]
struct Tape{on:bool,base:u32,first_opportunity:Option<Value>,by_owner:BTreeMap<usize,Paid>,
 cross_family:u32,already_ended:u32,real_meals:BTreeMap<u32,[u32;6]>,real_meal_energy:BTreeMap<u32,[u32;6]>}
thread_local!{static LAB:RefCell<Option<Tape>>=const{RefCell::new(None)};}
pub(crate) fn tracking()->bool{LAB.with(|p|p.borrow().is_some())}
fn begin(on:bool,base:u32){LAB.with(|p|{let mut p=p.borrow_mut();assert!(p.is_none());*p=Some(Tape{on,base,..Tape::default()});});}
fn stop_extra(){LAB.with(|p|p.borrow_mut().as_mut().unwrap().on=false);}
fn end()->Tape{LAB.with(|p|p.borrow_mut().take().unwrap())}
pub(crate) fn admit(u:&Universe,i:usize,j:usize,cost:u8)->bool{
 let t=u.life_trial.as_ref().unwrap();let id=t.positions[i].unwrap();let recipient=u.cells[i];let donor=u.cells[j];
 assert_eq!((recipient.species,donor.species),(Species::TreeRoot,Species::TreeStem));
 assert_eq!((recipient.ra,cost,u.birth[i]),(1,1,u.birth[j]));
 assert!((4..=5).contains(&donor.ra));
 assert_eq!(j+1,i);
 LAB.with(|p|{let mut p=p.borrow_mut();let p=p.as_mut().unwrap();
  if p.first_opportunity.is_none() {
   p.first_opportunity=Some(json!({"tick":u.simulation_ticks,"stateBefore":digest(u),"root":i,"stem":j,
       "rootE":recipient.ra,"stemE":donor.ra,"rootOwner":id,"donorOwner":t.positions[j],"beforeCost":cost}));
  }
  p.on
 })
}
pub(crate) fn paid(u:&Universe,i:usize,j:usize,root:Cell,stem:Cell,after:u8,cost:u8){
 let t=u.life_trial.as_ref().unwrap();let id=t.positions[i].unwrap();
 assert_eq!((u.cells[i].species,u.cells[j].species),(Species::TreeRoot,Species::TreeStem));
 assert_eq!((root.ra,stem.ra-1,after,cost),(1,u.cells[j].ra,1,1));
 assert_eq!(root.rb,u.cells[i].rb);assert_eq!(stem.rb,u.cells[j].rb);
 assert_eq!((j+1,u.birth[i]),(i,u.birth[j]));
 assert!((2..=44).contains(&u.temperatures[i]));
 assert!(matches!(lifecycle::stage_at(u,i),lifecycle::Stage::Young));
 assert_eq!(u.cells[i].ra,after);
 let v=&t.records[id];
 LAB.with(|p|{let mut p=p.borrow_mut();let p=p.as_mut().unwrap();
  if t.positions[j]!=Some(id){p.cross_family+=1;}
  if v.finish.is_some(){p.already_ended+=1;}
  let a=p.by_owner.entry(id).or_default();
  if a.first.is_none(){
   a.at=u.simulation_ticks;
   a.first=Some(json!({"tick":a.at,"owner":id,"donorOwner":t.positions[j],"root":i,"donor":j,
       "realRoot":root,"realStemBefore":stem,"realStemAfter":u.cells[j],"paidMaintenance":cost,
       "realRootEnergyAfter":after,"ownerBirthTick":v.birth,"rootDegrees":u.temperatures[i],
       "originalRootCount":v.parts[1],"originalStemCount":v.parts[2]}));
  }
  a.n+=1;
 });
}
pub(crate) fn photo(u:&Universe,i:usize,j:usize,held:u8){
 let t=u.life_trial.as_ref().unwrap();let tick=u.simulation_ticks;
 let id=t.positions[i].unwrap();if t.records[id].finish.is_some(){return;}
 assert_eq!((u.cells[i].species,u.cells[j].species),(Species::TreeLeaf,Species::Steam));
 assert_eq!(botany::water(u.cells[i].rb),held+1);
 LAB.with(|p|{let mut p=p.borrow_mut();let p=p.as_mut().unwrap();
  if let Some(a)=p.by_owner.get_mut(&id){
   if tick>=a.at+1200&&a.later_real_photo.is_none(){
     a.later_real_photo=Some(json!({"owner":id,"tick":tick,"leaf":i,"actualSteam":j,"leafWaterAfter":held}));
   }
  }
 });
}
pub(crate) fn meal(u:&Universe,i:usize,j:usize,a:Cell,b:Cell,partial:bool){
 use Species::*;
 let k=match (a.species,b.species){(Mite,Plant)=>0,(Mite,Seed)=>1,(Mite,Fungus)=>2,(Mite,TreeLeaf)=>3,
     (Mite,TreeSeed)=>4,(Predator,Mite)=>5,_=>panic!("unexpected real meal type")};
 let after=u.cells[i];assert_eq!(a.species,after.species);assert!(after.ra>=a.ra);
 if partial{assert_eq!((u.cells[j].species,u.cells[j].ra),(b.species,b.ra-24));}
 else{assert!(matches!(u.cells[j].species,Empty|Organic));}
 LAB.with(|p|{let mut p=p.borrow_mut();let p=p.as_mut().unwrap();
  let d=u.simulation_ticks.saturating_sub(p.base).saturating_sub(1)/DAY_TICKS;
  p.real_meals.entry(d).or_default()[k]+=1;
  p.real_meal_energy.entry(d).or_default()[k]+=u32::from(after.ra-a.ra);
 });
}
fn report(p:Tape)->Value{
 let a=p.by_owner.into_iter().map(|(id,x)|(id,json!({"actualPaidCount":x.n,"firstPayment":x.first,
  "actualSameTreeLaterPhoto":x.later_real_photo}))).collect::<BTreeMap<_,_>>();
 json!({"firstOpportunity":p.first_opportunity,"paidByActualOwner":a,"crossFamilyPayments":p.cross_family,
   "alreadyEndedPayments":p.already_ended,"actualTypedMeals":p.real_meals,"actualTypedEnergyGains":p.real_meal_energy})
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
fn initial(mirror:bool)->(Scenario,usize,usize,usize,usize,usize,Vec<u32>){
 use Species::*;
 let mut s=Scenario::new(11,13);let x=5;let y=5;let seed_at=s.idx(x,y);let root=s.idx(x,y+1);
 s.u.temperatures.fill(17);s.set_with(x,y,TreeSeed,25,0);
 if mirror{s.set_with(x-1,y,Wall,0,0);}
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
fn true_rooted_and_edible(s:&Scenario,id:usize)->[usize;3]{
 use Species::*;
 let u=&s.u;let t=u.life_trial.as_ref().unwrap();let mut seen=BTreeSet::new();let mut q=VecDeque::new();
 for (i,&p) in t.positions.iter().enumerate() {
  if p==Some(id)&&u.cells[i].species==TreeRoot&&edges(i,s.h,u.cells.len()).iter().flatten()
     .any(|&k|matches!(u.cells[k].species,Soil|Organic)){seen.insert(i);q.push_back(i);}
 }
 let roots=seen.len();let mut leaf=0;let mut renewable=0;
 while let Some(i)=q.pop_front(){
  let g=edges(i,s.h,u.cells.len());
  if u.cells[i].species==TreeLeaf{
   leaf+=1;
   renewable+=usize::from(u.cells[i].ra>=46&&(4..=44).contains(&u.temperatures[i])&&g.iter().flatten().any(|&a|u.cells[a].species==Empty));
  }
  for j in g.iter().flatten().copied(){
   if woodland::tissue(u.cells[j].species)&&t.positions[j]==Some(id)&&seen.insert(j){q.push_back(j);}
  }
 }
 [roots,leaf,renewable]
}
#[test]
#[ignore]
fn r186_real_paid_root_recovery_guard(){
 use Species::*;
 let mut out=vec![];
 for name in ["warm-west-crown","warm-east-crown","root-not-fatal","too-low-donor","cold-root",
              "off-maintenance","mature-root","missing-live-collar"]{
  let positive=matches!(name,"warm-west-crown"|"warm-east-crown");
  let mut rows=vec![];
  for on in [false,true]{
   let mirror=name=="warm-east-crown";
   let (mut s,seed,owner,stem,root,leaf,budget)=initial(mirror);
   let h=s.h;
   assert_eq!(leaf,if mirror{stem+h}else{stem-h});
   let born=s.u.life_trial.as_ref().unwrap().records[owner].birth;
   let mut when=(s.u.simulation_ticks/384+1)*384;
   if name=="off-maintenance"{when+=8;}
   if name=="mature-root"{when=((born+6*DAY_TICKS)/384+1)*384;}
   if name=="cold-root"{s.u.temperatures[root]=1;}
   if name=="missing-live-collar"{
    s.u.temperatures[stem]=59;s.u.simulation_ticks+=8;s.u.marks.clear();
    woodland::step(&mut s.u,stem/h,stem%h,90);
    assert_eq!(s.u.cells[stem].species,Organic);
    assert!(s.u.life_trial.as_ref().unwrap().records[owner].finish.is_some());
   }else{s.u.cells[stem].ra=if name=="too-low-donor"{4}else{5};}
   s.u.cells[root].ra=if name=="root-not-fatal"{2}else{1};s.u.cells[leaf].ra=5;
   s.u.simulation_ticks=when;s.u.marks.clear();
   assert_ledger(&s.u,&budget);let pre=digest(&s.u);
   begin(on,when);
   woodland::transport(&mut s.u);
   if name!="missing-live-collar"{
    woodland::step(&mut s.u,stem/h,stem%h,90);
    if positive{assert_eq!((s.u.cells[stem].ra,s.u.cells[root].ra),(4,1));}
   }
   woodland::step(&mut s.u,root/h,root%h,90);
   assert_ledger(&s.u,&budget);
   let mut follow=Value::Null;
   if positive{
    let t=s.u.life_trial.as_ref().unwrap();
    assert_eq!(t.records[owner].finish,if on{None}else{Some((when,Outcome::Exhausted))});
    assert_eq!(s.u.cells[root].species,if on{TreeRoot}else{Organic});
    assert_eq!(s.u.cells[stem].ra,if on{3}else{4});
    stop_extra();let mut real_steam=0;let mut root_max=0;
    for _ in 0..8 {
     s.u.simulation_ticks+=8;s.u.marks.clear();woodland::transport(&mut s.u);
     if s.u.cells[leaf].species==TreeLeaf{
      let e=s.u.cells.iter().filter(|c|c.species==Steam).count();
      woodland::step(&mut s.u,leaf/h,leaf%h,90);
      real_steam+=s.u.cells.iter().filter(|c|c.species==Steam).count()-e;
      assert_eq!(s.u.life_trial.as_ref().unwrap().positions[leaf],Some(owner));
     }
     if s.u.cells[root].species==TreeRoot{root_max=root_max.max(s.u.cells[root].ra);}
     assert_ledger(&s.u,&budget);
    }
    let geom=true_rooted_and_edible(&s,owner);
    assert!(if on{geom[0]>0&&geom[1]>0&&real_steam>0&&root_max>1}else{geom==[0,0,0]&&real_steam==0&&root_max==0});
    follow=json!({"originalOwner":owner,"rootedLeafGeometry":geom,"actualStockSteam":real_steam,"actualRootEnergyMax":root_max});
   }
   let v=report(end());
   assert_eq!(v["paidByActualOwner"].as_object().unwrap().len(),usize::from(on&&positive));
   assert_eq!(v["crossFamilyPayments"],json!(0));assert_eq!(v["alreadyEndedPayments"],json!(0));
   if positive{assert_eq!(v["firstOpportunity"]["rootOwner"],json!(owner));}
   if positive&&on{assert_eq!(v["paidByActualOwner"].get(owner.to_string().as_str()).unwrap()["actualPaidCount"],json!(1));}
   rows.push(json!({"before":pre,"after":digest(&s.u),"budget":budget,"seed":seed,"owner":owner,"armNotes":v,"followStockOnly":follow}));
  }
  for k in ["before","budget","seed","owner"]{assert_eq!(rows[0][k],rows[1][k]);}
  assert_eq!(rows[0]["armNotes"]["firstOpportunity"],rows[1]["armNotes"]["firstOpportunity"]);
  if !positive{assert_eq!(rows[0],rows[1]);}
  out.push(json!({"case":name,"positive":positive,"baseline":rows[0],"lifeline":rows[1]}));
 }
 fs::write(env::var("R186_RESULT").unwrap(),serde_json::to_vec(&json!({"nativeCausalGuardOnly":true,"ageAndWaterMineralsUntouched":true,
 "proofRequiresLaterStockPhotoAndEnergyRecovery":true,"changesAreNeverCompiledInProduct":true,"cases":out})).unwrap()).unwrap();
}
#[test]
#[ignore]
fn r186_paid_root_ordinary_normal_age_field(){
 use Species::*;
 let label=env::var("R186_CASE").unwrap();let arm=env::var("R186_ARM").unwrap();
 assert!(matches!(arm.as_str(),"off"|"on"));
 let p=PathBuf::from(env::var("R186_OPEN").unwrap());
 let opening:Value=serde_json::from_slice(&fs::read(p.join("open.json")).unwrap()).unwrap();
 assert_eq!(opening["label"],json!(&label));
 let (b,h)=(fs::read(p.join("cells.bin")).unwrap(),fs::read(p.join("heat.bin")).unwrap());
 let dim=opening["n"].as_u64().unwrap() as usize;
 assert_eq!((b.len(),h.len()),(dim*dim*4,dim*dim*2));
 for (q,k) in [(&b,"openCellsSha"),(&h,"heatSha")]{assert_eq!(opening[k],json!(format!("{:x}",Sha256::digest(q))));}
 let mut s=Scenario::new(dim,dim);
 for (i,c) in b.chunks_exact(4).enumerate(){
    let sp=match c[0]{0=>Empty,1=>Wall,2=>Sand,3=>Water,13=>Stone,19=>Seed,22=>Soil,25=>TreeSeed,_=>panic!("unexpected open material")};
    assert_eq!(c[3],0);
    s.u.cells[i]=crate::Cell{species:sp,ra:c[1],rb:c[2],clock:c[3]};
    s.u.temperatures[i]=i16::from_le_bytes([h[i*2],h[i*2+1]]);
 }
 s.u.test_shared_bed=true;s.u.seed_initial_simulation(opening["evolution"].as_u64().unwrap() as u32);
 s.u.restore_simulation_ticks(opening["openingTick"].as_u64().unwrap() as u32);
 Trial::start(&mut s.u,false);
 let t=s.u.life_trial.as_ref().unwrap();let start=s.u.simulation_ticks;
 let marks=opening["authoredTreeSeeds"].as_array().unwrap();
 let seeds=marks.iter().map(|z|{
   let j=z["at"].as_u64().unwrap() as usize;
   let k=z["mineralsDebitAt"].as_u64().unwrap() as usize;
   assert_eq!((s.u.cells[j].species,s.u.cells[j].ra,s.u.cells[j].rb),(TreeSeed,25,0));
   assert_eq!(s.u.cells[k].species,Soil);
   assert_eq!(u64::from(s.u.cells[k].ra)+1,z["beforeMineral"].as_u64().unwrap());
   let id=t.positions[j].unwrap();let v=&t.records[id];
   assert!(v.species==TreeSeed&&!v.arrival&&v.birth==start&&v.parent.is_none());id
 }).collect::<BTreeSet<_>>();
 assert_eq!(seeds.len(),marks.len());
 assert_eq!(seeds.is_empty(),opening["uncultivatedStock"].as_bool().unwrap());
 let budget=budget(&s.u);
 assert_eq!(budget,[opening["W"].as_u64().unwrap() as u32,opening["N"].as_u64().unwrap() as u32]);
 begin(arm=="on",start);
 let mut days=vec![];let mut sampled=BTreeMap::new();
 for d in 0..=DAYS{
  if d>0{s.run(DAY_TICKS);}
  let u=&s.u;let t=u.life_trial.as_ref().unwrap();assert!(!t.no_expiry);
  assert_eq!(u.simulation_ticks,start+d*DAY_TICKS);assert_ledger(u,&budget);
  let water=u.ecology_water_ledger();let mineral=u.ecology_mineral_ledger();
  for (id,v) in t.records.iter().enumerate(){
   if v.species==TreeStem&&!v.arrival&&v.parent.is_some_and(|p|seeds.contains(&p))&&
      (7*DAY_TICKS..8*DAY_TICKS).contains(&(u.simulation_ticks-v.birth)){
    let viable=if v.finish.is_some(){[0,0,0]}else{true_rooted_and_edible(&s,id)};
    assert!(sampled.insert(id,json!({"nativeTick":u.simulation_ticks,"sameTreeAlive":v.finish.is_none(),"organs":viable})).is_none());
   }
  }
  let actual_cells=[TreeSeed,TreeRoot,TreeStem,TreeLeaf,Seed,Plant,Fungus,Mite,Predator].map(|sp|u.cells.iter().filter(|z|z.species==sp).count());
  days.push(json!({"day":d,"tick":u.simulation_ticks,"digest":digest(u),"water":water,"mineral":mineral,"actualCells":actual_cells}));
 }
 let u=&s.u;let t=u.life_trial.as_ref().unwrap();let tape=report(end());
 let endpoint=|id:usize|{
   let z=&t.records[id];json!([id,z.birth,z.finish.map(|(a,b)|(a,format!("{b:?}")))])
 };
 let tree_seed_roster=seeds.iter().map(|&id|endpoint(id)).collect::<Vec<_>>();
 let original_trees=t.records.iter().enumerate().filter(|(_,z)|z.species==TreeStem&&!z.arrival&&z.parent.is_some_and(|i|seeds.contains(&i)))
  .map(|(id,z)|json!({"endpoints":endpoint(id),"originalFundedSeed":z.parent.unwrap(),"ownAge7":sampled.get(&id),
    "lastRealPhysicallyRootedOrgans":if z.finish.is_none(){true_rooted_and_edible(&s,id)}else{[0,0,0]}})).collect::<Vec<_>>();
 let original_ids=t.records.iter().enumerate().filter(|(_,z)|z.species==TreeStem&&!z.arrival&&z.parent.is_some_and(|i|seeds.contains(&i)))
  .map(|(id,_)|id).collect::<BTreeSet<_>>();
 let true_outcomes=[
  t.records.iter().filter(|z|z.species==Seed&&!z.arrival&&z.parent.is_some_and(|p|t.records[p].species==Plant)).count(),
  t.records.iter().filter(|z|z.species==Mite&&!z.arrival&&z.parent.is_some_and(|p|t.records[p].species==Mite)).count(),
  t.records.iter().filter(|z|z.species==Predator&&!z.arrival&&z.parent.is_some_and(|p|t.records[p].species==Predator)).count(),
  t.records.iter().filter(|z|z.species==TreeSeed&&!z.arrival&&z.parent.is_some_and(|p|original_ids.contains(&p))).count(),
 ];
 fs::write(env::var("R186_RESULT").unwrap(),serde_json::to_vec(&json!({"case":label,"arm":arm,"opening":opening,"days":days,
    "budget":budget,"normalAge":!t.no_expiry,"initialTreeSeeds":tree_seed_roster,"originalTrees":original_trees,
    "realGrassSeedsMiteBirthsPredatorBirthsOriginalTreeSeeds":true_outcomes,"nativeTreatmentAndMeals":tape})).unwrap()).unwrap();
}
