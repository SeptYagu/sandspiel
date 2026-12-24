//! Passive first-own-day attribution, read-only game state; generic lifetime JSON is unchanged.
use super::{Species,Universe};
use std::cell::RefCell;
use serde_json::{Value,json};
use Species::{Plant,Seed,Empty,Organic,Soil,Fungus};
#[derive(Default)] struct Watch{enabled:bool,falls:Vec<[u32;14]>,detach:Vec<[u32;14]>}
thread_local!{static W:RefCell<Watch>=RefCell::new(Watch::default());}
pub(crate) fn begin(){W.with(|w|*w.borrow_mut()=Watch{enabled:true,..Default::default()});}
fn read(u:&Universe,i:usize)->Option<[u32;14]>{
 if u.cells[i].species!=Plant{return None;}
 let tr=u.life_trial.as_ref()?;let id=tr.positions[i]?;let r=&tr.records[id];let seed=r.parent?;
 if r.species!=Plant||tr.records[seed].species!=Seed||u.simulation_ticks-r.birth>crate::climate::DAY_TICKS{return None;}
 let h=u.height as usize;let y=i%h;let n=u.cells.len();if y+1>=h{return None;}
 let left=i.checked_sub(h);let right=i.checked_add(h).filter(|&j|j<n);let up=if y>0{Some(i-1)}else{None};
 let below=i+1;let faces=[Some(below),left,right,up];let sidebeds=faces[1..3].iter().flatten().filter(|&&j|matches!(u.cells[j].species,Organic|Soil)).count();
 let plants=faces.iter().flatten().filter(|&&j|u.cells[j].species==Plant).count();
 let other=if y+2<h{u.cells[below+1].species}else{Species::Wall};
 Some([u.simulation_ticks,id as u32,seed as u32,r.birth,i as u32,below as u32,u.cells[below].species as u32,other as u32,r.parts[0] as u32,sidebeds as u32,plants as u32,u.cells[i].ra as u32,u.cells[i].rb as u32,u.birth[i] as u32])
}
pub(crate) fn fell(u:&Universe,src:usize){let h=u.height as usize;if src%h==0||u.cells[src-1].species!=Plant{return;}
 if let Some(a)=read(u,src-1){W.with(|w|{let mut v=w.borrow_mut();if v.enabled{assert!(matches!(u.cells[src].species,Empty|Fungus));assert_eq!(u.cells[src+1].species,Organic);v.falls.push(a);}});}
}
pub(crate) fn detached(u:&Universe,i:usize){if let Some(a)=read(u,i){W.with(|w|{let mut v=w.borrow_mut();if v.enabled{v.detach.push(a);}});}}
pub(crate) fn snapshot()->Value{W.with(|w|{let v=w.borrow();json!({"falls":v.falls,"detach":v.detach})})}
