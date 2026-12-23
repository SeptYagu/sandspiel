// R221 independently tests the transaction boundary of the one newly admitted RNG draw.
use rand::Rng;
thread_local!{
 static R221_ON:RefCell<bool>=const{RefCell::new(false)};
 static R221_DRAW:RefCell<Option<Vec<Value>>>=const{RefCell::new(None)};
}
fn r221_mode(on:bool){R221_ON.with(|v|*v.borrow_mut()=on);R221_DRAW.with(|v|*v.borrow_mut()=Some(Vec::new()));}
fn r221_take()->Vec<Value>{R221_DRAW.with(|v|v.borrow_mut().take().unwrap_or_default())}
pub(crate) fn r221_choice(u:&mut Universe,i:usize,j:usize,chance:i32)->bool{
 let before=u.simulation_random_state();
 let on=R221_ON.with(|v|*v.borrow());
 let seed=if on{
  let mut proposed=u.rng.clone();
  let won=proposed.gen_range(0..chance)==0;
  if won {u.rng=proposed;}
  won
 }else{u.rng.gen_range(0..chance)==0};
 let after=u.simulation_random_state();
 if on&&!seed{assert_eq!(before,after);}
 R221_DRAW.with(|v|if let Some(log)=v.borrow_mut().as_mut(){
   if let Some(tr)=u.life_trial.as_ref(){let owner=tr.positions[i].unwrap();
    log.push(json!([u.simulation_ticks,owner,i,j,seed,chance,before,after]));
   }
 });
 seed
}
#[test]
#[ignore]
fn r221_actual_random_transaction(){
 use Species::*;let age=crate::climate::DAY_TICKS;
 let mut witnesses=Vec::new();let mut rejected=false;let mut admitted=false;
 for seed in 1..=2048{
  r220_mode(false);let(a,av)=r220_fixture(71,2,age,seed,100,true,false);
  assert!(r221_take().is_empty());
  r220_mode(true);let(b,bv)=r220_fixture(71,2,age,seed,100,true,false);
  let b_draw=r221_take();
  if b_draw.len()!=1{continue;}
  let won=b_draw[0][4].as_bool().unwrap();
  if (won&&admitted)||(!won&&rejected){continue;}
  r220_mode(true);r221_mode(true);let(c,cv)=r220_fixture(71,2,age,seed,100,true,false);
  let c_draw=r221_take();assert_eq!(c_draw.len(),1);
  assert_eq!(&b_draw[0].as_array().unwrap()[..7],&c_draw[0].as_array().unwrap()[..7]);
  let j=a.idx(4,2);assert_eq!(av.len(),1);assert_eq!(bv.len(),1);assert_eq!(cv.len(),1);
  assert_eq!(a.u.cells[j].species,Plant);
  if won{
   assert_eq!(b.u.cells[j].species,Seed);assert_eq!(c.u.cells[j].species,Seed);
   assert_eq!(full_field_state(&b.u),full_field_state(&c.u));
   assert_eq!(bv,cv);assert_eq!(b_draw,c_draw);admitted=true;
  }else{
   assert_eq!(b.u.cells[j].species,Plant);assert_eq!(c.u.cells[j].species,Plant);assert_eq!(av,bv);assert_eq!(av,cv);
   assert_eq!(full_field_state(&a.u),full_field_state(&c.u));
   assert_ne!(a.u.simulation_random_state(),b.u.simulation_random_state());
   assert_eq!(a.u.simulation_random_state(),c.u.simulation_random_state());
   assert_eq!(c_draw[0][6],c_draw[0][7]);assert_ne!(b_draw[0][6],b_draw[0][7]);rejected=true;
  }
  witnesses.push(json!({"seed":seed,"won":won,"stockEqualsTransactional":full_field_state(&a.u)==full_field_state(&c.u),"r220EqualsTransactional":full_field_state(&b.u)==full_field_state(&c.u),"stock":av,"old":bv,"new":cv,"oldDraw":b_draw,"newDraw":c_draw}));
  if admitted&&rejected{break;}
 }
 assert!(admitted&&rejected);
 fs::write(env::var("R221_GUARD").unwrap(),serde_json::to_vec(&witnesses).unwrap()).unwrap();
}
