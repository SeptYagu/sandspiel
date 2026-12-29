//! Optional physical vegetative topology, independent of life observer, identity IDs,
//! age stamps or RNG. Direct vertical marks are restored only by an explicit real
//! atomic host roundtrip; graph edges are never reconstructed from proximity.
use crate::{Cell,Species,Universe};
const DOWN:u8=1;const RIGHT:u8=2;const DIRECT:u8=4;
#[derive(Debug,Clone,PartialEq,Eq)]
struct Projection {host:usize,kind:u8,saved:[bool;2],neighbor_changed:[bool;2]}
#[derive(Debug,Clone,PartialEq,Eq)]
pub(crate) struct Links{
 h:usize, flags:Vec<u8>, tx:Option<Projection>,
 pub(crate) inserted:u64,pub(crate) invalidated:u64,pub(crate) projection_count:u64,pub(crate) direct_restored:u64,
}
impl Links {
 pub(crate) fn new(w:usize,h:usize)->Self{assert!(w>0&&h>0);Self{h,flags:vec![0;w*h],tx:None,inserted:0,invalidated:0,projection_count:0,direct_restored:0}}
 pub(crate) fn reset(&mut self){self.flags.fill(0);self.tx=None;self.inserted=0;self.invalidated=0;self.projection_count=0;self.direct_restored=0;}
 fn below(&self,i:usize)->Option<usize>{(i<self.flags.len()&&i%self.h+1<self.h).then(||i+1)}
 fn above(&self,i:usize)->Option<usize>{(i<self.flags.len()&&i%self.h>0).then(||i-1)}
 fn left(&self,i:usize)->Option<usize>{i.checked_sub(self.h).filter(|&j|j<self.flags.len())}
 fn right(&self,i:usize)->Option<usize>{i.checked_add(self.h).filter(|&j|j<self.flags.len())}
 fn clear_at(&mut self,i:usize,mask:u8){let v=self.flags[i]&mask;self.invalidated+=u64::from(v&DOWN!=0)+u64::from(v&RIGHT!=0);self.flags[i]&=!mask;}
 pub(crate) fn invalidate(&mut self,i:usize){
  assert!(i<self.flags.len());
  if let Some(tx)=&mut self.tx{if i!=tx.host{
   if tx.host%self.h>0&&i==tx.host-1{tx.neighbor_changed[0]=true;}
   if tx.host%self.h+1<self.h&&i==tx.host+1{tx.neighbor_changed[1]=true;}
  }}
  self.clear_at(i,DOWN|RIGHT|DIRECT);
  if let Some(j)=self.above(i){self.clear_at(j,DOWN|DIRECT);}
  if let Some(j)=self.left(i){self.clear_at(j,RIGHT);}
 }
 fn edge_key(&self,a:usize,b:usize)->Option<(usize,u8)> {
  if a>=self.flags.len()||b>=self.flags.len(){return None;}let(i,j)=(a.min(b),a.max(b));
  if self.below(i)==Some(j){Some((i,DOWN))}
  else if self.right(i)==Some(j){Some((i,RIGHT))}else{None}
 }
 fn has(&self,a:usize,b:usize)->bool{self.edge_key(a,b).is_some_and(|(i,bit)|self.flags[i]&bit!=0)}
 // A true recorded vegetative edge or the same atomically restored direct
 // mark is proof for this one vertical transfer. No proximity inference.
 #[cfg(feature="grass-unlinked-root-last-mineral")]
 pub(crate) fn proven_vertical_reserve_edge(&self,upper:usize,lower:usize)->bool{
  self.below(upper)==Some(lower)&&(self.has(upper,lower)||self.direct(upper))
 }
 pub(crate) fn grown(&mut self,source:usize,child:usize){
  let(i,bit)=self.edge_key(source,child).expect("actual cardinal plant growth");
  self.invalidate(child);
  if self.flags[i]&bit==0{self.flags[i]|=bit;self.inserted+=1;}
  if source==child+1&&source/self.h==child/self.h{self.flags[child]|=DIRECT;}
 }
 pub(crate) fn direct(&self,i:usize)->bool{self.flags.get(i).is_some_and(|v|v&DIRECT!=0)}
 pub(crate) fn graph_path(&self,head:usize)->Option<(u8,[usize;4])>{
  let below=self.below(head)?;
  if self.has(head,below){return Some((1,[head,below,head,below]));}
  for (kind,side) in [(2,self.left(head)),(3,self.right(head))]{
   if let Some(j)=side{if let Some(k)=self.below(j){if self.has(head,j)&&self.has(j,k)&&self.has(k,below){return Some((kind,[head,j,k,below]));}}}
  }
  None
 }
 pub(crate) fn begin_projection(&mut self,host:usize,kind:u8){
  assert!(host<self.flags.len()&&self.tx.is_none());
  let saved=[self.above(host).is_some_and(|j|self.direct(j)),self.below(host).is_some()&&self.direct(host)];
  self.tx=Some(Projection{host,kind,saved,neighbor_changed:[false;2]});self.projection_count+=1;
 }
 pub(crate) fn end_projection(&mut self,host:usize,kind:u8,cells:&[Cell]){
  let tx=self.tx.take().expect("actual atomic host projection begin");assert_eq!((tx.host,tx.kind),(host,kind));assert_eq!(cells.len(),self.flags.len());
  let heads=[self.above(host),self.below(host).map(|_|host)];
  for j in 0..2{if tx.saved[j]&&!tx.neighbor_changed[j]{
   let h=heads[j].expect("actual saved direct mark");if cells[h].species==Species::Plant&&cells[h+1].species==Species::Plant {
    self.flags[h]|=DIRECT;self.direct_restored+=1;
   }
  }}
 }
 // Stable, sparse physical graph checkpoint. Old worlds have no such field;
 // they start with Links::new, never infer relationships from proximity.
 // Header: format, width, height, row count, four exact u64 event counters.
 // Body: strictly ordered index and nonzero physical flag mask.
 #[cfg(any(test,feature="physical-quarter-bank-runtime"))]
 pub(crate) fn checkpoint(&self,cells:&[Cell])->Option<Vec<u32>>{
  const FORMAT:u32=0x504c3101;const HEADER:usize=12;
  if self.tx.is_some()||self.h==0||cells.len()!=self.flags.len()||self.flags.len()%self.h!=0||self.flags.is_empty(){return None;}
  let n=self.flags.len();let w=n/self.h;
  if n>u32::MAX as usize||w>u32::MAX as usize||self.h>u32::MAX as usize{return None;}
  let mut body=Vec::new();let mut edges=0u64;
  for(i,&mask)in self.flags.iter().enumerate(){
   if mask==0{continue;}
   if mask&!(DOWN|RIGHT|DIRECT)!=0||cells[i].species!=Species::Plant{return None;}
   if mask&(DOWN|DIRECT)!=0{
    let j=self.below(i)?;if cells[j].species!=Species::Plant{return None;}
   }
   if mask&RIGHT!=0{
    let j=self.right(i)?;if cells[j].species!=Species::Plant{return None;}
   }
   edges+=u64::from(mask&DOWN!=0)+u64::from(mask&RIGHT!=0);
   body.extend_from_slice(&[i as u32,u32::from(mask)]);
  }
  if self.inserted.checked_sub(self.invalidated)?!=edges||self.direct_restored>self.projection_count.saturating_mul(2){return None;}
  let rows=body.len()/2;if rows>u32::MAX as usize{return None;}
  let mut words=Vec::with_capacity(HEADER.checked_add(body.len())?);
  words.extend_from_slice(&[FORMAT,w as u32,self.h as u32,rows as u32]);
  for v in [self.inserted,self.invalidated,self.projection_count,self.direct_restored].iter().copied(){words.extend_from_slice(&[v as u32,(v>>32)as u32]);}
  words.extend(body);
  Some(words)
 }
 #[cfg(any(test,feature="physical-quarter-bank-runtime"))]
 pub(crate) fn decode_checkpoint(words:&[u32],w:usize,h:usize,cells:&[Cell])->Option<Self>{
  const FORMAT:u32=0x504c3101;const HEADER:usize=12;
  let n=w.checked_mul(h)?;
  if w==0||h==0||n!=cells.len()||n>u32::MAX as usize||words.len()<HEADER{return None;}
  if words[0]!=FORMAT||words[1]!=w as u32||words[2]!=h as u32{return None;}
  let rows=words[3]as usize;
  if rows>n||words.len()!=HEADER.checked_add(rows.checked_mul(2)?)?{return None;}
  let mut out=Self::new(w,h);
  let counter=|i:usize|u64::from(words[i])|(u64::from(words[i+1])<<32);
  out.inserted=counter(4);out.invalidated=counter(6);out.projection_count=counter(8);out.direct_restored=counter(10);
  let mut last=None;
  for row in words[HEADER..].chunks_exact(2){
   let i=row[0]as usize;let mask=row[1];
   if i>=n||last.is_some_and(|j|j>=i)||mask==0||mask&!u32::from(DOWN|RIGHT|DIRECT)!=0{return None;}
   last=Some(i);out.flags[i]=mask as u8;
  }
  // Revalidate physical endpoints, exact counters and canonical order;
  // a direct-only atomic-restored link is intentionally not a graph edge.
  (out.checkpoint(cells)?.as_slice()==words).then_some(out)
 }
 #[cfg(test)]
 pub(crate) fn rows(&self)->(Vec<usize>,Vec<(usize,usize)>){
  assert!(self.tx.is_none());let mut hs=Vec::new();let mut es=Vec::new();
  for(i,&f)in self.flags.iter().enumerate(){
   assert_eq!(f&!(DOWN|RIGHT|DIRECT),0);
   if f&DIRECT!=0{assert!(self.below(i).is_some());hs.push(i);}
   if f&DOWN!=0{es.push((i,self.below(i).unwrap()));}
   if f&RIGHT!=0{es.push((i,self.right(i).unwrap()));}
  }es.sort_unstable();(hs,es)
 }
}
#[cfg(test)]
pub(crate) fn audit(u:&Universe)->serde_json::Value{
 use sha2::{Digest,Sha256};
 let(h,e)=u.plant_links.rows();let mut false_links=0;
 if let Some(t)=&u.life_trial{
  let(a,b)=t.r377_link_oracle_rows();assert_eq!(h,a,"direct operation mark mismatch");assert_eq!(e,b,"actual vegetative graph mismatch");
  for (i,j) in e.iter().copied().chain(h.iter().copied().map(|i|(i,i+1))){
   if u.cells[i].species!=Species::Plant||u.cells[j].species!=Species::Plant||t.positions[i].is_none()||t.positions[i]!=t.positions[j]{false_links+=1;}
  }
  assert_eq!(false_links,0);
  for i in 0..u.cells.len(){assert_eq!(u.plant_links.graph_path(i),t.r377_graph_path(i));}
 }else{
  for &(i,j)in &e{assert_eq!((u.cells[i].species,u.cells[j].species),(Species::Plant,Species::Plant));}
  for i in &h{assert_eq!((u.cells[*i].species,u.cells[*i+1].species),(Species::Plant,Species::Plant));}
 }
 let digest=format!("{:x}",Sha256::digest(&u.plant_links.flags));
 serde_json::json!({"physicalLinkSHA":digest,"actualDirectMarks":h.len(),"actualGraphEdges":e.len(),"actualInsertedEdges":u.plant_links.inserted,"actualInvalidatedEdges":u.plant_links.invalidated,"actualAtomicProjections":u.plant_links.projection_count,"actualDirectRestorations":u.plant_links.direct_restored,"independentOwnerOracleFalseEdges":false_links})
}

#[cfg(test)]
#[test]
fn actual_plant_links02_growth_replacement_and_atomic_real_host(){
 use crate::{scenarios::Scenario,lifetime::Trial,lifecycle,botany,Species,EMPTY_CELL};
 use Species::*;
 let(mut actual_growth,mut actual_restored,mut actual_independent)=(0usize,0usize,0usize);
 fn oracle(u:&mut Universe){let h=u.height as usize;let t=u.life_trial.as_mut().unwrap();t.r373_enable_direct_vertical_proof(h);t.r376_enable_atomic_host_restore();t.r377_enable_operation_graph();}
 for seed in 1..=32u32{
  let mut s=Scenario::new(9,9);s.u.seed_initial_simulation(seed);
  let (x,y)=(4usize,4usize);let i=s.idx(x,y);let head=i-1;let independent=s.idx(x+1,y);
  s.set_with(x,y,Plant,88,botany::pack(3,3));
  s.set_with(x+1,y,Plant,52,botany::pack(1,0));
  s.set_with(x,y+1,Soil,4,4);s.set_with(x,y-1,Seed,26,botany::pack(1,1));s.u.temperatures.fill(18);
  Trial::start(&mut s.u,false);lifecycle::born(&mut s.u,i);lifecycle::born(&mut s.u,independent);lifecycle::born(&mut s.u,head);oracle(&mut s.u);
  assert!(!s.u.plant_links.has(i,independent));let t=s.u.life_trial.as_ref().unwrap();assert_ne!(t.positions[i],t.positions[independent]);assert_eq!(s.u.birth[i],s.u.birth[independent]);actual_independent+=1;
  let stock=s.u.ecology_stats()[25..=26].to_vec();
  assert!(crate::shared_bed::try_park(&mut s.u,head));assert_eq!(s.u.cells[head],EMPTY_CELL);assert!(s.u.shared_bed.has_claim(i));assert_eq!(&s.u.ecology_stats()[25..=26],&stock[..]);audit(&s.u);
  // Real soil cover is deliberately put into this isolated fixture after
  // parking. New material is accounted in the next actual ledger, not hidden.
  s.set_with(x,y-1,Soil,2,2);let after_cover=s.u.ecology_stats()[25..=26].to_vec();
  let(mut a,mut n,mut e)=(3,3,88);assert!(crate::sprout::extend(&mut s.u,i,y,&mut a,&mut n,&mut e));s.u.cells[i].ra=e;s.u.cells[i].rb=botany::pack(a,n);
  assert_eq!(&s.u.ecology_stats()[25..=26],&after_cover[..]);assert!(s.u.plant_links.direct(head)&&s.u.plant_links.graph_path(head).is_some());audit(&s.u);actual_growth+=1;
  // A genuinely lethal projected seed causes the actual original atomic
  // shared-bed visit to restore the same real host; direct mark retained
  // but independent graph edges intentionally removed.
  s.u.temperatures[i]=-13;crate::shared_bed::step(&mut s.u);
  assert_eq!(&s.u.ecology_stats()[25..=26],&after_cover[..]);assert!(s.u.plant_links.direct(head));assert!(s.u.plant_links.graph_path(head).is_none());assert!(s.u.plant_links.direct_restored>0);
  audit(&s.u);s.u.life_trial.as_ref().unwrap().audit(&s.u);actual_restored+=1;
  // Actual brush replacement removes evidence even when a new Plant has
  // the same coarse age and immediately occupies the same coordinate.
  s.u.paint(x as i32,(y-1)as i32,1,Empty);assert!(!s.u.plant_links.direct(head));audit(&s.u);
  s.u.paint(x as i32,(y-1)as i32,1,Plant);assert!(!s.u.plant_links.direct(head)&&s.u.plant_links.graph_path(head).is_none());audit(&s.u);
  s.u.life_trial.as_ref().unwrap().audit(&s.u);
 }
 assert_eq!((actual_growth,actual_restored,actual_independent),(32,32,32));
 // Separate finite topology check: constructive 2x2 three-edge path,
 // wrong seam/border, and invalidation of one actual recorded edge.
 let mut l=Links::new(5,5);l.grown(13,8);l.grown(8,7);l.grown(7,12);
 assert_eq!(l.graph_path(12),Some((2,[12,7,8,13])));assert!(!l.direct(12));l.invalidate(8);assert_eq!(l.graph_path(12),None);
 assert!(l.edge_key(9,10).is_none());l.reset();assert_eq!(l.rows(),(vec![],vec![]));
 println!("ACTUAL_PLANT_LINKS02 actual_paid_shoots=32 actual_atomic_restorations=32 independent_same_age_rejections=32 topology_negative=true");
}


#[cfg(test)]
#[test]
fn actual_operation_link_checkpoint_real_growth_projection_and_old_empty(){
 use crate::{scenarios::Scenario,lifecycle,botany,Species,EMPTY_CELL};use Species::*;
 let mut actual=0u32;
 for seed in 1..=32u32{
  let mut s=Scenario::new(9,9);s.u.seed_initial_simulation(seed);let(x,y)=(4usize,4usize);let host=s.idx(x,y);let head=host-1;
  s.set_with(x,y,Plant,88,botany::pack(3,3));s.set_with(x,y+1,Soil,4,4);s.set_with(x,y-1,Seed,26,botany::pack(1,1));s.u.temperatures.fill(18);
  assert!(s.u.life_trial.is_none());
  lifecycle::born(&mut s.u,host);lifecycle::born(&mut s.u,head);
  assert!(crate::shared_bed::try_park(&mut s.u,head));assert_eq!(s.u.cells[head],EMPTY_CELL);
  // Isolated actual physical fixture: separately accounted real cover is placed before shoot growth.
  s.set_with(x,y-1,Soil,2,2);let stock=s.u.ecology_stats()[25..=26].to_vec();
  let(mut a,mut n,mut e)=(3,3,88);assert!(crate::sprout::extend(&mut s.u,host,y,&mut a,&mut n,&mut e));s.u.cells[host].ra=e;s.u.cells[host].rb=botany::pack(a,n);
  assert_eq!(&s.u.ecology_stats()[25..=26],&stock[..]);assert!(s.u.plant_links.direct(head)&&s.u.plant_links.graph_path(head).is_some());
  let physical=s.u.plant_links.checkpoint(&s.u.cells).unwrap();
  assert_eq!(Links::decode_checkpoint(&physical,9,9,&s.u.cells),Some(s.u.plant_links.clone()));
  // Real atomic shared-bed projection restores direct operation evidence but not graph edges.
  s.u.temperatures[host]=-13;crate::shared_bed::step(&mut s.u);
  assert_eq!(&s.u.ecology_stats()[25..=26],&stock[..]);
  assert!(s.u.plant_links.direct(head)&&s.u.plant_links.graph_path(head).is_none());
  let saved=s.u.plant_links.checkpoint(&s.u.cells).unwrap();assert!(saved.len()>12);
  let before=s.u.plant_links.clone();
  assert_eq!(Links::decode_checkpoint(&saved,9,9,&s.u.cells),Some(before.clone()));
  let mut bad=saved.clone();bad[0]=0;assert!(Links::decode_checkpoint(&bad,9,9,&s.u.cells).is_none());
  let mut bad=saved.clone();bad[12]=81;assert!(Links::decode_checkpoint(&bad,9,9,&s.u.cells).is_none());
  let mut bad=saved.clone();bad[13]=8;assert!(Links::decode_checkpoint(&bad,9,9,&s.u.cells).is_none());
  let mut bad=saved.clone();bad[4]=bad[4].wrapping_add(1);assert!(Links::decode_checkpoint(&bad,9,9,&s.u.cells).is_none());
  assert!(Links::decode_checkpoint(&saved[..saved.len()-1],9,9,&s.u.cells).is_none());
  let mut badcells=s.u.cells.clone();badcells[head]=EMPTY_CELL;assert!(Links::decode_checkpoint(&saved,9,9,&badcells).is_none());
  assert_eq!(s.u.plant_links,before);
  // Missing old-format graph cannot infer a relationship even for actual adjacent Plant cells.
  let old=Links::new(9,9);assert!(!old.direct(head)&&old.graph_path(head).is_none());
  let empty=old.checkpoint(&s.u.cells).unwrap();assert_eq!(Links::decode_checkpoint(&empty,9,9,&s.u.cells),Some(old));
  actual+=1;
 }
 assert_eq!(actual,32);
 println!("ACTUAL_PLANT_LINK_SAVE_CODEC cases=32 paid_growth_atomic_roundtrip=true malformed_rejected=true old_missing_empty_no_inference=true");
}
