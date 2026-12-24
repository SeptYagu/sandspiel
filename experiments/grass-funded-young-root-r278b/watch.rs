//! Passive real paid placement receipts; no decision state, production physics or saved fields.
use super::*;
use serde::Serialize;
use serde_json::{json,Value};
use std::cell::RefCell;
use std::collections::BTreeSet;
#[derive(Clone,Debug,Serialize)]
struct Receipt{owner:usize,parent_seed:Option<usize>,birth:u32,tick:u32,original_opening:bool,source:usize,root:usize,source_before:Cell,bed_before:Cell,deep_before:Cell,source_after:Cell,root_after:Cell,stamp:u16,temperature:i16}
#[derive(Default)]struct Watch{enabled:bool,opening:usize,initial:u32,pending:Option<Receipt>,receipts:Vec<Receipt>,rooted_week:BTreeSet<usize>,edible_week:BTreeSet<usize>,tips_week:BTreeSet<usize>}
thread_local!{static W:RefCell<Option<Watch>>=RefCell::new(None);}
pub(crate) fn begin(u:&Universe,on:bool){let t=u.life_trial.as_ref().unwrap();W.with(|w|{assert!(w.borrow_mut().replace(Watch{enabled:on,opening:t.records.len(),initial:u.simulation_ticks,..Default::default()}).is_none());});}
pub(crate) fn enabled()->bool{W.with(|w|w.borrow().as_ref().is_some_and(|v|v.enabled))}
pub(crate) fn record_before(u:&Universe,i:usize,j:usize,parent:Cell,bed:Cell,deep:Cell){
 W.with(|w|{let mut b=w.borrow_mut();let v=b.as_mut().unwrap();assert!(v.enabled&&v.pending.is_none());let t=u.life_trial.as_ref().unwrap();let id=t.positions[i].unwrap();let p=&t.records[id];assert_eq!(p.species,Species::Plant);assert!(p.birth<=u.simulation_ticks&&matches!(lifecycle::stage_at(u,i),lifecycle::Stage::Young));if let Some(seed)=p.parent{assert_eq!(t.records[seed].species,Species::Seed);}
 assert_eq!(u.cells[i],parent);assert_eq!(u.cells[j],bed);assert_eq!(u.cells[j+1],deep);assert_eq!(parent.species,Species::Plant);assert_eq!(bed.species,Species::Soil);assert_eq!(deep.species,Species::Soil);
 assert!(parent.ra>=64&&bed.rb>=4&&bed.ra>0&&deep.rb>0&&deep.ra>0);
 v.pending=Some(Receipt{owner:id,parent_seed:p.parent,birth:p.birth,tick:u.simulation_ticks,original_opening:p.parent.is_some_and(|q|q<v.opening),source:i,root:j,source_before:parent,bed_before:bed,deep_before:deep,source_after:parent,root_after:bed,stamp:u.birth[i],temperature:u.temperatures[j]});
 });}
pub(crate) fn record_after(u:&Universe,i:usize,j:usize){W.with(|w|{let mut b=w.borrow_mut();let v=b.as_mut().unwrap();let mut p=v.pending.take().unwrap();let t=u.life_trial.as_ref().unwrap();
 assert_eq!((p.source,p.root),(i,j));assert_eq!((t.positions[i],t.positions[j]),(Some(p.owner),Some(p.owner)));assert_eq!(u.birth[i],p.stamp);assert_eq!(u.birth[j],p.stamp);assert_eq!(u.cells[i].ra,p.source_before.ra-18);assert!(u.cells[i].ra>=46);assert_eq!(u.cells[i].rb,p.source_before.rb);assert_eq!(u.cells[j].species,Species::Plant);assert_eq!(u.cells[j].ra,18);assert_eq!(botany::water(u.cells[j].rb),p.bed_before.rb);assert_eq!(botany::nutrient(u.cells[j].rb)+1,p.bed_before.ra);assert_eq!(u.cells[j+1],p.deep_before);
 p.source_after=u.cells[i];p.root_after=u.cells[j];v.receipts.push(p);
 });}
pub(crate) fn day(u:&Universe,rooted:&BTreeSet<usize>,edible:&BTreeSet<usize>){W.with(|w|{let mut b=w.borrow_mut();let Some(v)=b.as_mut()else{return;};let t=u.life_trial.as_ref().unwrap();for (ticket,p) in v.receipts.iter().enumerate(){if u.simulation_ticks<p.tick+7*super::super::climate::DAY_TICKS{continue;}if rooted.contains(&p.owner){v.rooted_week.insert(p.owner);}if edible.contains(&p.owner){v.edible_week.insert(p.owner);}let h=u.height as usize;let j=p.root;let direct=[(j%h+1<h).then(||j+1),j.checked_sub(h),(j+h<u.cells.len()).then(||j+h)].iter().flatten().copied().any(|k|matches!(u.cells[k].species,Species::Soil|Species::Organic));if u.cells[j].species==Species::Plant&&t.positions[j]==Some(p.owner)&&u.birth[j]==p.stamp&&direct&&rooted.contains(&p.owner){v.tips_week.insert(ticket);}}});}
pub(crate) fn snapshot()->Value{W.with(|w|{let x=w.borrow_mut().take().unwrap();assert!(x.pending.is_none());json!({"enabled":x.enabled,"opening":x.opening,"initial":x.initial,"receipts":x.receipts,"rootedPlacement7":x.rooted_week,"ediblePlacement7":x.edible_week,"tipSamePositionOwnerPlacement7":x.tips_week})})}
fn fixture(kind:usize,on:bool)->(Scenario,Vec<u32>,Value){
 let mut s=Scenario::new(7,7);s.u.seed_initial_simulation(73);s.soil(2,4,5,7,6,8);s.set(3,3,Species::Seed);
 for (x,y)in [(3,2),(2,3),(4,3)]{s.set(x,y,Species::Steam);}
 if kind==1{s.set_with(3,4,Species::Soil,8,4);}
 if kind==3{s.set(3,5,Species::Stone);}
 if kind==4{s.set(2,4,Species::Empty);}
 if kind==5{s.set_with(2,3,Species::Plant,51,botany::pack(2,2));}
 if kind==6{let j=s.idx(3,4);let stale=u32::from_le_bytes([Species::Organic as u8,botany::pack(1,1),0,0]);assert!(s.u.restore_shared_bed_checkpoint(vec![j as u32,stale,20]));}
 if kind==7{let k=s.idx(3,5);s.u.temperatures[k]=0;}
 if kind==8{s.set_with(3,4,Species::Soil,1,6);}
 let initial=s.u.ecology_stats();let bank=s.u.shared_bed_checkpoint();Trial::start(&mut s.u,false);begin(&s.u,on);let i=s.idx(3,3);
 for _ in 0..64{botany::step_cell(&mut s.u,3,3,100);if s.u.cells[i].species==Species::Plant{break;}}
 assert_eq!(s.u.cells[i].ra,55);assert_eq!(s.u.cells[i+1].species,Species::Soil);
 // A genuine stock root transport gives the recently germinated source actual reserve.
 // Pick the controlled day/vent condition deterministically without selecting on outcome.
 let tick=(1..super::super::climate::DAY_TICKS/8).map(|p|p*8).find(|&t|{
   let sun=super::super::climate::daylight(t);let vent=botany::transpiration_window(i,(t/8)as usize);
   if kind==9{sun==0}else{sun==100 && vent!=(kind==2)}
 }).unwrap();
 s.u.simulation_ticks=tick;botany::transport(&mut s.u);s.u.marks.clear();
 let light=super::super::climate::light_at(&s.u,3,3);assert_eq!(light>=botany::LIGHT_MIN,kind!=9);
 botany::step_cell(&mut s.u,3,3,light);
 let now=s.u.ecology_stats();assert_eq!((initial[25],initial[26]),(now[25],now[26]));assert_eq!(s.u.shared_bed_checkpoint(),bank);
 s.u.life_trial.as_ref().unwrap().audit(&s.u);let obs=snapshot();(s,bank,obs)
}
#[test]
fn r278_actual_young_root_energy_water_and_existing_priority(){
 for kind in 0..=9{
  let (a,ab,r)=fixture(kind,true);let (b,bb,c)=fixture(kind,false);assert_eq!(ab,bb);assert_eq!(a.u.simulation_random_state(),b.u.simulation_random_state());assert_eq!(a.u.temperatures,b.u.temperatures);assert!(c["receipts"].as_array().unwrap().is_empty());
  let q=r["receipts"].as_array().unwrap();assert_eq!(q.len(),usize::from(kind==0),"actual guard kind {kind}, source {:?}, bed {:?}",b.u.cells[b.idx(3,3)],b.u.cells[b.idx(3,4)]);
  if kind==0{let i=a.idx(3,3);let j=i+1;assert_eq!(a.u.cells[i].ra+18,b.u.cells[i].ra);assert!(a.u.cells[i].ra>=46);assert_eq!(a.u.cells[j].species,Species::Plant);assert_eq!(b.u.cells[j].species,Species::Soil);assert_eq!(botany::water(a.u.cells[j].rb),b.u.cells[j].rb);assert_eq!(botany::nutrient(a.u.cells[j].rb)+1,b.u.cells[j].ra);assert_eq!(a.u.life_trial.as_ref().unwrap().positions[i],a.u.life_trial.as_ref().unwrap().positions[j]);assert_eq!(a.u.birth[i],a.u.birth[j]);for k in 0..a.u.cells.len(){if k!=i&&k!=j{assert_eq!(a.u.cells[k],b.u.cells[k]);assert_eq!(a.u.birth[k],b.u.birth[k]);}}}
  else{assert_eq!(a.u.cells,b.u.cells);assert_eq!(a.u.birth,b.u.birth);}
 }
 println!("R278 actual standard seed birth and young photosynthesis/root payment, exact E46 source, real wet soil and nine native negatives identical");
}
