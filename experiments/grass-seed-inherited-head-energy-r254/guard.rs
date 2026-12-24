
#[test]
fn r254_finite_head_energy_is_measured_in_four_physical_grains_and_the_same_child(){
 for mode in ["flat","funded"]{for e in [75,76,77,78,79,80,81,84,95,100u8]{
  let mut s=stem(true,true,false);let mo=s.idx(X,Y);let i=s.idx(SITE_X,SITE_Y);let j=i+1;let dst=(2*SITE_X,2*SITE_Y+1);
  s.u.cells[mo].ra=e;s.u.cells[mo].rb=botany::pack(2,0);r243_mode(&mut s.u,"two");r251_begin(&mut s.u,"own");r252_begin(&mut s.u,"local");r254_begin(&mut s.u,mode);
  s.set_with(SITE_X,SITE_Y+1,Species::Soil,3,1);let base=stock_plus_small(&s.u);let rng=s.u.simulation_random_state();let t=s.u.simulation_ticks;
  let ok=offer(&mut s.u,mo,2,0,e);assert_eq!(ok,e>=76);verify(&s,base);assert_eq!(rng,s.u.simulation_random_state());
  if !ok{assert!(s.u.test_grains.r254_groups.is_empty());assert_eq!(s.u.cells[mo].ra,e);continue;}
  let (tick,px,owner,paid,ids,stored)=s.u.test_grains.r254_groups[0];assert_eq!((tick,px,paid),(t,mo,e));assert_eq!(s.u.test_grains.r254_groups.len(),1);
  assert_eq!(stored.iter().map(|&x|u16::from(x)).sum::<u16>(),if mode=="flat"{76}else{u16::from(e)});
  assert!(stored.iter().all(|&x|x>=19&&x<=25));assert!(*stored.iter().max().unwrap()-*stored.iter().min().unwrap()<=1);
  for k in 0..4{let found=s.u.test_grains.grains.values().find(|v|v.id==ids[k]).unwrap();assert_eq!(found.e,stored[k]);assert_eq!(found.owner,owner);}
  let (&old,&g)=s.u.test_grains.grains.iter().max_by_key(|(_,v)|v.e).unwrap();s.u.test_grains.grains.remove(&old);assert!(s.u.test_grains.grains.insert(dst,g).is_none());
  s.u.restore_simulation_ticks(t+8);let mut germ=false;
  for _ in 0..64{let mut k=std::mem::take(&mut s.u.test_grains);germ=k.settle(&mut s.u,dst,g);s.u.test_grains=k;verify(&s,base);if germ{break;}}
  assert!(germ);let kid=s.u.life_trial.as_ref().unwrap().positions[i].unwrap();assert_eq!(s.u.life_trial.as_ref().unwrap().records[kid].parent,Some(g.id));
  assert_eq!((s.u.cells[i].ra,botany::water(s.u.cells[i].rb),s.u.cells[j].ra,s.u.cells[j].rb),(g.e,g.w+1,2,0));
  assert_eq!(s.u.test_grains.r254_sprouts,vec![[(t+8) as u64,g.id as u64,kid as u64,g.e as u64,g.e as u64,i as u64]]);
 }}
}
