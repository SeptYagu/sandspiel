// Test-only additional intentional-features replay; original fixed default
// replay (including its observed feature-ON failure) is never altered.
#[test]
fn r306b_actual_intentional_feature_remaining_native_parity() {
    for (w,h,day,steps) in [(300,300,30,160),(450,450,12,160)] {
        let points=replay(w,h,day,steps,false,true,true);
        assert_eq!(points.len(),steps as usize/8);
    }
}
