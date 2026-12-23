use super::*;
use serde_json::{Value,json};
use sha2::{Digest,Sha256};
use std::{cell::RefCell,collections::{BTreeSet,VecDeque},env,fs};
thread_local!{static ROOT:RefCell<Option<Vec<Value>>>=const{RefCell::new(None)};}
pub(crate) fn enabled()->bool{ROOT.with(|x|x.borrow().is_some())}
fn activate(){ROOT.with(|x|{assert!(!enabled());*x.borrow_mut()=Some(vec![])});}
fn end()->Option<Vec<Value>>{ROOT.with(|x|x.borrow_mut().take())}

pub(crate) fn record(u:&Universe,i:usize,j:usize,k:usize,before:crate::Cell){
 let a=u.cells[i];let b=u.cells[j];let t=u.life_trial.as_ref().unwrap();let id=t.positions[i].unwrap();
 assert_eq!(t.positions[j],Some(id));assert_eq!((a.species,b.species),(Species::Plant,Species::Plant));
 assert_eq!(u.birth[j],u.birth[i]);assert_ne!(u.birth[i],0);
 assert_eq!((a.ra+b.ra,botany::water(a.rb)+botany::water(b.rb)),(before.ra,botany::water(before.rb)));
 assert_eq!(botany::nutrient(a.rb)+botany::nutrient(b.rb)+1,botany::nutrient(before.rb));
 assert_eq!((b.ra,botany::water(b.rb),botany::nutrient(b.rb)),(12,1,0));
 assert_eq!(u.cells[k].species,Species::Organic);
 ROOT.with(|x|x.borrow_mut().as_mut().unwrap().push(json!({"owner":id,"original":i,"physicalTip":j,"organic":k,
   "tick":u.simulation_ticks,"assignedBirth":u.birth[i],"originalBefore":before,"originalAfter":a,
   "actualTip":b,"realOrganic":u.cells[k],"temperature":u.temperatures[j]})));
}
fn digest(u:&Universe)->String{
 let value=json!({"cells":u.cells,"temp":u.temperatures,"tick":u.simulation_ticks,"rng":u.simulation_random_state(),
     "weather":u.weather_checkpoint(),"birth":u.birth,"wind":u.winds,"fire":u.burns,"resources":u.ecology_stats(),
     "parked":u.shared_bed_checkpoint(),"lineage":u.life_trial.as_ref().unwrap()});
 format!("{:x}",Sha256::digest(serde_json::to_vec(&value).unwrap()))
}
fn masks(i:usize,h:usize,len:usize)->[Option<usize>;4]{
 [if i%h+1<h{Some(i+1)}else{None},i.checked_sub(h),if i+h<len{Some(i+h)}else{None},
  if i%h>0{Some(i-1)}else{None}]
}
fn live_food(s:&Scenario,id:usize)->(usize,usize){
 use Species::*;
 let u=&s.u;let t=u.life_trial.as_ref().unwrap();
 if t.records[id].finish.is_some(){return (0,0);}
 let mut q=VecDeque::new();let mut rooted=BTreeSet::new();
 for (i,&owner) in t.positions.iter().enumerate(){
  if owner==Some(id)&&u.cells[i].species==Plant&&masks(i,s.h,u.cells.len())[..3].iter().flatten().any(|&a|
     matches!(u.cells[a].species,Soil|Organic)){q.push_back(i);rooted.insert(i);}
 }
 let mut edible=0;
 while let Some(i)=q.pop_front(){
  let edges=masks(i,s.h,u.cells.len());
  if u.cells[i].ra>=46 && edges.iter().flatten().any(|&a|matches!(u.cells[a].species,Empty|Mite|Fungus)){edible+=1;}
  for a in edges.iter().flatten().copied(){
   if t.positions[a]==Some(id)&&u.cells[a].species==Plant&&rooted.insert(a){q.push_back(a);}
  }
 }
 (rooted.len(),edible)
}
#[test]
#[ignore]
fn r180_real_paid_root_gap_native_guard(){
 use Species::*;
 let days7=7*crate::climate::DAY_TICKS;
 let mut pairs=Vec::new();
 for mode in ["paid-depleted-a","paid-warm-b","no-fall","open-deeper","frozen","no-body-water","no-body-mineral","not-first-age","existing-anchor"]{
    let positive=matches!(mode,"paid-depleted-a"|"paid-warm-b");
    let mut row=Vec::new();
    for active in [false,true]{
       let (width,height,x,y,rng) = if mode=="paid-warm-b" {(41,22,19,7,3846271654)}else{(37,21,18,6,2940357115)};
       let mut s=Scenario::new(width,height);
       let i=s.idx(x,y);let j=s.idx(x,y+1);let k=s.idx(x,y+2);
       s.u.temperatures.fill(19);
       for xx in 3..width-3{
          for yy in (y+2)..height-3{
           if xx==x{continue;}
           s.set_with(xx,yy,Soil,5,3);
          }
       }
       // Both side columns are truly backed by more real Soil to preserve a possible contact for the prospective tip.
       // The original seedling remains directly above bare space once the old
       // Organic really falls into that space.
       s.set_with(x-1,y+1,Soil,5,3);
       s.set_with(x+1,y+1,Soil,5,3);
       s.set_with(x,y,Seed,30,0);
       s.set_with(x,y+1,Organic,botany::pack(4,if mode=="paid-warm-b"{4}else{1}),0);
       if mode!="open-deeper"{s.set(x,y+3,Stone);}
       if mode=="no-fall"{s.set(x,y+2,Stone);}
       if mode=="existing-anchor"{s.set_with(x+1,y,Soil,5,3);}
       s.u.seed_initial_simulation(rng);
       s.u.restore_simulation_ticks(2*crate::climate::DAY_TICKS+32);
       Trial::start(&mut s.u,false);lifecycle::born(&mut s.u,i);
       let seed=s.u.life_trial.as_ref().unwrap().positions[i].unwrap();
       let budget=s.u.ecology_stats()[25..=26].to_vec();
       for _ in 0..48{
          s.u.simulation_ticks+=8;s.u.marks.clear();
          botany::step_cell(&mut s.u,x,y,90);
          if s.u.cells[i].species==Plant {break;}
       }
       let t=s.u.life_trial.as_ref().unwrap();
       let owner=t.positions[i].unwrap();let born=t.records[owner].birth;
       assert_eq!(s.u.cells[i].species,Plant);assert_eq!(t.records[owner].parent,Some(seed));assert!(owner>seed);
       assert_eq!(born,s.u.simulation_ticks);
       let birth_paid= s.u.cells[i];let paid_bed=s.u.cells[j];
       assert_eq!((botany::water(birth_paid.rb),botany::nutrient(birth_paid.rb)),(1,1));
       assert_eq!((botany::water(paid_bed.ra),botany::nutrient(paid_bed.ra)),(3,if mode=="paid-warm-b"{3}else{0}));
       if mode=="not-first-age"{
           let older=born+lifecycle::TICKS_PER_PHASE;
           s.u.restore_simulation_ticks(older);
       }
       s.u.simulation_ticks+=8;s.u.marks.clear();
       crate::species::update_organic(paid_bed,crate::SandApi{x:x as i32,y:(y+1) as i32,universe:&mut s.u});
       if mode=="no-fall"{assert_eq!(s.u.cells[j].species,Organic);}
       else {assert_eq!((s.u.cells[j].species,s.u.cells[k].species,s.u.cells[k].ra),(Empty,Organic,paid_bed.ra));}
       if mode=="frozen"{s.u.temperatures[k]=0;}
       if matches!(mode,"no-body-water"|"no-body-mineral"){
         let w=botany::water(s.u.cells[i].rb);let n=botany::nutrient(s.u.cells[i].rb);
         let bed=s.u.cells[k].ra;
         let (dropw,dropn)=if mode=="no-body-water"{(w,0)}else{(0,n)};
         s.u.cells[i].rb=botany::pack(w-dropw,n-dropn);
         s.u.cells[k].ra=botany::pack(botany::water(bed)+dropw,botany::nutrient(bed)+dropn);
       }
       assert_eq!(&s.u.ecology_stats()[25..=26],budget.as_slice());
       let prior=digest(&s.u);let rng=s.u.simulation_random_state();let old_organic=s.u.cells[k];
       let original=s.u.cells[i];let marks=s.u.birth[i];let total_record_count=s.u.life_trial.as_ref().unwrap().records.len();
       if active{activate();}
       botany::transport(&mut s.u);
       let paid=end().unwrap_or_default();
       let should_pay=active&&positive;
       assert_eq!(!paid.is_empty(),should_pay);
       let real=s.u.life_trial.as_ref().unwrap();
       assert_eq!(s.u.simulation_random_state(),rng);
       assert_eq!(real.records.len(),total_record_count);
       assert_eq!(&s.u.ecology_stats()[25..=26],budget.as_slice());
       real.audit(&s.u);
       if should_pay {
          assert_eq!(paid.len(),1);
          assert_eq!((real.positions[i],real.positions[j]),(Some(owner),Some(owner)));
          assert_eq!((s.u.birth[i],s.u.birth[j]),(marks,marks));
          assert_eq!(paid[0]["realOrganic"],json!(old_organic));
          assert_eq!(paid[0]["originalBefore"],json!(original));
          assert_eq!(s.u.cells[k],old_organic);
       }
       let finish_before=real.records[owner].finish.map(|(q,t)|(q,format!("{t:?}")));
       if positive&&!active{assert_eq!(finish_before,Some((s.u.simulation_ticks,"Detached".into())));}
       if should_pay{assert!(finish_before.is_none());}
       if positive{s.run(born+days7-s.u.simulation_ticks);}
       let (rooted,food)=live_food(&s,owner);
       if should_pay {assert!(rooted>=1&&food>=1,"same actual seedling failed its first seven real days");}
       if !active&&positive{assert_eq!((rooted,food),(0,0));}
       assert_eq!(&s.u.ecology_stats()[25..=26],budget.as_slice());
       s.u.life_trial.as_ref().unwrap().audit(&s.u);
       row.push(json!({"pre":prior,"after":digest(&s.u),"seed":seed,"owner":owner,"born":born,"temperature":19,
          "normalAge":true,"actualStockPhysicalLitter":mode!="no-fall","calibratedNegativeReserves":matches!(mode,"no-body-water"|"no-body-mineral"),
          "paid":paid,"endBeforeFollow":finish_before,"actualSameRooted":rooted,"actualSameEdible":food,"sample":s.u.simulation_ticks,"budget":budget}));
    }
    assert_eq!(row[0]["pre"],row[1]["pre"]);
    assert_eq!(row[0]["owner"],row[1]["owner"]);
    if !positive{assert_eq!(row[0],row[1]);}
    pairs.push(json!({"case":mode,"testExpectedTreatment":positive,"stock":row[0],"treatment":row[1]}));
 }
 fs::write(env::var("R180_RESULT").unwrap(),serde_json::to_vec(&json!({"guardOnly":true,"normalAge":true,
      "noManufacturedSeedOrFood":true,"stockMaterialMovesUntouched":true,"results":pairs})).unwrap()).unwrap();
}
