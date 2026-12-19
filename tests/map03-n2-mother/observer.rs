
use std::io::{BufWriter,Write};
use std::fs::File;
// Metadata only. No state/RNG write to the world.
thread_local!{
 static LOG:RefCell<Option<BufWriter<File>>>=RefCell::new(None);
 static OLDHOST:std::cell::Cell<Option<(usize,usize,crate::Cell)>>=const{std::cell::Cell::new(None)};
 static PAIR:std::cell::Cell<bool>=const{std::cell::Cell::new(false)};
 static FIRST_OP:std::cell::Cell<Option<(u32,usize,i32,u64,u64,bool)>>=const{std::cell::Cell::new(None)};
}
fn active()->bool{OBS.with(|o|o.borrow().on)}
fn bk(u:&Universe,id:Option<usize>)->Option<usize>{
 let rec=u.life_trial.as_ref()?.records.get(id?)?;
 if rec.species!=Plant{return None;}let parent=rec.parent?;
 OBS.with(|o|o.borrow().initial.iter().position(|&f|f==parent))
}
fn eventlog(r:[i64;14]){LOG.with(|v|{let mut v=v.borrow_mut();let w=v.get_or_insert_with(||BufWriter::with_capacity(256*1024,File::create("timeline.tsv").unwrap()));
 writeln!(w,"{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}",r[0],r[1],r[2],r[3],r[4],r[5],r[6],r[7],r[8],r[9],r[10],r[11],r[12],r[13]).unwrap();});}
pub fn flush_events(){LOG.with(|v|{if let Some(f)=v.borrow_mut().as_mut(){f.flush().unwrap();}});}
pub fn arm_pair(){PAIR.with(|c|c.set(true));}
pub fn popop()->Option<(u32,usize,i32,u64,u64,bool)>{FIRST_OP.with(|f|f.take())}
pub fn op(u:&Universe,i:usize,dx:i32,pre:u64,moved:bool){
 assert_eq!(u.rng.position,pre,"shed/stay dispatch must not draw");
 if PAIR.with(|c|c.get()){FIRST_OP.with(|f|if f.get().is_none(){f.set(Some((u.simulation_ticks,i,dx,pre,u.rng.position,moved)));});}
 if active()&&moved{eventlog([3,u.simulation_ticks as i64,i as i64,dx as i64,0,0,0,0,0,0,0,0,0,0]);}
}
pub fn maternal_eval(u:&Universe,i:usize,light:u8,cost:u8,post:u8,water:u8,mineral:u8){
 if !active(){return;}let Some(k)=bk(u,pid(u,i))else{return;};
 let c=u.cells[i];let h=u.height as usize;let t=u.temperatures[i];
 let pore=botany::grass_root_water(u,i/h,i%h);
 eventlog([0,u.simulation_ticks as i64,k as i64,i as i64,c.ra as i64,cost as i64,post as i64,
   botany::water(c.rb) as i64,water as i64,mineral as i64,light as i64,t as i64,pore as i64,
   u.life_trial.as_ref().unwrap().records[pid(u,i).unwrap()].parts[0] as i64]);
}
pub fn root_take(u:&Universe,i:usize,j:usize,kind:i64){
 if !active(){return;}let Some(k)=bk(u,pid(u,i))else{return;};
 eventlog([1,u.simulation_ticks as i64,k as i64,i as i64,j as i64,kind,u.cells[j].rb as i64,u.cells[j].ra as i64,0,0,0,0,0,0]);
}
pub fn capture_host(u:&Universe,k:usize){if active(){if let Some(id)=pid(u,k){OLDHOST.with(|s|s.set(Some((k,id,u.cells[k]))));}}}
pub fn clear_host(){OLDHOST.with(|s|s.set(None));}
fn neighbor(i:usize,h:usize,len:usize)->[Option<usize>;4]{
 [if i%h+1<h{Some(i+1)}else{None},i.checked_sub(h),(i+h<len).then(||i+h),if i%h>0{Some(i-1)}else{None}]
}
pub fn draw(u:&Universe,i:usize,j:usize,dw:u8,dn:u8,soil:bool){
 if !active(){return;}let h=u.height as usize;let len=u.cells.len();let host=OLDHOST.with(|s|s.get());
 let mut direct=0i64;let mut one=0i64;let mut hostmask=0i64;
 let old=|k:usize|->Option<(usize,crate::Cell)>{if let Some((q,id,c))=host {if q==k{return Some((id,c));}}
    pid(u,k).map(|v|(v,u.cells[k]))};
 if let Some((_,id,_))=host{if let Some(k)=bk(u,Some(id)){hostmask|=1<<k;}}
 // Direct/one-hop are same-snapshot physically accessible water only; not proof it will be taken later.
 if soil&&u.temperatures[j]>0&&u.cells[j].rb>0&&dw>0{
   for k in neighbor(j,h,len).iter().flatten().copied(){
     if let Some((id,c))=old(k){if c.species==Plant&&botany::water(c.rb)<botany::MAX_WATER{if let Some(b)=bk(u,Some(id)){direct|=1<<b;}}}
     if u.cells[k].species!=Soil||u.temperatures[k]<=0||u.cells[k].rb!=0||!neighbor(k,h,len)[..3].contains(&Some(j)){continue;}
     for q in neighbor(k,h,len).iter().flatten().copied(){
       if let Some((id,c))=old(q){if c.species==Plant&&botany::water(c.rb)<=1{if let Some(b)=bk(u,Some(id)){one|=1<<b;}}}
     }
   }
 }
 let (w,m)=if soil{(u.cells[j].rb,u.cells[j].ra)}else{(botany::water(u.cells[j].ra),botany::nutrient(u.cells[j].ra))};
 eventlog([2,u.simulation_ticks as i64,i as i64,j as i64,dw as i64,dn as i64,shared() as i64,hostmask,direct,one,w as i64,m as i64,soil as i64,0]);
}
