// Test-only actual physical receipts for a source rule compiled independently of this observer.
thread_local!{
 static R293_ON:RefCell<Option<bool>>=const{RefCell::new(None)};
 static R293_EVENTS:RefCell<Vec<serde_json::Value>>=const{RefCell::new(Vec::new())};
 static R293_PENDING:RefCell<Option<(usize,u32)>>=const{RefCell::new(None)};
}
fn r293_mode(on:bool){R293_ON.with(|v|{assert!(v.borrow().is_none());*v.borrow_mut()=Some(on)});}
pub(crate) fn r293_active()->bool{R293_ON.with(|v|v.borrow().unwrap_or(true))}
pub(crate) fn r293_visit(u:&Universe,i:usize,gap:usize,bed:usize,e:u8,a:u8,n:u8,mineral:u8,side:Option<usize>){
 if R293_ON.with(|v|v.borrow().is_none()){return;}
 use Species::*;
 let src=i-1;let cap=u.cells[src];let tr=u.life_trial.as_ref().unwrap();let owner=tr.positions[i].unwrap();let old_id=tr.positions[src].unwrap();
 let p=&tr.records[owner];let old=&tr.records[old_id];assert!(old.finish.is_none()&&p.finish.is_none());assert_eq!((p.species,old.species),(Plant,Seed));
 let tick=u.simulation_ticks;let cap_age=lifecycle::age(tick,u.birth[src]);assert!(cap_age>0);let bed_cell=u.cells[bed];assert!(mineral>0);
 let expect=if bed_cell.species==Soil{bed_cell.ra}else{botany::nutrient(bed_cell.ra)};assert_eq!(mineral,expect);
 let h=u.height as usize;let land=bed-1;
 let side_rows:Vec<_>=[land.checked_sub(h),(land+h<u.cells.len()).then(||land+h)].iter().flatten().copied()
        .map(|j|(j,u.cells[j],u.temperatures[j])).collect();
 let expected_side=if mineral>=2 {None}else{side_rows.iter().find(|(_,c,t)|c.species==Soil&&c.ra>0&&*t>0).map(|(j,_,_)|*j)};
 assert_eq!(side,expected_side);
 let v=serde_json::json!({"tick":tick,"owner":owner,"parentBirth":p.birth,"source":i,"upper":cap,"lower":u.cells[i+1],"gap":gap,"gapCell":u.cells[gap],"bed":bed,"bedCell":bed_cell,"bedTemp":u.temperatures[bed],"landingTemp":u.temperatures[bed-1],"oldId":old_id,"oldParent":old.parent,"oldBirth":old.birth,"oldArrival":old.arrival,"oldHeat":u.temperatures[src],"oldStamp":u.birth[src],"seedW":a,"seedN":n,"seedE":e.min(30),"seedId":serde_json::Value::Null,"actualMineralAtFirstPhysicalBed":mineral,"landingSideRows":side_rows,"actualAdjacentMineralSource":side,"scopeMineralAllowed":mineral>=2||side.is_some(),"actualCapAgePhases":cap_age,"scopePersistentlyLodged":cap_age>=4,"actualCapWater":botany::water(cap.rb),"scopeHydrationAllowed":botany::water(cap.rb)<botany::MAX_WATER||cap_age>=4});
 R293_EVENTS.with(|q|q.borrow_mut().push(v));
}
pub(crate) fn r293_moved(u:&Universe,i:usize,gap:usize,bed:usize) {
 if R293_ON.with(|v|v.borrow().is_none()){return;}
 let src=i-1;let tr=u.life_trial.as_ref().unwrap();R293_EVENTS.with(|q|{let q=q.borrow();let v=q.last().unwrap();assert!(v["scopeMineralAllowed"].as_bool().unwrap()&&v["scopeHydrationAllowed"].as_bool().unwrap()&&r293_active());
  assert_eq!(v["source"].as_u64().unwrap(),i as u64);assert_eq!(v["gap"].as_u64().unwrap(),gap as u64);assert_eq!(v["bed"].as_u64().unwrap(),bed as u64);
  let old=v["oldId"].as_u64().unwrap()as usize;assert_eq!(tr.positions[gap],Some(old));assert_eq!(tr.positions[src],None);
  assert_eq!(u.cells[src].species,Species::Empty);assert_eq!((u.cells[gap].species,u.cells[gap].ra as u64,u.cells[gap].rb as u64),(Species::Seed,v["upper"]["ra"].as_u64().unwrap(),v["upper"]["rb"].as_u64().unwrap()));
  assert_eq!((u.temperatures[gap]as i64,u.birth[gap]as u64),(v["oldHeat"].as_i64().unwrap(),v["oldStamp"].as_u64().unwrap()));assert_eq!(serde_json::json!(u.cells[bed]),v["bedCell"]);assert_eq!(u.temperatures[bed]as i64,v["bedTemp"].as_i64().unwrap());
  for e in v["landingSideRows"].as_array().unwrap(){let j=e[0].as_u64().unwrap()as usize;assert_eq!(serde_json::json!(u.cells[j]),e[1]);assert_eq!(u.temperatures[j]as i64,e[2].as_i64().unwrap());}
 });R293_PENDING.with(|v|assert!(v.borrow_mut().replace((i,u.simulation_ticks)).is_none()));
}
pub(crate) fn r293_seed(u:&Universe,i:usize) {
 let Some((q,t))=R293_PENDING.with(|v|v.borrow_mut().take())else{return;};assert_eq!((q,t),(i,u.simulation_ticks));
 let tr=u.life_trial.as_ref().unwrap();let id=tr.positions[i].unwrap();let r=&tr.records[id];
 R293_EVENTS.with(|v|{let mut v=v.borrow_mut();let e=v.last_mut().unwrap();let owner=e["owner"].as_u64().unwrap()as usize;
  assert_ne!(id,e["oldId"].as_u64().unwrap()as usize);assert_eq!((r.species,r.parent,r.birth,r.arrival),(Species::Seed,Some(owner),t,false));assert!(e["seedId"].is_null());
  assert_eq!((u.cells[i].species,u.cells[i].ra,u.cells[i].rb),(Species::Seed,e["seedE"].as_u64().unwrap()as u8,botany::pack(e["seedW"].as_u64().unwrap()as u8,e["seedN"].as_u64().unwrap()as u8)));assert_eq!(serde_json::json!(u.cells[i+1]),e["lower"]);e["seedId"]=serde_json::json!(id);});
}
fn r293_finished(u:&Universe)->Vec<serde_json::Value>{
 assert!(R293_PENDING.with(|v|v.borrow().is_none()));let tr=u.life_trial.as_ref().unwrap();let mut events=R293_EVENTS.with(|v|std::mem::take(&mut*v.borrow_mut()));
 for v in &mut events{let old=&tr.records[v["oldId"].as_u64().unwrap()as usize];assert_eq!(old.species,Species::Seed);v["oldFinish"]=serde_json::json!(old.finish);if let Some(k)=v["seedId"].as_u64(){v["newFinish"]=serde_json::json!(tr.records[k as usize].finish);}}
 events
}
