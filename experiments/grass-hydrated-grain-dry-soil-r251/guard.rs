
#[test]
fn r251_only_a_real_singleton_uses_its_own_actual_water(){
 for mode in ["two","own"]{for cond in ["drybed","wetbed","unfunded","sterile","organic","cover","crowded","cold"]{
  let mut s=stem(true,true,false);let mo=s.idx(X,Y);let i=s.idx(SITE_X,SITE_Y);let j=i+1;let dst=(2*SITE_X,2*SITE_Y+1);
  s.u.cells[mo].ra=90;s.u.cells[mo].rb=botany::pack(2,0);r243_mode(&mut s.u,"two");r251_begin(&mut s.u,mode);assert!(offer(&mut s.u,mo,2,0,90));
  let now=s.u.simulation_ticks;s.u.restore_simulation_ticks(now+8);let wanted=u8::from(cond!="unfunded");
  let (&old,&g)=s.u.test_grains.grains.iter().find(|(_,v)|v.w==wanted).unwrap();s.u.test_grains.grains.remove(&old);assert!(s.u.test_grains.grains.insert(dst,g).is_none());
  let n=if cond=="sterile"{0}else{3};let w=u8::from(cond=="wetbed");
  s.set_with(SITE_X,SITE_Y+1,if cond=="organic"{Species::Organic}else{Species::Soil},n,w);
  if cond=="cover"{s.set(SITE_X,SITE_Y-1,Species::Wall);}if cond=="cold"{s.u.temperatures[j]=0;}
  if cond=="crowded"{let (&other,&v)=s.u.test_grains.grains.iter().find(|(_,v)|v.id!=g.id).unwrap();s.u.test_grains.grains.remove(&other);assert!(s.u.test_grains.grains.insert((dst.0+1,dst.1),v).is_none());}
  let base=stock_plus_small(&s.u);let rng=s.u.simulation_random_state();let mut ok=false;
  for _ in 0..64{let mut k=std::mem::take(&mut s.u.test_grains);ok=k.settle(&mut s.u,dst,g);s.u.test_grains=k;verify(&s,base);if ok{break;}}
  let endogenous=mode=="own"&&cond=="drybed";assert_eq!(ok,endogenous||cond=="wetbed");assert_eq!(s.u.test_grains.r251_seen.len(),usize::from(cond=="drybed"));assert_eq!(s.u.test_grains.r251_used.len(),usize::from(endogenous));
  if ok{let child=s.u.life_trial.as_ref().unwrap().positions[i].unwrap();assert_eq!(s.u.life_trial.as_ref().unwrap().records[child].parent,Some(g.id));assert_eq!((s.u.cells[j].ra,s.u.cells[j].rb),(n-1,0));assert_eq!((s.u.cells[i].ra,botany::water(s.u.cells[i].rb)),(19,1+w));}
  else{assert_eq!(rng,s.u.simulation_random_state());assert!(s.u.test_grains.grains.contains_key(&dst));}
 }}
 println!("R251 zero water remains zero on dry Soil: only W1 already in the sparse seed is in the actual child; normal W1 bed still pays old extra W, N is paid in both.");
}
