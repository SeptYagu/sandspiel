//! R72 test-only physical density variant. No new seed or resource is born.
use super::{Trial, Universe, Cell, Species, botany, lifecycle};
use crate::EMPTY_CELL;
use std::collections::BTreeMap;
type Slot=(usize,usize); // 4 horizontal lanes per coarse column, same simulation row.
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
struct Grain{ cell:Cell,temp:i16,stamp:u16,id:usize,adopted:u32 }
#[derive(Default)]
pub(crate) struct Bank{
 pub(crate) enabled:bool,
 grains:BTreeMap<Slot,Grain>,
 adopted:Vec<(usize,usize,usize,Slot)>,
 moves:Vec<(usize,Slot,Slot)>,
 roots:Vec<(usize,usize,usize)>,
 meals:Vec<usize>,
}
const MAX:usize=4096;
impl Bank{
 fn base(u:&Universe,p:Slot)->usize {(p.0/4)*(u.height as usize)+p.1}
 fn local(&self,u:&Universe,i:usize)->Option<Slot>{
  let h=u.height as usize;let x=(i/h)*4;let y=i%h;
  (0..4).map(|n|(x+n,y)).find(|p|self.grains.contains_key(p))
 }
 fn count(&self,u:&Universe,i:usize)->usize{
  let h=u.height as usize;let x=(i/h)*4;let y=i%h;
  (0..4).map(|n|(x+n,y)).filter(|p|self.grains.contains_key(p)).count()
 }
 fn balance(&self)->(u32,u32){
  let mut w=0;let mut n=0;
  for g in self.grains.values(){
   let (u,v)=crate::mineral_ledger::modeled_units(g.cell);w+=u;n+=v;
  }
  (w,n)
 }
 fn exhibit(u:&mut Universe,i:usize,g:Grain){
  debug_assert_eq!(u.cells[i].species,Species::Empty);
  let t=u.life_trial.as_mut().unwrap();
  assert!(t.positions[i].is_none());
  t.positions[i]=Some(g.id);
  u.cells[i]=g.cell;u.birth[i]=g.stamp;u.temperatures[i]=g.temp;
 }
 fn phys(&mut self,u:&mut Universe){
  let h=u.height as usize;
  let mut a:Vec<_>=self.grains.keys().copied().collect();
  a.sort_by_key(|&(x,y)|(std::cmp::Reverse(y),x));
  for p in a{
   let Some(g)=self.grains.get(&p).copied() else{continue;};
   if g.adopted==u.simulation_ticks||p.1+1>=h{continue;}
   let q=(p.0,p.1+1);let dst=Self::base(u,q);
   // One ordinary-row step in one real physics tick, no extra coarse jump.
   // Only an actually passable location and the particular ~quarter-width
   // lane must be available: independent others can enter neighboring lanes.
   if matches!(u.cells[dst].species,Species::Empty|Species::Fungus)&&!self.grains.contains_key(&q){
    self.grains.remove(&p).unwrap();
    assert!(self.grains.insert(q,g).is_none());
    if self.moves.len()<16384{self.moves.push((g.id,p,q));}
   }
  }
 }
 fn evaluate(&mut self,u:&mut Universe){
  let h=u.height as usize;
  let a:Vec<_>=self.grains.keys().copied().collect();
  for p in a{
   let Some(g)=self.grains.get(&p).copied() else{continue;};
   let i=Self::base(u,p);let y=i%h;
   // Only let the ordinary one-body action claim a new ordinary whole
   // tile when it really has that coarse space to itself.
   if u.cells[i].species!=Species::Empty||self.count(u,i)!=1 {continue;}
   let saved=(u.cells[i],u.birth[i],u.temperatures[i]);
   let light=crate::climate::light_at(u,i/h,y);
   Self::exhibit(u,i,g);
   botany::step_cell(u,i/h,y,light);
   if u.cells[i].species==Species::Seed{
    let t=u.life_trial.as_mut().unwrap();assert_eq!(t.positions[i].take(),Some(g.id));
    self.grains.insert(p,Grain{cell:u.cells[i],temp:u.temperatures[i],stamp:u.birth[i],..g});
    (u.cells[i],u.birth[i],u.temperatures[i])=saved;
   }else{
    let older=self.grains.remove(&p).unwrap();
    if u.cells[i].species==Species::Plant{
     let t=u.life_trial.as_ref().unwrap();let child=t.positions[i].unwrap();
     assert_eq!(t.records[child].parent,Some(older.id));
     self.roots.push((older.id,child,i));
    }else{assert_eq!(u.cells[i].species,Species::Organic);}
   }
  }
 }
 fn eat(&mut self,u:&mut Universe,mite:usize,i:usize)->bool{
  if u.cells[mite].species!=Species::Mite||u.cells[i].species!=Species::Empty{return false;}
  let Some(p)=self.local(u,i) else{return false;};
  let a=self.grains.remove(&p).unwrap();
  Self::exhibit(u,i,a);
  // Exact originally modeled regular seed meal/overflow path, not a
  // different animal appetite, reward, or mineral available.
  crate::fauna::eat(u,mite,i);
  self.meals.push(a.id);true
 }
}
pub(crate) fn after_ordinary_fall(u:&mut Universe,src:usize,dst:usize){
 if !u.test_lanes.enabled||u.test_lanes.grains.len()>=MAX||u.life_trial.is_none()||u.cells[dst].species!=Species::Seed{return;}
 let h=u.height as usize;
 assert_eq!(src+1,dst);assert_ne!(dst%h,0);
 let x=(dst/h)*4;let y=dst%h;let time=u.simulation_ticks;
 let k=&mut u.test_lanes;
 let shift=(3*(src%h)+src/h+(time&3) as usize)&3;
 let Some(p)=(0..4).map(|c|(x+((c+shift)&3),y)).find(|p|!k.grains.contains_key(p)) else{return;};
 let id=u.life_trial.as_mut().unwrap().positions[dst].take().expect("physical movement must retain identity");
 let old=Grain{cell:u.cells[dst],temp:u.temperatures[dst],stamp:u.birth[dst],id,adopted:time};
 assert!(k.grains.insert(p,old).is_none());
 k.adopted.push((id,src,dst,p));
 u.cells[dst]=EMPTY_CELL;lifecycle::clear(u,dst);
}
pub(crate) fn phys(u:&mut Universe){
 if !u.test_lanes.enabled||u.test_lanes.grains.is_empty(){return;}
 let mut k=std::mem::take(&mut u.test_lanes);k.phys(u);u.test_lanes=k;
}
pub(crate) fn evaluate(u:&mut Universe){
 if !u.test_lanes.enabled||u.test_lanes.grains.is_empty(){return;}
 let mut k=std::mem::take(&mut u.test_lanes);k.evaluate(u);u.test_lanes=k;
}
pub(crate) fn regular_food(u:&mut Universe,mite:usize,i:usize)->bool{
 if !u.test_lanes.enabled||u.test_lanes.grains.is_empty(){return false;}
 let mut k=std::mem::take(&mut u.test_lanes);
 let consumed=k.eat(u,mite,i);u.test_lanes=k;consumed
}
pub(crate) fn occupancy(u:&Universe,i:usize)->bool{
 u.test_lanes.enabled&&u.test_lanes.local(u,i).is_some()
}
pub(crate) fn audit(u:&Universe,n:&mut [[usize;3]]) {
 for g in u.test_lanes.grains.values(){n[g.id][0]+=1;}
}
#[cfg(test)]
mod guards;
