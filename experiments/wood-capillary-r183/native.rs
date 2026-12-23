use super::*;
use serde_json::{json,Value};
use sha2::{Digest,Sha256};
use std::{cell::RefCell,env,fs};

thread_local!{static PAID:RefCell<Option<Vec<Value>>>=const{RefCell::new(None)};}
pub(crate) fn enabled()->bool{PAID.with(|p|p.borrow().is_some())}
fn begin(on:bool){PAID.with(|p|{let mut q=p.borrow_mut();assert!(q.is_none());*q=on.then(Vec::new);});}
fn end()->Vec<Value>{PAID.with(|p|p.borrow_mut().take().unwrap_or_default())}
fn water(c:Cell)->u8{botany::water(c.rb)}
fn n(c:Cell)->u8{botany::nutrient(c.rb)}
pub(crate) fn actual(u:&Universe,i:usize,j:usize,k:usize,source:Cell,own:Cell){
 use Species::*;
 let t=u.life_trial.as_ref().unwrap();let h=u.height as usize;
 let id=t.positions[i].unwrap();
 assert!(i%h>0 && k==j+1 && j/h==k/h && k!=i);
 assert_eq!(t.positions[i-1],Some(id));
 assert!(t.records[id].finish.is_none() && !t.records[id].arrival);
 assert_eq!((own.species,u.cells[i].species,u.cells[i-1].species),(TreeRoot,TreeRoot,TreeStem));
 assert_eq!(u.birth[i],u.birth[i-1]);assert!(matches!(lifecycle::stage_at(u,i),lifecycle::Stage::Young));
 assert_eq!((u.cells[j].species,source.species,u.cells[k].species),(Soil,Soil,Soil));
 assert!(u.temperatures[j]>0&&u.temperatures[k]>0&&u.cells[j].rb==0&&source.rb>=2);
 assert_eq!((source.ra,u.cells[k].rb),(u.cells[k].ra,source.rb-1));
 assert!(water(own)<=1);assert_eq!(water(u.cells[i]),water(own)+1);
 assert_eq!(t.positions[j],None);assert_eq!(t.positions[k],None);
 PAID.with(|p|p.borrow_mut().as_mut().unwrap().push(json!({"tick":u.simulation_ticks,"owner":id,
  "root":i,"face":j,"paidDonor":k,"donorBefore":source,"donorAfter":u.cells[k],"rootBefore":own,
  "rootAfter":u.cells[i],"sameNativeBirthStamp":u.birth[i],"faceTemperature":u.temperatures[j],
  "donorTemperature":u.temperatures[k]})));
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
#[test]
#[ignore]
fn r183_paid_young_wood_capillary_guard(){
 use Species::*;
 let mut cases=vec![];
 for name in ["fell-through-bottom","lateral-face-and-two-donors","retains-last-water","cool-donor",
    "cool-gap","open-not-a-soil-bridge","old-direct-priority","root-already-wet","no-living-collar","not-young"]{
  let positive=matches!(name,"fell-through-bottom"|"lateral-face-and-two-donors");
  let mut rows=vec![];
  for on in [false,true]{
   let (mut s,seed,owner,stem,root,leaf,budget)=initial();
   let h=s.h;
   let (bottom,left,right)=(root+1,root-h,root+h);
   let donor=if name=="lateral-face-and-two-donors"{left+1}else{bottom+1};
   // This is an explicit synthetic drought input, equal in both arms: move actual
   // water out of the intact root/stem/leaf and the seven ordinary nearby soils.
   // Use only existing real Soil for the reserve, including both fixed donor sites.
   let nearby=[bottom,left,right,bottom+1,left+1,right+1];
   let mut account=0;
   for i in nearby{assert_eq!(s.u.cells[i].species,Soil);account+=u32::from(s.u.cells[i].rb);s.u.cells[i].rb=0;}
   for i in [root,stem,leaf]{
    let c=s.u.cells[i];account+=u32::from(water(c));s.u.cells[i].rb=botany::pack(0,n(c));
   }
   let v=if name=="retains-last-water"{1}else{2};s.u.cells[donor].rb=v;account-=u32::from(v);
   if name=="lateral-face-and-two-donors"{s.u.cells[right+1].rb=2;account-=2;}
   if name=="old-direct-priority"{s.u.cells[left].rb=1;account-=1;}
   if name=="root-already-wet"{let own_n=n(s.u.cells[root]);s.u.cells[root].rb=botany::pack(4,own_n);account-=4;}
   for y in 1..=8{let i=s.idx(0,y);let w=account.min(4);account-=w;assert_eq!((s.u.cells[i].species,s.u.cells[i].rb),(Soil,0));s.u.cells[i].rb=w as u8;}
   assert_eq!(account,0);
   if name=="cool-donor"{s.u.temperatures[donor]=0;}
   if name=="cool-gap"{s.u.temperatures[bottom]=0;}
   if name=="open-not-a-soil-bridge"{
    // Air gap contains no mineral; move its original finite fertility to
    // two already existing remote Soil cells before replacing the dry face.
    let remaining=s.u.cells[bottom].ra;
    let p=s.idx(0,7);let q=s.idx(0,8);
    s.u.cells[p].ra=remaining/2;s.u.cells[q].ra=remaining-remaining/2;
    s.u.cells[bottom]=Cell{species:Empty,ra:0,rb:0,clock:0};
   }
   if name=="no-living-collar"{
    s.u.temperatures[stem]=59;s.u.simulation_ticks+=8;s.u.marks.clear();
    woodland::step(&mut s.u,stem/h,stem%h,90);
    let t=s.u.life_trial.as_ref().unwrap();
    assert_eq!((s.u.cells[stem].species,t.records[owner].finish),(Organic,Some((s.u.simulation_ticks,Outcome::Temperature))));
    assert_eq!(s.u.cells[root].species,TreeRoot);
   }
   if name=="not-young"{
    let born=s.u.life_trial.as_ref().unwrap().records[owner].birth;
    s.u.simulation_ticks=born+8*DAY_TICKS;
    assert!(!matches!(lifecycle::stage_at(&s.u,root),lifecycle::Stage::Young));
   }
   s.u.simulation_ticks+=8;s.u.marks.clear();
   assert_ledger(&s.u,&budget);let before=digest(&s.u);
   let before_source=s.u.cells[donor].rb;
   begin(on);woodland::transport(&mut s.u);let paid=end();
   assert_ledger(&s.u,&budget);let pulse=digest(&s.u);
   let after_source=s.u.cells[donor].rb;
   let treatment=positive&&on;
   assert_eq!(paid.len(),usize::from(treatment));assert_eq!(after_source,before_source-u8::from(treatment));
   if name=="lateral-face-and-two-donors"{assert_eq!(s.u.cells[right+1].rb,2);}
   if treatment {
    assert_eq!(paid[0]["owner"],json!(owner));assert_eq!(paid[0]["paidDonor"],json!(donor));
    assert_eq!(paid[0]["face"],json!(donor-1));assert_eq!(water(s.u.cells[root]),1);
   }
   let mut physical=Value::Null;
   if positive{
    // Turn the candidate completely OFF after one intake. Only the native
    // xylem can deliver the paid water from the still-rooted original Root.
    let mut native_leaf_water=[0u8;8];
    for w in &mut native_leaf_water{
     s.u.simulation_ticks+=8;s.u.marks.clear();woodland::transport(&mut s.u);
     *w=water(s.u.cells[leaf]);assert_ledger(&s.u,&budget);
    }
    assert_eq!(native_leaf_water.iter().copied().max(),Some(u8::from(treatment)));
    let paid_leaf=water(s.u.cells[leaf]);assert_eq!(paid_leaf,u8::from(treatment));
    let e=s.u.cells[leaf].ra;assert!((2..=80).contains(&e));assert!((4..=44).contains(&s.u.temperatures[leaf]));
    let t=s.u.life_trial.as_ref().unwrap();
    for i in [root,stem,leaf]{assert_eq!(t.positions[i],Some(owner));}
    assert_eq!(t.records[owner].finish,None);assert!(!t.no_expiry);
    let outlet=edges(leaf,h,s.u.cells.len()).iter().flatten().copied().find(|&i|s.u.cells[i].species==Empty).unwrap();
    assert_eq!(s.u.cells.iter().filter(|c|c.species==Steam).count(),0);
    s.u.simulation_ticks+=8;s.u.marks.clear();woodland::step(&mut s.u,leaf/h,leaf%h,90);
    assert_eq!(s.u.cells[outlet].species,if treatment{Steam}else{Empty});
    assert_eq!(s.u.cells.iter().filter(|c|c.species==Steam).count(),usize::from(treatment));
    assert_eq!(water(s.u.cells[leaf]),0);
    let after=s.u.cells[leaf].ra;
    if treatment{assert!(after>=e+15);}else{assert!(after<=e);}
    assert_ledger(&s.u,&budget);
    physical=json!({"sameOriginalSeed":seed,"sameTreeOwner":owner,"nativeRoot":root,"nativeStem":stem,
      "nativeLeaf":leaf,"nativeOutlet":outlet,"actualWaterEachOfEightStockSapPasses":native_leaf_water,"actualWaterAtLeafBeforePhoto":paid_leaf,"actualSteamAtOutlet":treatment,
      "energyBefore":e,"energyAfter":after,"end":digest(&s.u)});
   }
   assert_eq!(s.u.life_trial.as_ref().unwrap().records.len(),2);
   rows.push(json!({"opening":before,"oneTransport":pulse,"budget":budget,"stockWaterDonorBefore":before_source,
    "waterDonorAfter":after_source,"actualPaidTransfers":paid,"actualTransportToLeafStockSteam":physical,
    "originalSeed":seed,"originalTreeOwner":owner}));
  }
  for k in ["opening","budget","stockWaterDonorBefore","originalSeed","originalTreeOwner"]{assert_eq!(rows[0][k],rows[1][k]);}
  if !positive{assert_eq!(rows[0],rows[1]);}
  cases.push(json!({"case":name,"candidatePositive":positive,"stock":rows[0],"candidate":rows[1]}));
 }
 fs::write(env::var("R183_RESULT").unwrap(),serde_json::to_vec(&json!({"trueNativeGuardOnly":true,"verifiedNormalAge":true,
 "noNewTissuesOrSeedsDuringPayment":true,"donorAndLeafFullWaterNAccount":true,"cases":cases})).unwrap()).unwrap();
}
