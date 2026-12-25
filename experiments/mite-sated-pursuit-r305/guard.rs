#[test]
fn r305_existing_hunger_threshold_controls_real_deliberate_mite_targets(){
 fn fixture(energy:u8,x:usize,active:bool,species:Species)->Scenario{
  let mut s=stem(true,true,false);r300_begin(&mut s.u);r301_begin(&mut s.u,"adequate");
  s.u.test_grains.r304_mature_priority=true;s.u.test_grains.r305_sated_pursuit=active;
  let i=s.idx(x,Y+1);crate::lifetime::arrive(&mut s.u,i,species);
  s.set_with(x,Y+1,species,energy,botany::pack(2,0));lifecycle::born(&mut s.u,i);
  s.u.temperatures.fill(18);s
 }
 // Actual full fauna pass with true old nearby food, real satiety and no
 // adjacent food; a new target skip is witnessed after old target search.
 let mut full=fixture(80,6,true,Species::Mite);let mut old=fixture(80,6,false,Species::Mite);
 assert_eq!(state(&full.u),state(&old.u));
 let mat=stock_plus_small(&full.u);
 crate::fauna::step(&mut full.u);crate::fauna::step(&mut old.u);
 assert_eq!(full.u.test_grains.r305_sated_count,1);
 assert_eq!(old.u.test_grains.r305_sated_count,0);
 let r=&full.u.test_grains.r305_sated_examples[0];
 assert_eq!(r["mite"]["species"],json!("Mite"));assert_eq!(r["mite"]["ra"],json!(80));
 assert_eq!(r["food"]["species"],json!("Plant"));
 assert_eq!(full.count(Species::Plant),old.count(Species::Plant));
 assert_eq!(full.count(Species::Mite),1);assert_eq!(old.count(Species::Mite),1);
 verify(&full,mat);verify(&old,mat);
 // Actual hungry Mite, no visible food, and other species remain exactly
 // the old complete physical/RNG/lineage state on the entire fauna pass.
 for (e,x,species) in [(79,6,Species::Mite),(80,8,Species::Mite),(80,6,Species::Predator)]{
  let mut a=fixture(e,x,false,species);let mut b=fixture(e,x,true,species);
  assert_eq!(state(&a.u),state(&b.u));let mat=stock_plus_small(&a.u);
  crate::fauna::step(&mut a.u);crate::fauna::step(&mut b.u);
  assert_eq!(state(&a.u),state(&b.u));assert_eq!(b.u.test_grains.r305_sated_count,0);
  verify(&a,mat);verify(&b,mat);
 }
}
