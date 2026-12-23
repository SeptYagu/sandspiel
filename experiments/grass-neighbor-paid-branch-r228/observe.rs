// All extra observer code is confined to official native research builds.
use rand::Rng;
thread_local!{
 static R228_ON:RefCell<Option<bool>>=const{RefCell::new(None)};
 static R228_LOG:RefCell<Vec<Value>>=const{RefCell::new(Vec::new())};
 static R228_PENDING:RefCell<Option<(usize,usize,u32,Vec<u32>)>>=const{RefCell::new(None)};
}
fn r228_mode(on:bool){R228_ON.with(|a|*a.borrow_mut()=Some(on));R228_LOG.with(|a|a.borrow_mut().clear());R228_PENDING.with(|a|*a.borrow_mut()=None);}
fn r228_enabled()->bool{R228_ON.with(|a|a.borrow().unwrap_or(false))}
fn r228_take()->Vec<Value>{assert!(R228_PENDING.with(|a|a.borrow().is_none()));R228_LOG.with(|a|std::mem::take(&mut *a.borrow_mut()))}
pub(crate) fn r228_offer(u:&mut Universe,i:usize,ns:&[Option<usize>;4],e:u8,a:u8,n:&mut u8,roll:i32,seed_chance:i32){
 use Species::*;
 if *n!=0||R228_ON.with(|a|a.borrow().is_none())||crate::lifecycle::age(u.simulation_ticks,u.birth[i])<57{return;}
 let target=[ns[3],ns[1],ns[2]].iter().flatten().copied().find(|&j|u.cells[j].species==Empty);
 let Some(j)=target else{return};let h=u.height as usize;let len=u.cells.len();
 let mut best=None;let mut best_n=0;
 for k in ns.iter().flatten().copied(){
  let c=u.cells[k];if c.species!=Plant||u.birth[k]!=u.birth[i]{continue;}
  let nk=botany::nutrient(c.rb);if nk<=best_n{continue;}
  let near=faces(k,h,len);
  if nk==1&&[near[3],near[1],near[2]].iter().flatten().any(|&v|u.cells[v].species==Empty){continue;}
  best=Some(k);best_n=nk;
 }
 let Some(k)=best else{return};let tr=u.life_trial.as_ref().unwrap();
 let owner=tr.positions[i].unwrap();let donor=tr.positions[k].unwrap();let born=tr.records[owner].birth;
 assert!(u.simulation_ticks>=born+7*DAY);
 let mut look=u.rng.clone();
 if look.gen_range(0..roll)!=0||look.gen_range(0..seed_chance)!=0{return;}
 let on=r228_enabled();let dk=u.cells[k];let expected=vec![look.position as u32,(look.position>>32)as u32,u.generation as u32];
 R228_LOG.with(|w|w.borrow_mut().push(json!({"tick":u.simulation_ticks,"owner":owner,"ownerBorn":born,"donorOwner":donor,"sameOwner":owner==donor,"src":i,"target":j,"donor":k,"sourceStamp":u.birth[i],"donorStamp":u.birth[k],"sourceE":e,"sourceW":a,"donorBefore":[dk.ra,botany::water(dk.rb),best_n],"targetBefore":u.cells[j],"seedId":null})));
 if on{
  u.cells[k].rb=botany::pack(botany::water(dk.rb),best_n-1);*n=1;
  R228_PENDING.with(|p|{assert!(p.borrow().is_none());*p.borrow_mut()=Some((i,j,u.simulation_ticks,expected));});
 }
}
pub(crate) fn r228_after(u:&Universe,i:usize,j:usize,role:Species,e:u8,a:u8,n:u8){
 let op=R228_PENDING.with(|p|p.borrow_mut().take());let Some((src,tgt,tick,expected))=op else{return;};
 assert_eq!((src,tgt,tick),(i,j,u.simulation_ticks));assert_eq!(role,Species::Seed);assert_eq!(n,0);assert_eq!(u.simulation_random_state(),expected);
 let tr=u.life_trial.as_ref().unwrap();let seed=tr.positions[j].unwrap();let source=tr.positions[i].unwrap();assert_eq!(tr.records[seed].parent,Some(source));
 assert_eq!(tr.records[seed].birth,tick);assert!(!tr.records[seed].arrival);assert!(tr.records[source].finish.is_none());
 R228_LOG.with(|log|{let mut all=log.borrow_mut();let z=all.last_mut().unwrap();let k=z["donor"].as_u64().unwrap() as usize;let donor=tr.positions[k].unwrap();
  assert_eq!(z["owner"],json!(source));assert_eq!(z["donorOwner"],json!(donor));assert!(tr.records[donor].finish.is_none());
  let d=u.cells[k];let s=u.cells[j];assert_eq!((u.cells[i].species,d.species,s.species),(Species::Plant,Species::Plant,Species::Seed));
  assert_eq!(json!([d.ra,botany::water(d.rb),botany::nutrient(d.rb)+1]),z["donorBefore"]);assert_eq!(z["sourceE"],json!(e+30));assert_eq!(z["sourceW"],json!(a+botany::water(s.rb)));
  assert_eq!((s.ra,botany::nutrient(s.rb)),(30,0));z["seedId"]=json!(seed);z["sourceAfter"]=json!([e,a,n]);z["donorAfter"]=json!([d.ra,botany::water(d.rb),botany::nutrient(d.rb)]);
 });
}
fn r228_fixture(mode:u8,on:bool,seed:u32)->(String,Vec<Value>){
 use Species::*;
 let mut q=Scenario::new(10,7);let (x,y)=(4,3);let i=q.idx(x,y);let k=q.idx(x+1,y);
 q.set_with(x,y,Plant,95,botany::pack(2,0));q.set(x,y+1,Soil);
 q.set(x+1,y-1,Stone);q.set(x+2,y,Stone);q.set(x+1,y+1,Soil);q.set(x,y-1,Stone);
 if mode==2 {q.set(x+2,y,Empty);}
 if mode==3 {q.set(x-1,y,Wall);}
 if mode==4||mode==6 {q.set_with(x+1,y,Plant,91,botany::pack(2,1));}
 Trial::start(&mut q.u,false);lifecycle::born(&mut q.u,i);
 if mode!=4&&mode!=6{crate::lifetime::grow(&mut q.u,i,k,Plant,false);}
 q.set_with(x+1,y,Plant,91,botany::pack(2,if mode==1{0}else{1}));q.u.birth[k]=q.u.birth[i];
 let frame=if mode==5{4*DAY+8}else{8*DAY+8};
 if mode==4{q.u.birth[k]=lifecycle::stamp(DAY);}
 q.u.seed_initial_simulation(seed);q.u.restore_simulation_ticks(frame);q.u.temperatures.fill(18);
 q.u.generation=q.u.generation.wrapping_add(2);q.u.marks.clear();r228_mode(on);
 let budget=q.u.ecology_stats()[25..=26].to_vec();let old=q.u.simulation_random_state();
 botany::step_cell(&mut q.u,x,y,100);let ev=r228_take();
 assert_eq!(&q.u.ecology_stats()[25..=26],budget.as_slice());
 let tr=q.u.life_trial.as_ref().unwrap();tr.audit(&q.u);assert_eq!(q.u.cells[i].species,Plant);assert_eq!(q.u.cells[k].species,Plant);
 if !on||ev.is_empty(){assert_eq!(q.u.simulation_random_state(),old);}
 if (1..=5).contains(&mode){assert!(ev.is_empty());}
 (full_field_state(&q.u),ev)
}
#[test] #[ignore]
fn r228_paid_internal_branch(){
 let mut result=Vec::new();let(mut won,mut lost)=(None,None);
 for s in 1..=256{let(a,ev)=r228_fixture(0,false,s);let(b,n)=r228_fixture(0,true,s);
  if ev.is_empty(){assert!(n.is_empty());assert_eq!(a,b);if lost.is_none(){lost=Some(s);}}
  else{assert_eq!(ev.len(),1);assert_eq!(n.len(),1);assert!(ev[0]["seedId"].is_null()&&!n[0]["seedId"].is_null());assert_eq!(ev[0]["sameOwner"],true);assert_ne!(a,b);if won.is_none(){won=Some(s);result.push(json!({"mode":0,"seed":s,"base":ev,"paid":n}));}}
  if won.is_some()&&lost.is_some(){break;}
 }
 let win=won.unwrap();let miss=lost.unwrap();result.push(json!({"rejectedOrdinaryRandomDraw":miss}));
 for mode in 1..=5{let(a,p)=r228_fixture(mode,false,win);let(b,q)=r228_fixture(mode,true,win);assert_eq!((a,p),(b,q));result.push(json!({"mode":mode,"exact":true}));}
 let(a0,m0)=r228_fixture(6,false,win);let(a1,m1)=r228_fixture(6,true,win);assert_ne!(a0,a1);assert_eq!(m0.len(),1);assert_eq!(m1.len(),1);assert_eq!(m1[0]["sameOwner"],false);result.push(json!({"mode":6,"physicalCommonAgeButUnrelated":true,"trial":m1}));
 fs::write(env::var("R228_GUARD").unwrap(),serde_json::to_vec(&result).unwrap()).unwrap();
}