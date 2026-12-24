
pub(crate) fn r242_mode(u:&mut Universe,husk:bool){u.test_grains.r242_watch=true;u.test_grains.r242_husk=husk;}
pub(crate) fn r242_fallback(u:&Universe)->&[[u32;13]]{&u.test_grains.r242_whole}
pub(crate) fn r242_paid(u:&Universe)->&[[u32;9]]{&u.test_grains.r242_paid}
pub(crate) fn r242_whole(u:&mut Universe,i:usize,w:u8,n:u8,e:u8){
 if !u.test_grains.r242_watch{return;}
 let h=u.height as usize;let x=(i/h)*2;let y=(i%h)*2;let k=&u.test_grains;
 let t=u.life_trial.as_ref().unwrap();let id=t.positions[i].unwrap();let r=&t.records[id];let owner=r.parent.unwrap();
 assert_eq!((r.species,r.birth),(Species::Seed,u.simulation_ticks));assert_eq!(u.cells[i].species,Species::Seed);
 let slots=[(x,y),(x+1,y),(x,y+1),(x+1,y+1)];let mut mask=0u32;
 for (j,p) in slots.iter().enumerate(){if k.occupied(p){mask|=1<<j;}}
 let same=i%h+1<h&&u.cells[i+1].species==Species::Plant&&t.positions[i+1]==Some(owner);
 let row=[u.simulation_ticks,i as u32,id as u32,owner as u32,u32::from(w),u32::from(n),u32::from(e),
  u32::from(same),mask,(k.grains.len()+k.micro.len()) as u32,u32::from(t.records[owner].finish.is_none()),
  u32::from(botany::water(u.cells[i].rb)),u32::from(botany::nutrient(u.cells[i].rb))];
 u.test_grains.r242_whole.push(row);
}
