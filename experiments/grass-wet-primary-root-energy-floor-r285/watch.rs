//! Passive actual root receipts, not decision criteria. No persistent production state.
use super::*;
use serde::Serialize;
use serde_json::{json,Value};
use std::cell::RefCell;
use std::collections::{BTreeSet,BTreeMap};
#[derive(Clone,Debug,Serialize)]
struct Receipt{owner:usize,parent_seed:usize,birth:u32,tick:u32,original_opening:bool,source:usize,root:usize,source_before:Cell,bed_before:Cell,source_after:Cell,root_after:Cell,stamp:u16,temperature:i16}
#[derive(Default)]struct Watch{enabled:bool,opening:usize,initial:u32,receipts:Vec<Receipt>,rooted_week:BTreeSet<usize>,edible_week:BTreeSet<usize>,tip_present_week:BTreeSet<usize>,energy:EnergyStats,paid_roots:BTreeMap<usize,(usize,u16)>}
#[derive(Clone,Debug,Serialize)]
struct EnergyReceipt{tick:u32,source:usize,root:usize,source_owner:Option<usize>,root_owner:Option<usize>,known_paid_root:bool,before:[u8;2],after:[u8;2],ordinary:i16,actual:i16}
#[derive(Default,Serialize)]
struct EnergyStats{limited:u64,source_energy_retained:u64,matched_owners:u64,known_paid_roots:u64,source_preserved_edible:u64,eligible:u64,eligible_known:u64,lower_energy_bands:[u64;4],eligible_known_bands:[u64;4],owners:BTreeSet<usize>,first:Option<EnergyReceipt>,first_cross_owner:Option<EnergyReceipt>}
pub(crate) fn energy_transfer(u:&Universe,a:usize,b:usize,before:[u8;2],ordinary:i16,actual:i16){W.with(|w|{
 let mut q=w.borrow_mut();let v=q.as_mut().expect("energy changed without enabled experiment");assert!(v.enabled);
 let t=u.life_trial.as_ref().unwrap();let sa=t.positions[a];let sb=t.positions[b];let after=[u.cells[a].ra,u.cells[b].ra];
 assert!(ordinary>=actual&&actual>=0&&ordinary>0&&u.cells[a].species==Species::Plant&&u.cells[b].species==Species::Plant);
 assert_eq!(ordinary,(before[0] as i16-before[1] as i16)/4);assert_eq!(after[0] as i16,before[0] as i16-actual);assert_eq!(after[1] as i16,before[1] as i16+actual);
 assert_eq!(before[0] as u16+before[1] as u16,after[0] as u16+after[1] as u16);assert_eq!(actual,ordinary.min((46i16-before[1] as i16).max(0)));
 let same=sa.is_some()&&sa==sb;let known=same&&v.paid_roots.get(&sb.unwrap())==Some(&(b,u.birth[b]));
 let row=EnergyReceipt{tick:u.simulation_ticks,source:a,root:b,source_owner:sa,root_owner:sb,known_paid_root:known,before,after,ordinary,actual};
 let e=&mut v.energy;
 let band=match before[1]{0..=17=>0,18..=45=>1,46..=64=>2,_=>3};
 e.eligible+=1;e.eligible_known+=known as u64;e.lower_energy_bands[band]+=1;e.eligible_known_bands[band]+=known as u64;
 if ordinary==actual{return;}
 e.limited+=1;e.source_energy_retained+=(ordinary-actual) as u64;e.matched_owners+=same as u64;e.known_paid_roots+=known as u64;e.source_preserved_edible+=(before[0] as i16-ordinary<46&&after[0]>=46) as u64;
 if known{e.owners.insert(sb.unwrap());}if e.first.is_none(){e.first=Some(row.clone());}if !same&&e.first_cross_owner.is_none(){e.first_cross_owner=Some(row);}
});}
thread_local!{static W:RefCell<Option<Watch>>=RefCell::new(None);}
pub(crate) fn begin(u:&Universe,on:bool){let t=u.life_trial.as_ref().unwrap();W.with(|w|{assert!(w.borrow_mut().replace(Watch{enabled:on,opening:t.records.len(),initial:u.simulation_ticks,..Default::default()}).is_none());});}
pub(crate) fn enabled()->bool{W.with(|w|w.borrow().as_ref().is_some_and(|v|v.enabled))}
pub(crate) fn record(u:&Universe,i:usize,j:usize,parent:Cell,bed:Cell){W.with(|w|{let mut b=w.borrow_mut();let v=b.as_mut().expect("tip recorded without actual arm");assert!(v.enabled);let t=u.life_trial.as_ref().unwrap();let id=t.positions[i].unwrap();let p=&t.records[id];assert_eq!(t.positions[j],Some(id));let seed=p.parent.unwrap();assert_eq!(t.records[seed].species,Species::Seed);assert_eq!(p.species,Species::Plant);assert_eq!(p.birth,u.simulation_ticks);assert_eq!(u.birth[i],u.birth[j]);assert_eq!(u.cells[i].ra,parent.ra-18);assert_eq!(u.cells[i].rb,parent.rb);assert_eq!(u.cells[j].species,Species::Plant);assert_eq!(u.cells[j].ra,18);assert_eq!(botany::water(u.cells[j].rb),bed.rb);assert_eq!(botany::nutrient(u.cells[j].rb)+1,bed.ra);assert_eq!(bed.species,Species::Soil);assert!(v.paid_roots.insert(id,(j,u.birth[j])).is_none());v.receipts.push(Receipt{owner:id,parent_seed:seed,birth:p.birth,tick:u.simulation_ticks,original_opening:seed<v.opening,source:i,root:j,source_before:parent,bed_before:bed,source_after:u.cells[i],root_after:u.cells[j],stamp:u.birth[j],temperature:u.temperatures[j]});});}
pub(crate) fn day(u:&Universe,rooted:&BTreeSet<usize>,edible:&BTreeSet<usize>){W.with(|w|{let mut b=w.borrow_mut();let Some(v)=b.as_mut()else{return;};let t=u.life_trial.as_ref().unwrap();for p in &v.receipts{if u.simulation_ticks<p.birth+7*super::super::climate::DAY_TICKS{continue;}if rooted.contains(&p.owner){v.rooted_week.insert(p.owner);}if edible.contains(&p.owner){v.edible_week.insert(p.owner);}let h=u.height as usize;let j=p.root;let direct=[(j%h+1<h).then(||j+1),j.checked_sub(h),(j+h<u.cells.len()).then(||j+h) ].iter().flatten().copied().any(|k|matches!(u.cells[k].species,Species::Soil|Species::Organic));if u.cells[j].species==Species::Plant&&t.positions[j]==Some(p.owner)&&u.birth[j]==p.stamp&&direct&&rooted.contains(&p.owner){v.tip_present_week.insert(p.owner);}}});}
pub(crate) fn snapshot()->Value{W.with(|w|{let x=w.borrow_mut().take().unwrap();json!({"enabled":x.enabled,"opening":x.opening,"initial":x.initial,"receipts":x.receipts,"rootedOwn7":x.rooted_week,"edibleOwn7":x.edible_week,"tipSamePositionOwner7":x.tip_present_week,"energyLimits":x.energy})})}

// Actual paid ordinary germination and controlled native geometry: no field edit.
fn fixture(kind:usize,on:bool)->Scenario{
 let mut s=Scenario::new(7,7);s.soil(2,3,5,6,5,8);s.set(3,2,Species::Seed);
 if kind==1{s.set(3,4,Species::Stone);} // no real deeper Soil
 if kind==2{s.set(2,3,Species::Empty);} // unshielded
 if kind==3{s.set_with(3,3,Species::Soil,1,4);} // actual W/N1 birth leaves no structural mineral
 if kind==4{s.set_with(3,3,Species::Soil,5,1);} // birth spends last W, next regular germination still succeeds
 if kind==5{let deep=s.idx(3,4);s.u.temperatures[deep]=0;} // real frozen lower bed
 if kind==6{let j=s.idx(3,3);let stale=u32::from_le_bytes([Species::Organic as u8,botany::pack(1,1),0,0]);assert!(s.u.restore_shared_bed_checkpoint(vec![j as u32,stale,20]));} // actual retained nonlife bank claim
 if kind==7{s.set_with(3,3,Species::Soil,5,3);} // original germination pays one W leaving W2, never a primary-root intervention
 Trial::start(&mut s.u,false);begin(&s.u,on);s
}
#[test]
fn r285_genuine_primary_root_floor_and_blockers(){
 for kind in 0..=7{
  let mut a=fixture(kind,true);let claim=a.u.shared_bed_checkpoint();let init=a.u.ecology_stats();let i=a.idx(3,2);let j=i+1;
  for _ in 0..64{botany::step_cell(&mut a.u,3,2,100);if a.u.cells[i].species==Species::Plant{break;}}
  assert_eq!(a.u.cells[i].species,Species::Plant);let e=a.u.ecology_stats();assert_eq!((e[25],e[26]),(init[25],init[26]));assert_eq!(a.u.shared_bed_checkpoint(),claim);if kind==0{
    botany::transport(&mut a.u);assert_eq!((a.u.cells[i].ra,a.u.cells[j].ra),(33,22));
    let q=a.u.ecology_stats();assert_eq!((q[25],q[26]),(init[25],init[26]));
    // Controlled energy input only in this actual native fixture; the real field receives no external energy.
    a.u.cells[i].ra=84;a.u.cells[j].ra=45;
    botany::transport(&mut a.u);assert_eq!((a.u.cells[i].ra,a.u.cells[j].ra),(83,46));
    let q=a.u.ecology_stats();assert_eq!((q[25],q[26]),(init[25],init[26]));
  }
  let r=snapshot();if kind==0{assert_eq!(r["energyLimits"]["limited"],1);assert_eq!(r["energyLimits"]["source_energy_retained"],8);assert_eq!(r["energyLimits"]["eligible"],2);assert_eq!(r["energyLimits"]["eligible_known"],2);assert_eq!(r["energyLimits"]["known_paid_roots"],1);}else{assert_eq!(r["energyLimits"]["limited"],0);}
  let got=r["receipts"].as_array().unwrap();assert_eq!(got.len(),usize::from(kind==0));
  if kind==0{assert_eq!(a.u.cells[j].species,Species::Plant);assert_eq!(a.u.cells[i].ra,83);assert_eq!(a.u.cells[j].ra,46);assert_eq!(a.u.life_trial.as_ref().unwrap().positions[i],a.u.life_trial.as_ref().unwrap().positions[j]);assert_eq!(a.u.birth[i],a.u.birth[j]);}
  else{assert_eq!(a.u.cells[j].species,Species::Soil);assert_eq!(a.u.cells[i].ra,55);}
  a.u.life_trial.as_ref().unwrap().audit(&a.u);
 }
 let mut exposed=fixture(0,true);let i=exposed.idx(3,2);let j=i+1;for _ in 0..64{botany::step_cell(&mut exposed.u,3,2,100);if exposed.u.cells[i].species==Species::Plant{break;}}assert_eq!(exposed.u.cells[j].species,Species::Plant);
 exposed.set(2,3,Species::Empty);botany::transport(&mut exposed.u);assert_eq!((exposed.u.cells[i].ra,exposed.u.cells[j].ra),(33,22));assert_eq!(snapshot()["energyLimits"]["limited"],0);
 let mut a=fixture(0,false);let i=a.idx(3,2);for _ in 0..64{botany::step_cell(&mut a.u,3,2,100);if a.u.cells[i].species==Species::Plant{break;}}assert_eq!(a.u.cells[i].ra,55);assert_eq!(a.u.cells[i+1].species,Species::Soil);assert!(snapshot()["receipts"].as_array().unwrap().is_empty());
 println!("R285 native primary root real low-energy delivery and exact physical surplus cap; exact original paid birth, same owner/age, real water/mineral/energy, seven negatives including a real preserved bank claim, dry post-payment root, exposed ordinary transfer, actual energy conservation and disabled stock");
}
