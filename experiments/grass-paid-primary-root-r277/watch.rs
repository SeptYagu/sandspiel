//! Passive actual root receipts, not decision criteria. No persistent production state.
use super::*;
use serde::Serialize;
use serde_json::{json,Value};
use std::cell::RefCell;
use std::collections::BTreeSet;
#[derive(Clone,Debug,Serialize)]
struct Receipt{owner:usize,parent_seed:usize,birth:u32,tick:u32,original_opening:bool,source:usize,root:usize,source_before:Cell,bed_before:Cell,source_after:Cell,root_after:Cell,stamp:u16,temperature:i16}
#[derive(Default)]struct Watch{enabled:bool,opening:usize,initial:u32,receipts:Vec<Receipt>,rooted_week:BTreeSet<usize>,edible_week:BTreeSet<usize>,tip_present_week:BTreeSet<usize>}
thread_local!{static W:RefCell<Option<Watch>>=RefCell::new(None);}
pub(crate) fn begin(u:&Universe,on:bool){let t=u.life_trial.as_ref().unwrap();W.with(|w|{assert!(w.borrow_mut().replace(Watch{enabled:on,opening:t.records.len(),initial:u.simulation_ticks,..Default::default()}).is_none());});}
pub(crate) fn enabled()->bool{W.with(|w|w.borrow().as_ref().is_some_and(|v|v.enabled))}
pub(crate) fn record(u:&Universe,i:usize,j:usize,parent:Cell,bed:Cell){W.with(|w|{let mut b=w.borrow_mut();let v=b.as_mut().expect("tip recorded without actual arm");assert!(v.enabled);let t=u.life_trial.as_ref().unwrap();let id=t.positions[i].unwrap();let p=&t.records[id];assert_eq!(t.positions[j],Some(id));let seed=p.parent.unwrap();assert_eq!(t.records[seed].species,Species::Seed);assert_eq!(p.species,Species::Plant);assert_eq!(p.birth,u.simulation_ticks);assert_eq!(u.birth[i],u.birth[j]);assert_eq!(u.cells[i].ra,parent.ra-18);assert_eq!(u.cells[i].rb,parent.rb);assert_eq!(u.cells[j].species,Species::Plant);assert_eq!(u.cells[j].ra,18);assert_eq!(botany::water(u.cells[j].rb),bed.rb);assert_eq!(botany::nutrient(u.cells[j].rb)+1,bed.ra);assert_eq!(bed.species,Species::Soil);assert!(!v.receipts.iter().any(|q|q.owner==id));v.receipts.push(Receipt{owner:id,parent_seed:seed,birth:p.birth,tick:u.simulation_ticks,original_opening:seed<v.opening,source:i,root:j,source_before:parent,bed_before:bed,source_after:u.cells[i],root_after:u.cells[j],stamp:u.birth[j],temperature:u.temperatures[j]});});}
pub(crate) fn day(u:&Universe,rooted:&BTreeSet<usize>,edible:&BTreeSet<usize>){W.with(|w|{let mut b=w.borrow_mut();let Some(v)=b.as_mut()else{return;};let t=u.life_trial.as_ref().unwrap();for p in &v.receipts{if u.simulation_ticks<p.birth+7*super::super::climate::DAY_TICKS{continue;}if rooted.contains(&p.owner){v.rooted_week.insert(p.owner);}if edible.contains(&p.owner){v.edible_week.insert(p.owner);}let h=u.height as usize;let j=p.root;let direct=[(j%h+1<h).then(||j+1),j.checked_sub(h),(j+h<u.cells.len()).then(||j+h) ].iter().flatten().copied().any(|k|matches!(u.cells[k].species,Species::Soil|Species::Organic));if u.cells[j].species==Species::Plant&&t.positions[j]==Some(p.owner)&&u.birth[j]==p.stamp&&direct&&rooted.contains(&p.owner){v.tip_present_week.insert(p.owner);}}});}
pub(crate) fn snapshot()->Value{W.with(|w|{let x=w.borrow_mut().take().unwrap();json!({"enabled":x.enabled,"opening":x.opening,"initial":x.initial,"receipts":x.receipts,"rootedOwn7":x.rooted_week,"edibleOwn7":x.edible_week,"tipSamePositionOwner7":x.tip_present_week})})}

// Actual paid ordinary germination and controlled native geometry: no field edit.
fn fixture(kind:usize,on:bool)->Scenario{
 let mut s=Scenario::new(7,7);s.soil(2,3,5,6,5,8);s.set(3,2,Species::Seed);
 if kind==1{s.set(3,4,Species::Stone);} // no real deeper Soil
 if kind==2{s.set(2,3,Species::Empty);} // unshielded
 if kind==3{s.set_with(3,3,Species::Soil,1,4);} // actual W/N1 birth leaves no structural mineral
 if kind==4{s.set_with(3,3,Species::Soil,5,1);} // birth spends last W, next regular germination still succeeds
 if kind==5{let deep=s.idx(3,4);s.u.temperatures[deep]=0;} // real frozen lower bed
 if kind==6{let j=s.idx(3,3);let stale=u32::from_le_bytes([Species::Organic as u8,botany::pack(1,1),0,0]);assert!(s.u.restore_shared_bed_checkpoint(vec![j as u32,stale,20]));} // actual retained nonlife bank claim
 Trial::start(&mut s.u,false);begin(&s.u,on);s
}
#[test]
fn r277_genuine_primary_root_exact_budget_and_blockers(){
 for kind in 0..=6{
  let mut a=fixture(kind,true);let claim=a.u.shared_bed_checkpoint();let init=a.u.ecology_stats();let i=a.idx(3,2);let j=i+1;
  for _ in 0..64{botany::step_cell(&mut a.u,3,2,100);if a.u.cells[i].species==Species::Plant{break;}}
  assert_eq!(a.u.cells[i].species,Species::Plant);let e=a.u.ecology_stats();assert_eq!((e[25],e[26]),(init[25],init[26]));assert_eq!(a.u.shared_bed_checkpoint(),claim);let r=snapshot();let got=r["receipts"].as_array().unwrap();assert_eq!(got.len(),usize::from(kind==0));
  if kind==0{assert_eq!(a.u.cells[j].species,Species::Plant);assert_eq!(a.u.cells[i].ra,37);assert_eq!(a.u.cells[j].ra,18);assert_eq!(a.u.life_trial.as_ref().unwrap().positions[i],a.u.life_trial.as_ref().unwrap().positions[j]);assert_eq!(a.u.birth[i],a.u.birth[j]);}
  else{assert_eq!(a.u.cells[j].species,Species::Soil);assert_eq!(a.u.cells[i].ra,55);}
  a.u.life_trial.as_ref().unwrap().audit(&a.u);
 }
 let mut a=fixture(0,false);let i=a.idx(3,2);for _ in 0..64{botany::step_cell(&mut a.u,3,2,100);if a.u.cells[i].species==Species::Plant{break;}}assert_eq!(a.u.cells[i].ra,55);assert_eq!(a.u.cells[i+1].species,Species::Soil);assert!(snapshot()["receipts"].as_array().unwrap().is_empty());
 println!("R277 native primary root exact original paid birth, same owner/age, real water/mineral/energy, six negatives including a real preserved bank claim and disabled stock");
}
