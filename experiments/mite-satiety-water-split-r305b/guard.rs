#[test]
fn r305b_actual_sated_water_state_splits_old_food_and_real_water_choice(){
    fn fixture(w:u8,bucket:u8)->Scenario{
        let mut s=stem(true,true,false);r300_begin(&mut s.u);r301_begin(&mut s.u,"adequate");
        s.u.test_grains.r304_mature_priority=true;s.u.test_grains.r305_sated_pursuit=true;s.u.test_grains.r305b_bucket=bucket;
        // A real food target at x3, an actual exposed pool at x8 (not
        // adjacent), and no water in directly reachable soil.
        for c in &mut s.u.cells{if c.species==Species::Soil{c.rb=0;}}
        s.set(8,Y+1,Species::Water);
        let i=s.idx(6,Y+1);crate::lifetime::arrive(&mut s.u,i,Species::Mite);s.set_with(6,Y+1,Species::Mite,80,botany::pack(w,0));lifecycle::born(&mut s.u,i);
        s.u.temperatures.fill(18);s
    }
    for (w,bucket,expect,water) in [(0,1,1,1),(0,2,0,0),(2,1,0,0),(2,2,1,0)]{
      let mut s=fixture(w,bucket);let budget=stock_plus_small(&s.u);
      crate::fauna::step(&mut s.u);
      assert_eq!(s.u.test_grains.r305_sated_count,expect);
      assert_eq!(s.u.test_grains.r305b_water_targets,water);
      assert_eq!(s.u.test_grains.r305b_wander_targets,expect-water);
      verify(&s,budget);assert_eq!(s.count(Species::Mite),1);
    }
}
