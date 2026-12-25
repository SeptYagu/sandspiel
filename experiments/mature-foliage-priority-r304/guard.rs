#[test]
fn r304_equivalent_mature_leaf_saves_whole_living_root_without_harming_consumer(){
 for (energy,original_w,original_n,other_w,other_n,other_energy,claim,expected) in [
  (79u8,1u8,0u8,1u8,1u8,72u8,false,true),
  (76,0,0,0,1,46,false,true),
  (75,1,0,1,1,72,false,false),
  (79,2,0,1,1,72,false,false),
  (79,1,1,1,1,72,false,false),
  (79,1,0,1,0,72,false,false),
  (79,1,0,1,1,45,false,false),
  (79,1,0,1,1,72,true,false)
 ]{
  let mut s=stem(true,true,false);let i=s.idx(X,Y);let root=i+1;let h=s.u.height as usize;
  r300_begin(&mut s.u);r301_begin(&mut s.u,"adequate");s.u.test_grains.r304_mature_priority=true;
  s.u.cells[root].ra=32;s.u.cells[root].rb=botany::pack(original_w,original_n);
  let mite=root+h;let(mx,my)=(mite/h,mite%h);
  crate::lifetime::arrive(&mut s.u,mite,Species::Mite);s.set_with(mx,my,Species::Mite,energy,botany::pack(1,0));lifecycle::born(&mut s.u,mite);
  let next=mite+h;let(nx,ny)=(next/h,next%h);
  crate::lifetime::arrive(&mut s.u,next,Species::Plant);s.set_with(nx,ny,Species::Plant,other_energy,botany::pack(other_w,other_n));lifecycle::born(&mut s.u,next);
  if claim{
   let top=next-1;crate::lifetime::arrive(&mut s.u,top,Species::Seed);s.set_with(nx,ny-1,Species::Seed,30,botany::pack(1,0));lifecycle::born(&mut s.u,top);
   // Existing real shared-bed route requires a real natural supporting bed.
   assert!(crate::shared_bed::try_park(&mut s.u,top));
  }
  let budget=stock_plus_small(&s.u);let before=s.u.cells[root];let other=s.u.cells[next];let rn=s.u.rng.position;let root_id=s.u.life_trial.as_ref().unwrap().positions[root];
  let mut ring=[None;8];ring[0]=Some(root);ring[1]=Some(next);
  assert_eq!(r304_mature_before(&mut s.u,mite,root,ring),expected);
  assert_eq!(s.u.cells[root],before);assert_eq!(s.u.life_trial.as_ref().unwrap().positions[root],root_id);assert_eq!(stock_plus_small(&s.u),budget);assert_eq!(s.u.rng.position,rn);
  if expected{
   assert_eq!(s.u.cells[mite].ra,100);assert_eq!(s.u.cells[next].ra,other.ra-(100-energy));assert_eq!(s.u.test_grains.r304_actual_mature.len(),1);
  }else{
   assert_eq!(s.u.cells[next],other);assert!(s.u.test_grains.r304_actual_mature.is_empty());
  }
 }
}
