// Count the actual destination already chosen by the existing physical
// fallback after an actual saturated food target was suppressed. No extra
// search, RNG, movement, meal or resource mutation is introduced.
pub(crate) fn r305b_target_after(u:&mut Universe,i:usize,target:Option<(i32,i32)>){
    let a=u.cells[i];assert_eq!(a.species,Species::Mite);assert!(a.ra>79);
    match target{
        Some((x,y))=>{
            assert_eq!(a.rb&15,0);
            assert!(x>=0&&y>=0&&x<u.width&&y<u.height);
            let j=u.get_index(x,y);assert_eq!(u.cells[j].species,Species::Water);
            let h=u.height as usize;let d=(i/h).abs_diff(j/h)+(i%h).abs_diff(j%h);
            assert!((1..=4).contains(&d));
            u.test_grains.r305b_water_targets+=1;
        }
        None=>u.test_grains.r305b_wander_targets+=1,
    }
}
pub(crate) fn r305b_report(u:&Universe)->serde_json::Value {
    let k=&u.test_grains;
    assert_eq!(k.r305b_water_targets+k.r305b_wander_targets,k.r305_sated_count);
    serde_json::json!({"arm":k.r305b_bucket,"actualReachableWaterTarget":k.r305b_water_targets,
                      "actualUntargetedWanderFallback":k.r305b_wander_targets})
}
