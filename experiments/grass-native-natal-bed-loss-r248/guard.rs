
#[test]
fn r248_actual_litter_motion_precedes_same_root_loss(){
 for (falls,side) in [(true,false),(true,true),(false,false)]{
  let mut s=stem(true,true,false);let donor=s.idx(X,Y);let i=s.idx(SITE_X,SITE_Y);let j=i+1;let dest=(2*SITE_X,2*SITE_Y+1);
  s.u.cells[donor].ra=90;s.u.cells[donor].rb=botany::pack(2,0);r243_mode(&mut s.u,"two");r246_begin(&mut s.u,"litter");r247_begin(&mut s.u,"resting");crate::lifetime::r248_bed::begin();
  assert!(offer(&mut s.u,donor,2,0,90));let now=s.u.simulation_ticks;s.u.restore_simulation_ticks(now+8);
  let (&src,&g)=s.u.test_grains.grains.iter().find(|(_,g)|g.w==0).unwrap();s.u.test_grains.grains.remove(&src);assert!(s.u.test_grains.grains.insert(dest,g).is_none());
  s.set_with(SITE_X,SITE_Y+1,Species::Organic,botany::pack(3,4),27);
  // A stable solid during genuine paid germination. Only this explicit fixture later removes the floor.
  s.set(SITE_X,SITE_Y+2,Species::Wall);if side{s.set_with(SITE_X-1,SITE_Y,Species::Soil,4,4);}
  let mut ok=false;for _ in 0..64{let mut k=std::mem::take(&mut s.u.test_grains);ok=k.settle(&mut s.u,dest,g);s.u.test_grains=k;if ok{break;}}assert!(ok);
  let id=s.u.life_trial.as_ref().unwrap().positions[i].unwrap();let birth=s.u.simulation_ticks;let stamp=s.u.birth[i];
  if falls{s.set(SITE_X,SITE_Y+2,Species::Empty);}let budget=stock_plus_small(&s.u);let rng=s.u.simulation_random_state();
  let cell=s.u.cells[j];crate::species::update_organic(cell,crate::SandApi{x:SITE_X as i32,y:SITE_Y as i32+1,universe:&mut s.u});
  assert_eq!(rng,s.u.simulation_random_state());assert_eq!(stock_plus_small(&s.u),budget);let v=crate::lifetime::r248_bed::snapshot();let f=v["falls"].as_array().unwrap();assert_eq!(f.len(),usize::from(falls));
  if falls{let a=f[0].as_array().unwrap();assert_eq!(a[1].as_u64(),Some(id as u64));assert_eq!(a[2].as_u64(),Some(g.id as u64));assert_eq!(a[3].as_u64(),Some(birth as u64));assert_eq!(a[8].as_u64(),Some(1));assert_eq!(a[9].as_u64(),Some(u64::from(side)));assert_eq!(a[10].as_u64(),Some(0));}
  botany::transport(&mut s.u);let v=crate::lifetime::r248_bed::snapshot();let d=v["detach"].as_array().unwrap();
  if falls&&!side {assert!(d.iter().any(|a|a[1].as_u64()==Some(id as u64)&&a[4].as_u64()==Some(i as u64)&&a[13].as_u64()==Some(stamp as u64)));assert_eq!(s.u.life_trial.as_ref().unwrap().records[id].finish,Some((birth,Outcome::Detached)));}
  else{assert!(!d.iter().any(|a|a[1].as_u64()==Some(id as u64)));assert_eq!(s.u.life_trial.as_ref().unwrap().positions[i],Some(id));}
  verify(&s,budget);
 }
 println!("R248 real funded birth, actual first support motion, real same-owner loss or side support; nonmoving floor unchanged");
}
