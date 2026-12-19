
// Observation only. Enabled for the measured universe; hidden observational twin stays silent.
use serde_json::{json,Value as JV};
thread_local! {
 static FIRST:RefCell<Option<JV>>=RefCell::new(None);
 static MOVES:RefCell<BTreeMap<usize, Vec<(u32,usize,usize,i32)>>> =RefCell::new(BTreeMap::new());
 static MCOUNT:std::cell::Cell<u64>=const{std::cell::Cell::new(0)};
}
pub fn site_event(u:&Universe,i:usize,dx:i32){
 if !OBS.with(|o|o.borrow().on){return;}
 FIRST.with(|f|{let mut f=f.borrow_mut(); if f.is_none(){
  let mut digest=0xcbf29ce484222325u64;let mut add=|b:u8|{digest=(digest^b as u64).wrapping_mul(0x100000001b3);};
  for (j,c) in u.cells.iter().enumerate(){for b in [c.species as u8,c.ra,c.rb,c.clock]{add(b);}
   for b in u.temperatures[j].to_le_bytes(){add(b);}for b in u.birth[j].to_le_bytes(){add(b);}}
  *f=Some(json!({"tick":u.simulation_ticks,"i":i,"dx":dx,"rng":u.simulation_random_state(),"seed_id":pid(u,i),
   "birthstamp":u.birth[i],"board_digest":format!("{:016x}",digest),"shared":u.shared_bed_checkpoint(),"weather":u.weather_checkpoint()}));}});
 if u.test_n2_shed{
  MCOUNT.with(|x|x.set(x.get()+1));let id=pid(u,i); if eligible_id(u,id){
    MOVES.with(|v|{v.borrow_mut().entry(id.unwrap()).or_default().push((u.simulation_ticks,i/(u.height as usize),i%(u.height as usize),dx));});
  }
 }
}
pub fn move_data()->JV{json!({"first_legal_before_move":FIRST.with(|f|f.borrow().clone()),"all_moves":MCOUNT.with(|v|v.get()),
 "focal_moves":MOVES.with(|v|serde_json::to_value(&*v.borrow()).unwrap())})}
