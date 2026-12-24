
#[test]
fn r247_defer_only_on_live_settling_vacancy(){
 for mode in ["litter","resting"] {for floor in [Species::Empty,Species::Fungus,Species::Wall,Species::Water] {
  let mut s=stem(true,true,false);let donor=s.idx(X,Y);let i=s.idx(SITE_X,SITE_Y);let j=i+1;let dest=(2*SITE_X,2*SITE_Y+1);
  s.u.cells[donor].ra=90;s.u.cells[donor].rb=botany::pack(2,0);r243_mode(&mut s.u,"two");r246_begin(&mut s.u,"litter");r247_begin(&mut s.u,mode);
  assert!(offer(&mut s.u,donor,2,0,90));let now=s.u.simulation_ticks;s.u.restore_simulation_ticks(now+8);
  let (&src,&g)=s.u.test_grains.grains.iter().find(|(_,g)|g.w==0).unwrap();s.u.test_grains.grains.remove(&src);assert!(s.u.test_grains.grains.insert(dest,g).is_none());
  s.set_with(SITE_X,SITE_Y+1,Species::Organic,botany::pack(3,4),27);
  // Scenario::set is a setup primitive. Register the actual external fungus in the old trial so the full audit includes it.
  s.set_with(SITE_X,SITE_Y+2,floor,if floor==Species::Fungus{45}else{0},0);
  if floor==Species::Fungus && s.u.life_trial.as_ref().unwrap().positions[j+1].is_none(){s.u.life_trial.as_mut().unwrap().register(j+1,Species::Fungus,s.u.simulation_ticks,None);lifecycle::born(&mut s.u,j+1);}
  let vacancy=matches!(floor,Species::Empty|Species::Fungus);let defer=vacancy&&mode=="resting";let rng=s.u.simulation_random_state();let before=s.u.cells[j];let resources=stock_plus_small(&s.u);let mut success=false;
  for _ in 0..64{let mut k=std::mem::take(&mut s.u.test_grains);let ok=k.settle(&mut s.u,dest,g);s.u.test_grains=k;verify(&s,resources);if ok{success=true;break;}if defer{break;}}
  assert_eq!(success,!defer);assert_eq!(s.u.test_grains.r247_contacts.len(),1);
  if defer{assert_eq!(rng,s.u.simulation_random_state());assert_eq!(before,s.u.cells[j]);assert!(s.u.test_grains.grains.contains_key(&dest));assert!(s.u.test_grains.r246_paid.is_empty());}
  else{assert_eq!(s.u.test_grains.r246_paid.len(),1);assert_eq!(s.u.test_grains.r247_beds[0][7],u32::from(vacancy));assert_eq!(s.u.cells[j].ra,botany::pack(2,3));}
 }}
 println!("R247 original litter and actual original settling targets Empty/Fungus; read-only waiting preserves the grain, litter budget and RNG");
}
