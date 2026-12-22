//! R72 test-only physical density variant. No new seed or resource is born.
use super::{Trial, Universe, Cell, Species, botany, lifecycle};
use crate::EMPTY_CELL;
use std::collections::{BTreeMap,BTreeSet};
use crate::lifecycle::Outcome;
type Slot=(usize,usize); // 4 horizontal lanes per coarse column, same simulation row.
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
struct Grain{ cell:Cell,temp:i16,stamp:u16,id:usize,adopted:u32 }
#[derive(Default)]
pub(crate) struct Bank{
 pub(crate) enabled:bool,
 grains:BTreeMap<Slot,Grain>,
 residue:BTreeMap<Slot,(Cell,i16)>,
 touched:BTreeSet<(usize,usize)>,
 moved:u64,
 seen_adoptions:usize,
 death:[u64;3],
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
  for g in self.residue.values(){
   let (u,v)=crate::mineral_ledger::modeled_units(g.0);w+=u;n+=v;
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
  let before=self.moved;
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
   if matches!(u.cells[dst].species,Species::Empty|Species::Fungus)&&!self.grains.contains_key(&q)&&!self.residue.contains_key(&q){
    self.grains.remove(&p).unwrap();
    assert!(self.grains.insert(q,g).is_none());
    self.moved+=1;
    if self.moves.len()<16384{self.moves.push((g.id,p,q));}
   }
  }
  // Exact distinct small owners sharing a coarse square; never count the
  // same stored pair on every persisted frame.
  if before==self.moved&&self.seen_adoptions==self.adopted.len(){return;}
  self.seen_adoptions=self.adopted.len();
  let mut band=BTreeMap::<usize,Vec<usize>>::new();
  for (&p,g) in &self.grains {
   let v=band.entry(Self::base(u,p)).or_default();
   for &old in v.iter() {
    if self.touched.len()<32768 {self.touched.insert((old.min(g.id),old.max(g.id)));}
   }
   v.push(g.id);
  }
 }
 fn visible_residue(&mut self,u:&mut Universe){
  let p:Vec<_>=self.residue.keys().copied().collect();
  for q in p {
   let i=Self::base(u,q);
   if u.cells[i].species!=Species::Empty||self.count(u,i)>0 {continue;}
   let (c,heat)=self.residue.remove(&q).unwrap();
   u.cells[i]=c;u.temperatures[i]=heat;u.birth[i]=0;u.marks.write(i);
  }
 }
 fn die_small(&mut self,u:&mut Universe,p:Slot,g:Grain,cause:Outcome,bin:usize){
  let i=Self::base(u,p);
  let r=&mut u.life_trial.as_mut().unwrap().records[g.id];
  assert_eq!(r.parts,[1,0,0]);assert!(r.finish.is_none());
  r.parts=[0;3];r.finish=Some((u.simulation_ticks,cause));r.endpoint=Some((i,g.cell,g.temp));
  let c=Cell{species:Species::Organic,ra:botany::pack(botany::water(g.cell.rb),botany::nutrient(g.cell.rb)+1),rb:0,clock:u.generation};
  assert!(self.residue.insert(p,(c,g.temp)).is_none());
  self.grains.remove(&p).unwrap();
  self.death[bin]+=1;
 }
 fn evaluate(&mut self,u:&mut Universe){
  let h=u.height as usize;
  let a:Vec<_>=self.grains.keys().copied().collect();
  for p in a{
   let Some(mut g)=self.grains.get(&p).copied() else{continue;};
   let i=Self::base(u,p);let y=i%h;
   // Thin bodies equilibrate with the real local air/cover on this
   // existing ecology phase. Hard hazard and normal old death still
   // apply with or without room to form an ordinary Plant.
   g.temp=u.temperatures[i];
   let neighbors=[i.checked_sub(h),if i+h<u.cells.len(){Some(i+h)}else{None},
     if y>0{Some(i-1)}else{None},if y+1<h{Some(i+1)}else{None}];
   let hazard=neighbors.iter().flatten().any(|&j|
        matches!(u.cells[j].species,Species::Fire|Species::Lava))||matches!(u.cells[i].species,Species::Fire|Species::Lava);
   let expired=!u.life_trial.as_ref().unwrap().no_expiry&&
      matches!(lifecycle::stage(Species::Seed,u.simulation_ticks,g.stamp),lifecycle::Stage::Expired);
   if hazard {self.die_small(u,p,g,Outcome::Hazard,0);continue;}
   if g.temp < -12||g.temp>55 {self.die_small(u,p,g,Outcome::Temperature,1);continue;}
   if expired {self.die_small(u,p,g,Outcome::Expired,2);continue;}
   self.grains.insert(p,g);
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
  self.visible_residue(u);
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
 if !u.test_lanes.enabled||u.test_lanes.grains.len()+u.test_lanes.residue.len()>=MAX||u.life_trial.is_none()||u.cells[dst].species!=Species::Seed{return;}
 let h=u.height as usize;
 assert_eq!(src+1,dst);assert_ne!(dst%h,0);
 let x=(dst/h)*4;let y=dst%h;let time=u.simulation_ticks;
 let k=&mut u.test_lanes;
 let shift=(3*(src%h)+src/h+(time&3) as usize)&3;
 let Some(p)=(0..4).map(|c|(x+((c+shift)&3),y)).find(|p|!k.grains.contains_key(p)&&!k.residue.contains_key(p)) else{return;};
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
 if !u.test_lanes.enabled||u.test_lanes.grains.is_empty()&&u.test_lanes.residue.is_empty(){return;}
 let mut k=std::mem::take(&mut u.test_lanes);k.evaluate(u);u.test_lanes=k;
}
pub(crate) fn regular_food(u:&mut Universe,mite:usize,i:usize)->bool{
 if !u.test_lanes.enabled||u.test_lanes.grains.is_empty(){return false;}
 let mut k=std::mem::take(&mut u.test_lanes);
 let consumed=k.eat(u,mite,i);u.test_lanes=k;consumed
}
pub(crate) fn occupancy(u:&Universe,i:usize)->bool{
 if !u.test_lanes.enabled{return false;}
 let h=u.height as usize;let x=(i/h)*4;let y=i%h;
 (0..4).any(|l|{let p=(x+l,y);u.test_lanes.grains.contains_key(&p)||u.test_lanes.residue.contains_key(&p)})
}
pub(crate) fn audit(u:&Universe,n:&mut [[usize;3]]) {
 for g in u.test_lanes.grains.values(){n[g.id][0]+=1;}
}
#[cfg(test)]
mod guards;

pub(crate) fn modeled(u:&Universe)->(u32,u32) {
 let a=u.ecology_stats();let (w,n)=u.test_lanes.balance();
 (a[25]+w,a[26]+n)
}
pub(crate) fn summary(u:&Universe)->serde_json::Value {
 let k=&u.test_lanes;
 serde_json::json!({"realAdoptions":k.adopted.len(),"actualMoves":k.moved,"distinctSharedPairs":k.touched.len(),
   "physicalGrains":k.grains.len(),"deadResidueSlots":k.residue.len(),
   "realRoots":k.roots.len(),"actualWholeMiteMeals":k.meals.len(),"death":k.death})
}
