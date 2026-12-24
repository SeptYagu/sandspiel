
#[test]
fn r261_one_water_head_requires_four_native_terminal_energy_shares(){
 for mode in ["standard","share"] {for (w,n,e,damaged) in [(1u8,0u8,48u8,false),(1,0,49,false),(1,0,56,false),(1,0,75,false),(1,0,76,false),(1,0,100,false),(1,0,47,false),(0,0,80,false),(1,1,76,false),(1,0,56,true),(2,0,70,false),(2,0,76,false),(4,0,90,false)] {
  let mut s=stem(true,true,false);let i=s.idx(X,Y);let bottom=i+1;let owner=s.u.life_trial.as_ref().unwrap().positions[i].unwrap();
  if damaged {s.set(X,Y+1,Species::Empty);}
  s.u.cells[i].ra=e;s.u.cells[i].rb=botany::pack(w,n);r243_mode(&mut s.u,"two");r261_begin(&mut s.u,mode);
  let before=(s.u.life_trial.as_ref().unwrap().records.len(),s.u.rng.position,s.u.cells[i],s.u.cells[bottom]);
  let budget=stock_plus_small(&s.u);let ok=offer(&mut s.u,i,w,n,e);
  let special=mode=="share" && w==1 && n==0 && e>=48 && !damaged;let normal=w>=2 && n==0 && e>=76 && !damaged;
  assert_eq!(ok,special||normal,"{mode} W{w} N{n} E{e}, detached={damaged}");
  assert_eq!(s.u.test_grains.r261_groups.len(),usize::from(special));assert_eq!(before.1,s.u.rng.position);
  if !ok {assert_eq!(before.0,s.u.life_trial.as_ref().unwrap().records.len());assert_eq!((s.u.cells[i].species,s.u.cells[i].ra,s.u.cells[i].rb),(before.2.species,before.2.ra,before.2.rb));assert!(s.u.test_grains.grains.is_empty());continue;}
  verify(&s,budget);let k=&s.u.test_grains;assert_eq!(k.grains.len(),4);let totalw:u16=k.grains.values().map(|g|u16::from(g.w)).sum();assert_eq!(totalw,u16::from(w.min(4)));
  for v in k.grains.values(){assert_eq!(v.owner,owner);assert_eq!(s.u.life_trial.as_ref().unwrap().records[v.id].parent,Some(owner));assert!(v.e>=12);}
  let es:u16=k.grains.values().map(|g|u16::from(g.e)).sum();assert_eq!(es,if special{u16::from(e)}else{76});
  if special{assert_eq!(k.grains.values().filter(|g|g.w>0).count(),1);let row=&k.r261_groups[0];assert_eq!((row.0 as usize,row.1,row.2,row.3),(s.u.simulation_ticks as usize,i,owner,e));assert_eq!(row.4,k.born[0].4);for j in 0..4{let v=k.grains.values().find(|v|v.id==row.4[j]).unwrap();assert_eq!((v.w,v.e),(row.5[j],row.6[j]));}}
 }}
}
