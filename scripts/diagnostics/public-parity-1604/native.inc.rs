// Included only in isolated Actions inside shared_bed.rs, leaving shipped code unchanged.
#[cfg(test)]
mod actual_archive_parity {
use super::*;
use crate::lifetime::Trial;
fn grid(on:bool)->Universe{
 let mut u=Universe::new(5,7); u.seed_initial_simulation(115);
 for x in 0..5 {for y in 3..6 {u.cells[x*7+y]=Cell{species:Soil,ra:6,rb:5,clock:0};}u.cells[x*7+6]=Cell{species:Wall,ra:0,rb:0,clock:0};}
 u.cells[15]=Cell{species:Seed,ra:29,rb:50,clock:0};u.cells[16]=Cell{species:Plant,ra:57,rb:17,clock:0};
 u.temperatures.fill(18);u.birth[15]=1;u.birth[16]=1;u.test_shared_bed=on;
 Trial::start(&mut u,false);u
}
fn snapshot(u:&Universe)->serde_json::Value{
 let cells:Vec<u8>=u.cells[15..=17].iter().flat_map(|c|[c.species as u8,c.ra,c.rb,c.clock].to_vec()).collect();
 serde_json::json!({"t":u.simulation_ticks,"words":u.shared_bed_checkpoint(),"cells":cells,
 "births":u.birth[15..=17],"temps":u.temperatures[15..=17],"resources":u.ecology_stats()[25..=26]})
}
#[test]
fn explicit_rule_actual_archive_parity(){
 for on in [false,true]{
 let mut u=grid(on);assert_eq!(u.test_shared_bed,on);
 let t=u.life_trial.as_ref().unwrap();t.audit(&u);
 let seed=t.positions[15].unwrap();let host=t.positions[16].unwrap();assert_ne!(seed,host);
 assert!(t.records[seed].parent.is_none()&&t.records[host].parent.is_none());assert_eq!(t.records[seed].species,Seed);
 assert_eq!(t.records[host].species,Plant);
 let mut rows=vec![snapshot(&u)];let mut first=None;
 for i in 1..=256 {
  u.tick();let r=snapshot(&u);
  assert_eq!(r["resources"],rows[0]["resources"]);
  let t=u.life_trial.as_ref().unwrap();t.audit(&u);
  if !on {assert!(u.shared_bed.slots.is_empty());}
  if first.is_none()&&!u.shared_bed.slots.is_empty(){
   let q=u.shared_bed.slots[&16];assert_eq!(q.id,Some(seed));assert_eq!(q.cell.species,Seed);
   assert_eq!(t.positions[15],None);assert_eq!(t.positions[16],Some(host));assert!(t.records[seed].finish.is_none());
   let words=u.shared_bed_checkpoint();
   let mut other=Universe::new(5,7);other.cells.clone_from(&u.cells);other.birth.clone_from(&u.birth);other.temperatures.clone_from(&u.temperatures);
   assert!(other.restore_shared_bed_checkpoint(words.clone()));assert_eq!(other.shared_bed_checkpoint(),words);
   assert_eq!(other.shared_bed.slots[&16].id,None,"public save does not encode the native trial ID");
   first=Some(i);
  }
  rows.push(r);
 }
 if on {assert_eq!(first,Some(1));} else {assert_eq!(first,None);}
 let dir=std::env::var("PROOF").unwrap();
 std::fs::write(format!("{}/native-{}.json",dir,on),serde_json::to_vec(&serde_json::json!({"on":on,"seedId":seed,"hostId":host,"first":first,"rows":rows})).unwrap()).unwrap();
 }
}
}
