// Test-only R220: observe a paid native branch; one real energy eligibility change.
thread_local! {
 static R220_ON:RefCell<bool>=const{RefCell::new(false)};
 static R220_EVENTS:RefCell<Option<Vec<Value>>>=const{RefCell::new(None)};
}
fn r220_mode(on:bool){
 R220_ON.with(|a|*a.borrow_mut()=on);
 R220_EVENTS.with(|a|*a.borrow_mut()=Some(Vec::new()));
}
pub(crate) fn r220_enabled()->bool{R220_ON.with(|a|*a.borrow())}
fn r220_take()->Vec<Value>{R220_EVENTS.with(|a|a.borrow_mut().take().unwrap_or_default())}
pub(crate) fn r220_branch(u:&Universe,i:usize,j:usize,stage:&crate::lifecycle::Stage,e:u8,a:u8,n:u8,w:u8){
 if !matches!(stage,crate::lifecycle::Stage::Mature|crate::lifecycle::Stage::Old){return;}
 R220_EVENTS.with(|v|if let Some(out)=v.borrow_mut().as_mut(){
   let Some(tr)=u.life_trial.as_ref() else{return;};
   let owner=tr.positions[i].unwrap();let child=tr.positions[j].unwrap();
   assert!(matches!(u.cells[j].species,Plant|Seed));
   assert_eq!(u.cells[j].ra,30);assert_eq!(botany::water(u.cells[j].rb),w);
   assert_eq!(botany::nutrient(u.cells[j].rb),0);
   if u.cells[j].species==Seed{
      assert_ne!(owner,child);assert_eq!(tr.records[child].parent,Some(owner));
      assert_eq!(tr.records[child].birth,u.simulation_ticks);
   }else{assert_eq!(owner,child);}
   out.push(json!([u.simulation_ticks,owner,child,i,j,u.cells[j].species,
      [e+30,a+w,n+1],[e,a,n],w,u.generous_ecology(),matches!(stage,crate::lifecycle::Stage::Old)]));
 });
}
fn r220_fixture(raw_e:u8,n:u8,age:u32,seed:u32,light:u8,generous:bool,blocked:bool)->(Scenario,Vec<Value>){
 use Species::*;
 let mut q=Scenario::new(9,9);q.u.temperatures.fill(20);
 q.u.seed_initial_simulation(seed);q.u.test_generous_ecology=generous;
 let (x,y)=(4,3);let i=q.idx(x,y);let j=i-1;
 q.u.restore_simulation_ticks(crate::climate::DAY_TICKS*3);
 q.set_with(x,y,Plant,raw_e,botany::pack(0,n));
 q.set_with(x,y+1,Soil,4,3);
 q.set(x-1,y,Stone);q.set(x+1,y,Stone);
 if blocked{q.set(x,y-1,Stone);}
 Trial::start(&mut q.u,false);
 q.u.birth[i]=lifecycle::stamp(q.u.simulation_ticks-age);
 let birth=q.u.birth[i];let budget=q.u.ecology_stats()[25..=26].to_vec();
 q.u.marks.clear();botany::step_cell(&mut q.u,x,y,light);
 q.u.life_trial.as_ref().unwrap().audit(&q.u);
 assert_eq!(&q.u.ecology_stats()[25..=26],budget.as_slice());
 assert_eq!(q.u.birth[i],birth);
 let ev=r220_take();
 for r in &ev{
   let pp=r[6].as_array().unwrap();let aa=r[7].as_array().unwrap();
   assert_eq!(pp[0].as_u64().unwrap()-30,aa[0].as_u64().unwrap());
   assert_eq!(pp[2].as_u64().unwrap()-1,aa[2].as_u64().unwrap());
   assert_eq!(q.u.cells[i].ra,aa[0].as_u64().unwrap() as u8);
   assert_eq!(botany::nutrient(q.u.cells[i].rb),aa[2].as_u64().unwrap() as u8);
   assert_eq!(q.u.cells[j].species,if r[5]=="Seed"{Seed}else{Plant});
 }
 (q,ev)
}
#[test]
#[ignore]
fn r220_real_mature_branch(){
 use Species::*;
 let age=crate::climate::DAY_TICKS;
 let mut evidence=Vec::new();
 let positive=(1..=2048).find(|&seed|{
  r220_mode(true);
  let (q,r)=r220_fixture(71,2,age,seed,100,true,false);
  q.u.cells[q.idx(4,2)].species==Seed && r.len()==1
 }).expect("the actual relaxed paid branch must create a real Seed");
 for (name,e,n,age,light,generous,blocked) in [
 ("PAY",71,2,age,100,true,false),
 ("STOCK_HIGH",85,2,age,100,true,false),
 ("LOW_ENERGY",60,2,age,100,true,false),
 ("NO_N",71,0,age,100,true,false),
 ("DARK",71,2,age,0,true,false),
 ("CLASSIC",71,2,age,100,false,false),
 ("NO_SPACE",71,2,age,100,true,true),
 ("YOUNG",71,2,0,100,true,false)]{
  r220_mode(false);let(a,av)=r220_fixture(e,n,age,positive,light,generous,blocked);
  r220_mode(true);let(b,bv)=r220_fixture(e,n,age,positive,light,generous,blocked);
  let (i,j)=(a.idx(4,3),a.idx(4,2));
  if name=="PAY"{
   assert_eq!(a.u.cells[j].species,Plant);assert_eq!(b.u.cells[j].species,Seed);
   assert_eq!(av.len(),1);assert_eq!(bv.len(),1);
   assert_eq!(av[0][6],bv[0][6]);assert_eq!(av[0][7],bv[0][7]);
   assert_eq!(a.u.cells[i],b.u.cells[i]);assert_eq!(bv[0][6],json!([70,0,2]));assert_eq!(bv[0][7],json!([40,0,1]));
  }else{
   assert_eq!(full_field_state(&a.u),full_field_state(&b.u),"{}",name);
   assert_eq!(av,bv);
  }
  evidence.push(json!({"case":name,"seed":positive,"base":av,"candidate":bv,"same":full_field_state(&a.u)==full_field_state(&b.u)}));
 }
 fs::write(env::var("R220_GUARD").unwrap(),serde_json::to_vec(&evidence).unwrap()).unwrap();
}
