// R227: mature heads with a nonvegetative cap and genuinely empty side air.
thread_local! {
 static R227_ON:RefCell<Option<bool>>=const{RefCell::new(None)};
 static R227_EVENTS:RefCell<Vec<Value>>=const{RefCell::new(Vec::new())};
 static R227_PENDING:RefCell<Option<(usize,u32)>>=const{RefCell::new(None)};
}
fn r227_mode(on:bool){R227_ON.with(|v|*v.borrow_mut()=Some(on));R227_EVENTS.with(|v|v.borrow_mut().clear());R227_PENDING.with(|v|*v.borrow_mut()=None);}
fn r227_enabled()->bool{R227_ON.with(|v|v.borrow().unwrap_or(false))}
fn r227_take()->Vec<Value>{assert!(R227_PENDING.with(|v|v.borrow().is_none()));R227_EVENTS.with(|v|std::mem::take(&mut *v.borrow_mut()))}
pub(crate) fn r227_open(u:&Universe,i:usize,x:usize,e:u8,a:u8,n:u8)->bool{
 use Species::*;
 let cap=u.cells[i-1];
 if matches!(cap.species,Empty|Steam|Cloud|Gas){return true;}
 if R227_ON.with(|v|v.borrow().is_none())||cap.species==Plant||crate::lifecycle::age(u.simulation_ticks,u.birth[i])<57{return false;}
 let h=u.height as usize;
 let side=[x.checked_sub(1).map(|_|i-h),if x+1<u.width as usize{Some(i+h)}else{None} ].iter().flatten().copied().find(|&j|u.cells[j].species==Empty);
 let Some(gap)=side else{return false};
 let tr=u.life_trial.as_ref().unwrap();let owner=tr.positions[i].unwrap();let p=&tr.records[owner];
 assert_eq!(p.species,Plant);assert!(p.finish.is_none());let on=r227_enabled();
 assert!(u.simulation_ticks>=p.birth+7*DAY);
 R227_EVENTS.with(|v|v.borrow_mut().push(json!({"tick":u.simulation_ticks,"owner":owner,"parentBirth":p.birth,"source":i,"upper":cap,"lower":u.cells[i+1],"gap":gap,"gapCell":u.cells[gap],"seedW":a,"seedN":n,"seedE":e.min(30),"seedId":null})));
 if on {R227_PENDING.with(|v|{assert!(v.borrow().is_none());*v.borrow_mut()=Some((i,u.simulation_ticks));});}
 on
}
pub(crate) fn r227_seed(u:&Universe,i:usize){
 let pending=R227_PENDING.with(|v|v.borrow_mut().take());
 let Some((pos,tick))=pending else{return};
 assert_eq!((pos,tick),(i,u.simulation_ticks));
 let tr=u.life_trial.as_ref().unwrap();let seed=tr.positions[i].unwrap();let r=&tr.records[seed];
 assert_eq!(r.species,Species::Seed);assert!(!r.arrival);assert_eq!(r.birth,tick);
 R227_EVENTS.with(|v|{let mut v=v.borrow_mut();let e=v.last_mut().unwrap();
  assert_eq!(r.parent,Some(e["owner"].as_u64().unwrap() as usize));assert!(e["seedId"].is_null());
  assert_eq!(u.cells[i].species,Species::Seed);
  assert_eq!((u.cells[i].ra,u.cells[i].rb),(e["seedE"].as_u64().unwrap() as u8,botany::pack(e["seedW"].as_u64().unwrap() as u8,e["seedN"].as_u64().unwrap() as u8)));
  let gap=e["gap"].as_u64().unwrap() as usize;
  assert_eq!(e["gapCell"],json!(u.cells[gap]));assert_eq!(e["upper"],json!(u.cells[i-1]));assert_eq!(e["lower"],json!(u.cells[i+1]));
  e["seedId"]=json!(seed);
 });
}
fn r227_fixture(mode:u8,on:bool)->(String,bool,Vec<Value>){
 use Species::*;
 let (x,y)=(4usize,2usize);let mut q=Scenario::new(9,6);
 let i=q.idx(x,y);let low=i+1;
 q.u.seed_initial_simulation(103);q.set_with(x,y+1,Plant,50,0);q.set_with(x,y+2,Soil,4,2);
 q.u.temperatures.fill(18);
 q.set(x,y-1,match mode {1=>Water,2=>Empty,3=>Plant,_=>Stone});
 q.set(x-1,y,Wall);if mode==4 {q.set(x+1,y,Wall);}
 Trial::start(&mut q.u,false);lifecycle::born(&mut q.u,low);
 if mode==3 {lifecycle::born(&mut q.u,i-1);}
 crate::lifetime::grow(&mut q.u,low,i,Plant,false);
 q.set_with(x,y,Plant,95,botany::pack(2,0));q.u.birth[i]=q.u.birth[low];
 q.u.temperatures.fill(18);
 let id=q.u.life_trial.as_ref().unwrap().positions[i].unwrap();assert_eq!(q.u.life_trial.as_ref().unwrap().positions[low],Some(id));
 let d=if mode==5{4}else{8};let tick=(d*DAY..(d+1)*DAY).find(|t|*t%8==0&&((*t/8)as usize+x*13)%192==0).unwrap();
 q.u.restore_simulation_ticks(tick);q.u.marks.clear();q.u.generation=q.u.generation.wrapping_add(2);
 assert!(matches!(lifecycle::stage_at(&q.u,i),lifecycle::Stage::Mature));
 let budgets=q.u.ecology_stats()[25..=26].to_vec();r227_mode(on);
 let cap=q.u.cells[i-1];let lower=q.u.cells[low];
 botany::step_cell(&mut q.u,x,y,100);let ev=r227_take();let born=q.u.cells[i].species==Seed;
 assert_eq!(born,mode==2||(on&&matches!(mode,0|1)));
 assert_eq!((cap,lower),(q.u.cells[i-1],q.u.cells[low]));
 assert_eq!(&q.u.ecology_stats()[25..=26],budgets.as_slice());
 let t=q.u.life_trial.as_ref().unwrap();t.audit(&q.u);assert_eq!(t.positions[low],Some(id));assert!(t.records[id].finish.is_none());
 if born {let k=t.positions[i].unwrap();assert_eq!(t.records[k].parent,Some(id));assert_eq!(t.records[k].birth,tick);}
 assert_eq!(ev.len(),usize::from(mode<=1));
 (full_field_state(&q.u),born,ev)
}
#[test]
#[ignore]
fn r227_real_side_aperture(){
 let mut out=Vec::new();
 for m in 0..6 {
  let(a,old,shadow)=r227_fixture(m,false);let(b,new,actual)=r227_fixture(m,true);
  if m>=2 {assert_eq!((a.as_str(),old,&shadow),(b.as_str(),new,&actual));}
  else {assert_ne!(a,b);let mut v=actual[0].clone();assert!(!v["seedId"].is_null());v["seedId"]=Value::Null;assert_eq!(v,shadow[0]);}
  out.push(json!({"mode":m,"before":old,"after":new,"stock":shadow,"candidate":actual,"exact":a==b}));
 }
 fs::write(env::var("R227_GUARD").unwrap(),serde_json::to_vec(&out).unwrap()).unwrap();
}
