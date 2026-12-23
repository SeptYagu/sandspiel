use super::*;
use serde_json::{json,Value};
use sha2::{Digest,Sha256};
use std::{cell::RefCell,env,fs};

#[derive(Default)]
struct Tape{on:bool,paid:Vec<Value>}
thread_local!{static BRIDGE:RefCell<Option<Tape>>=const{RefCell::new(None)};}
pub(crate) struct Site{pub(crate) target:usize,food:usize,base:usize,mode:Species}
fn faces(i:usize,h:usize,len:usize)->[Option<usize>;4]{
 [if i%h+1<h{Some(i+1)}else{None},i.checked_sub(h),
  if i+h<len{Some(i+h)}else{None},if i%h>0{Some(i-1)}else{None}]
}
fn usable(u:&Universe,i:usize,root:bool)->bool{
 let c=u.cells[i];
 match c.species{
  Species::Wood => !root || u.temperatures[i]>0,
  Species::Organic => u.temperatures[i]>0 &&
    (c.rb<crate::soil::DECAY_DONE || (!root&&botany::nutrient(c.ra)>0)),
  _=>false
 }
}
pub(crate) fn site(u:&Universe,i:usize)->Option<Site>{
 use Species::*;
 if !BRIDGE.with(|p|p.borrow().as_ref().is_some_and(|x|x.on)){return None;}
 let h=u.height as usize;let w=u.width as usize;let x=i/h;
 let ns=faces(i,h,u.cells.len());
 if i%h+1>=h|| ns.iter().flatten().any(|&j|usable(u,j,false)) {return None;}
 let direct=[
   if x>=2 {Some((i-h,i-2*h))}else{None},
   if x+2<w {Some((i+h,i+2*h))}else{None}];
 for &(target,food) in direct.iter().flatten(){
  if u.cells[target].species!=Empty||!usable(u,food,true){continue;}
  let base=target+1;
  if !matches!(u.cells[base].species,Soil|Organic)||u.temperatures[base]<=0||
   !(botany::TEMP_MIN..=botany::TEMP_MAX).contains(&u.temperatures[target])||
   faces(target,h,u.cells.len()).iter().flatten().any(|&j|matches!(u.cells[j].species,Fire|Lava)) {continue;}
  return Some(Site{target,food,base,mode:u.cells[food].species});
 }
 None
}
pub(crate) fn grown(u:&Universe,i:usize,q:Site,w:u8,n:u8,e:u8){
 use Species::*;
 assert!((20..48).contains(&e)&&w>=1);
 let d=u.cells[q.target];let t=u.life_trial.as_ref().unwrap();
 let id=t.positions[i].expect("paid participating fungus must be a real living colony");
 assert_eq!(t.positions[q.target],Some(id));
 assert_eq!((d.species,d.ra,botany::water(d.rb),botany::nutrient(d.rb)),(Fungus,20,1,0));
 assert_eq!(u.birth[q.target],u.birth[i]);assert_eq!(u.cells[q.food].species,q.mode);
 BRIDGE.with(|p|p.borrow_mut().as_mut().unwrap().paid.push(json!({
   "owner":id,"mother":i,"tip":q.target,"ground":q.base,"food":q.food,"foodSpecies":q.mode,
   "tick":u.simulation_ticks,"parentAfter":[w,n,e],"cost":[1,1,20],"tipReserve":[1,0,20]})));
}
fn state(u:&Universe)->String{
 let j=json!({"cells":u.cells,"temp":u.temperatures,"birth":u.birth,"wind":u.winds,"burn":u.burns,
   "tick":u.simulation_ticks,"generation":u.generation,"weather":u.weather_checkpoint(),
   "rng":u.simulation_random_state(),"trial":u.life_trial,"bank":u.shared_bed_checkpoint(),
   "births":u.animal_birth_observation(),"arrivals":u.natural_colony_arrivals()});
 format!("{:x}",Sha256::digest(serde_json::to_vec(&j).unwrap()))
}
#[test]
#[ignore]
fn r207_native_paid_frontier(){
 use Species::*;
 let run=|mode:u8,rng:u32,on:bool|{
  let mut s=Scenario::new(13,12);let (x,y)=(6,5);
  let dx=if mode==1{-1isize}else{1};let tx=(x as isize+dx) as usize;let fx=(x as isize+2*dx) as usize;
  let i=s.idx(x,y);let j=s.idx(tx,y);let k=s.idx(fx,y);
  s.u.seed_initial_simulation(rng);s.u.temperatures.fill(18);
  let ee=if mode==2{38}else if mode==8{87}else{58};
  let ww=if mode==4{1}else{2};
  let nn=if mode==3{0}else{1};
  s.set_with(x,y,Fungus,ee,botany::pack(ww,nn));s.set(x,y+1,Wall);
  if mode!=6{s.set_with(tx,y+1,Soil,4,2);}
  if mode==5{s.set(tx,y,Wall);}
  if mode!=7{
   if mode==1{s.set_with(fx,y,Organic,botany::pack(2,3),1);}
   else{s.set(fx,y,Wood);}
   s.set(fx,y+1,Wall);
  }
  if mode==9{s.u.temperatures[j]=0;}
  if mode==10{s.set(x-1,y,Wood);}
  Trial::start(&mut s.u,false);lifecycle::born(&mut s.u,i);
  let t=s.u.life_trial.as_ref().unwrap();
  let owner=t.positions[i].unwrap();
  let budget=s.u.ecology_stats()[25..=26].to_vec();
  let meal_start=s.u.cells[k];
  BRIDGE.with(|p|{assert!(p.borrow().is_none());*p.borrow_mut()=Some(Tape{on,..Tape::default()});});
  let mut candidate_measure=None;
  for _ in 0..(if mode==10{1}else{16}){
   s.u.simulation_ticks+=8;s.u.generation=s.u.generation.wrapping_add(2);s.u.marks.clear();
   if s.u.cells[i].species!=Fungus {break;}
   botany::step_cell(&mut s.u,x,y,100);
   let used=BRIDGE.with(|p|!p.borrow().as_ref().unwrap().paid.is_empty());
   if used{
    let a=s.u.cells[i]; let b=s.u.cells[j];
    assert_eq!((botany::water(a.rb),botany::nutrient(a.rb),b.species,b.ra),(1,0,Fungus,20));
    assert_eq!(s.u.life_trial.as_ref().unwrap().positions[j],Some(owner));
    let pre=s.u.cells[k];assert_eq!(pre,meal_start);
    for _ in 0..40{
      s.u.simulation_ticks+=8;s.u.generation=s.u.generation.wrapping_add(2);s.u.marks.clear();
      if s.u.cells[j].species!=Fungus{break;}
      botany::step_cell(&mut s.u,tx,y,100);
      let after=s.u.cells[k];
      if mode==0&&pre.species==Wood&&after.species==Organic{
       assert_eq!(botany::nutrient(after.ra),4);
       candidate_measure=Some(json!({"realMeal":"wood_to_litter","from":pre.species,"to":after.species,"at":k,
         "newN":botany::nutrient(after.ra),"tick":s.u.simulation_ticks,"tip":j,"owner":owner}));
       break;
      }
      if mode==1&&pre.species==Organic&&after.species==Organic&&after.rb>pre.rb{
       assert_eq!((after.rb-pre.rb,botany::nutrient(after.ra)),(4,botany::nutrient(pre.ra)));
       candidate_measure=Some(json!({"realMeal":"litter_progress_plus_four","from":pre.species,"to":after.species,
         "at":k,"progress":[pre.rb,after.rb],"tick":s.u.simulation_ticks,"tip":j,"owner":owner}));
       break;
      }
    }
    if candidate_measure.is_some(){
     assert_eq!(s.u.life_trial.as_ref().unwrap().positions[j],Some(owner));
    }
    break;
   }
  }
  let tape=BRIDGE.with(|p|p.borrow_mut().take().unwrap());
  let t=s.u.life_trial.as_ref().unwrap();t.audit(&s.u);
  assert_eq!(&s.u.ecology_stats()[25..=26],budget.as_slice());
  let true_children=t.records.iter().filter(|r|r.species==Fungus&&r.parent==Some(owner)).count();
  (state(&s.u),tape.paid,candidate_measure,budget,true_children,s.u.cells[k])
 };
 let mut rows=Vec::new();
 for mode in 0..=1{
   let (seed,a,b)=(1..=128u32).find_map(|seed|{
    let a=run(mode,seed,false);let b=run(mode,seed,true);
    (a.1.is_empty()&&b.1.len()==1&&b.2.is_some()&&a.4==0&&b.4==0).then_some((seed,a,b))
   }).expect("native paid original substrate use must physically occur");
   assert_ne!(a.0,b.0);assert_eq!(a.3,b.3);
   assert_eq!(a.5.species,if mode==0{Wood}else{Organic});
   if mode==1{assert_eq!(a.5.rb,1);}
   rows.push(json!({"mode":mode,"rng":seed,"conserved":a.3,"sameColonyNoIndependentBirths":true,
    "actualClonalTip":b.1[0],"actualExistingFoodConsumed":b.2}));
 }
 for mode in 2..=10{
  let a=run(mode,29,false);let b=run(mode,29,true);
  assert_eq!(a.0,b.0);assert!(a.1.is_empty()&&b.1.is_empty()&&b.2.is_none());
  rows.push(json!({"mode":mode,"sameExactState":true,"trueNewColonies":a.4}));
 }
 let proof=json!({"native":true,"physicalClosedWn":true,"cases":rows,"noFieldNoRelease":true});
 fs::write(env::var("R207_GUARD").unwrap(),serde_json::to_vec(&proof).unwrap()).unwrap();
}
