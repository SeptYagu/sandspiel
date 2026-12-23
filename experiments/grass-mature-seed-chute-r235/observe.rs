// R235: one old intact seed moves one actual lateral cell at next paid seed set.
thread_local!{
 static R235_ON:RefCell<Option<bool>>=const{RefCell::new(None)};
 static R235_EVENTS:RefCell<Vec<Value>>=const{RefCell::new(Vec::new())};
 static R235_PENDING:RefCell<Option<(usize,u32)>>=const{RefCell::new(None)};
}
fn r235_mode(on:bool){R235_ON.with(|v|*v.borrow_mut()=Some(on));R235_EVENTS.with(|v|v.borrow_mut().clear());R235_PENDING.with(|v|*v.borrow_mut()=None);}
fn r235_enabled()->bool{R235_ON.with(|v|v.borrow().unwrap_or(false))}
fn r235_take()->Vec<Value>{assert!(R235_PENDING.with(|v|v.borrow().is_none()));R235_EVENTS.with(|v|std::mem::take(&mut*v.borrow_mut()))}
fn r235_finished(u:&Universe)->Vec<Value>{
 let tr=u.life_trial.as_ref().unwrap();let mut ev=r235_take();
 for v in &mut ev {let old=&tr.records[v["oldId"].as_u64().unwrap() as usize];assert_eq!(old.species,Species::Seed);
  v["oldFinish"]=json!(old.finish);if let Some(k)=v["seedId"].as_u64(){v["newFinish"]=json!(tr.records[k as usize].finish);}
 }ev
}
fn r235_lane(u:&Universe,src:usize,dx:i32)->Option<(usize,usize)>{
 use Species::*;let h=u.height as usize;let x=src/h;let sx=x.checked_add_signed(dx as isize)?;
 if sx>=u.width as usize{return None;}
 let j=sx*h+src%h;if u.cells[j].species!=Empty{return None;}
 let(mut k,limit)=(j,(sx+1)*h);
 while k<limit && u.cells[k].species==Empty{if u.shared_bed.r235_claimed(k){return None;}k+=1;}
 // Require at least one real downward air step before the first blocking cell.
 if k>=limit || k<j+2 || u.shared_bed.r235_claimed(k){return None;}
 let bed=u.cells[k];let wet=match bed.species{Soil=>bed.ra>0&&bed.rb>0,Organic=>botany::water(bed.ra)>0&&botany::nutrient(bed.ra)>0,_=>false};
 let warm=|t:i16|(botany::TEMP_MIN..=botany::TEMP_MAX).contains(&t);
 (wet&&warm(u.temperatures[k-1])&&warm(u.temperatures[k])).then_some((j,k))
}
pub(crate) fn r235_open(u:&mut Universe,i:usize,x:usize,e:u8,a:u8,n:u8)->bool{
 use Species::*;let src=i-1;let cap=u.cells[src];
 if matches!(cap.species,Empty|Steam|Cloud|Gas){return true;}
 if cap.species!=Seed || R235_ON.with(|v|v.borrow().is_none())||lifecycle::age(u.simulation_ticks,u.birth[src])==0||[i,src,i+1].iter().any(|&j|u.shared_bed.r235_claimed(j)){return false;}
 let sign=if (x+(u.simulation_ticks/8)as usize)%2==0{1}else{-1};
 let Some((dx,(gap,bed)))=[sign,-sign].iter().copied().find_map(|dx|r235_lane(u,src,dx).map(|g|(dx,g)))else{return false;};
 let tr=u.life_trial.as_ref().unwrap();let owner=tr.positions[i].unwrap();let old_id=tr.positions[src].unwrap();
 let p=&tr.records[owner];let old=&tr.records[old_id];assert!(old.finish.is_none()&&p.finish.is_none());
 assert_eq!((p.species,old.species),(Plant,Seed));let tick=u.simulation_ticks;
 let stamp=u.birth[src];let temp=u.temperatures[src];let bed_cell=u.cells[bed];let bed_temp=u.temperatures[bed];
 let mut v=json!({"tick":tick,"owner":owner,"parentBirth":p.birth,"source":i,"upper":cap,"lower":u.cells[i+1],"gap":gap,"gapCell":u.cells[gap],"bed":bed,"bedCell":bed_cell,"bedTemp":bed_temp,"landingTemp":u.temperatures[bed-1]});
 v["oldId"]=json!(old_id);v["oldParent"]=json!(old.parent);v["oldBirth"]=json!(old.birth);v["oldArrival"]=json!(old.arrival);v["oldHeat"]=json!(temp);v["oldStamp"]=json!(stamp);
 v["seedW"]=json!(a);v["seedN"]=json!(n);v["seedE"]=json!(e.min(30));v["seedId"]=Value::Null;
 R235_EVENTS.with(|z|z.borrow_mut().push(v));
 if !r235_enabled(){return false;}
 let y=(src%u.height as usize)as i32;crate::SandApi{x:x as i32,y,universe:u}.move_to(dx,0,cap,false);
 let tr=u.life_trial.as_ref().unwrap();assert_eq!(tr.positions[gap],Some(old_id));assert_eq!(tr.positions[src],None);
 assert_eq!(u.cells[src].species,Empty);assert_eq!((u.cells[gap].species,u.cells[gap].ra,u.cells[gap].rb),(Seed,cap.ra,cap.rb));
 assert_eq!((u.temperatures[gap],u.birth[gap]),(temp,stamp));assert_eq!((u.cells[bed],u.temperatures[bed]),(bed_cell,bed_temp));
 R235_PENDING.with(|v|assert!(v.borrow_mut().replace((i,tick)).is_none()));true
}
pub(crate) fn r235_seed(u:&Universe,i:usize){
 let Some((q,t))=R235_PENDING.with(|v|v.borrow_mut().take()) else{return;};assert_eq!((q,t),(i,u.simulation_ticks));
 let tr=u.life_trial.as_ref().unwrap();let id=tr.positions[i].unwrap();let r=&tr.records[id];
 R235_EVENTS.with(|v|{let mut v=v.borrow_mut();let e=v.last_mut().unwrap();let owner=e["owner"].as_u64().unwrap()as usize;
  assert_ne!(id,e["oldId"].as_u64().unwrap()as usize);assert_eq!((r.species,r.parent,r.birth,r.arrival),(Species::Seed,Some(owner),t,false));assert!(e["seedId"].is_null());
  assert_eq!((u.cells[i].species,u.cells[i].ra,u.cells[i].rb),(Species::Seed,e["seedE"].as_u64().unwrap()as u8,botany::pack(e["seedW"].as_u64().unwrap()as u8,e["seedN"].as_u64().unwrap()as u8)));
  assert_eq!(json!(u.cells[i+1]),e["lower"]);e["seedId"]=json!(id);});
}
fn r235_fixture(mode:u8,on:bool)->(String,bool,Vec<Value>){
 use Species::*;let(x,y)=(4usize,2usize);let mut q=Scenario::new(9,6);let i=q.idx(x,y);let low=i+1;let src=i-1;
 q.u.seed_initial_simulation(103);q.set_with(x,y+1,Plant,50,0);q.set_with(x,y+2,Soil,4,2);
 q.set(x-1,y-1,Wall);q.set_with(x+1,5,if mode==1{Organic}else{Soil},if mode==1{botany::pack(2,4)}else if mode==4{0}else{4},if mode==3{0}else{2});
 if mode==2{q.set(x+1,3,Wall);}if mode==7{q.set(x,y-1,Stone);}
 q.u.temperatures.fill(18);if mode==5{let p=q.idx(x+1,4);q.u.temperatures[p]=0;}
 Trial::start(&mut q.u,false);lifecycle::born(&mut q.u,low);
 crate::lifetime::grow(&mut q.u,low,i,Plant,false);q.set_with(x,y,Plant,95,botany::pack(2,0));q.u.birth[i]=q.u.birth[low];
 let id=q.u.life_trial.as_ref().unwrap().positions[low].unwrap();
 let tick=(8*DAY..9*DAY).find(|t|*t%8==0&&((*t/8)as usize+x*13)%192==0).unwrap();
 if mode==6{q.u.restore_simulation_ticks(tick);}
 if mode!=7&&mode!=8{crate::lifetime::grow(&mut q.u,i,src,Seed,true);q.set_with(x,y-1,Seed,26,botany::pack(2,1));lifecycle::born(&mut q.u,src);}
 q.u.temperatures.fill(18);if mode==5{let j=q.idx(x+1,4);q.u.temperatures[j]=0;}
 let old=q.u.life_trial.as_ref().unwrap().positions[src];
 q.u.restore_simulation_ticks(tick);q.u.marks.clear();q.u.generation=q.u.generation.wrapping_add(2);assert!(matches!(lifecycle::stage_at(&q.u,i),lifecycle::Stage::Mature));
 let budgets=q.u.ecology_stats()[25..=26].to_vec();r235_mode(on);botany::step_cell(&mut q.u,x,y,100);
 let ev=r235_take();let birth=q.u.cells[i].species==Seed;let t=q.u.life_trial.as_ref().unwrap();t.audit(&q.u);
 assert_eq!(birth,mode==8||(on&&mode<=1));assert_eq!(ev.len(),usize::from(mode<=1));
 assert_eq!(&q.u.ecology_stats()[25..=26],budgets.as_slice());assert_eq!(t.positions[low],Some(id));assert!(t.records[id].finish.is_none());
 if let Some(oid)=old{assert!(t.records[oid].finish.is_none());assert_eq!(t.records[oid].parent,Some(id));
  if on&&mode<=1{assert_eq!(t.positions[q.idx(x+1,y-1)],Some(oid));assert_eq!(t.positions[src],None);}else{assert_eq!(t.positions[src],Some(oid));}}
 if birth{let k=t.positions[i].unwrap();assert_ne!(Some(k),old);assert_eq!(t.records[k].parent,Some(id));assert_eq!(t.records[k].birth,tick);}
 (full_field_state(&q.u),birth,ev)
}
#[test]#[ignore]
fn r235_real_side_chute(){
 let mut out=Vec::new();
 for mode in 0..9{let(a,old,shadow)=r235_fixture(mode,false);let(b,new,actual)=r235_fixture(mode,true);
  if mode>1{assert_eq!((&a,old,&shadow),(&b,new,&actual));}else{assert_ne!(a,b);let mut e=actual[0].clone();assert!(!e["seedId"].is_null());e["seedId"]=Value::Null;assert_eq!(e,shadow[0]);}
  out.push(json!({"mode":mode,"before":old,"after":new,"stock":shadow,"candidate":actual,"exact":a==b}));}
 fs::write(env::var("R235_GUARD").unwrap(),serde_json::to_vec(&out).unwrap()).unwrap();
}
