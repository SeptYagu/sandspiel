
fn r241_reserves(e:u8,w:u8,policy:u8,rotate:usize)->([u8;4],[u8;4],u8){
    debug_assert!(e>=4*GRAIN_E&&w>=4&&policy<=3);
    let divide=|v:u8|std::array::from_fn(|j|v/4+u8::from((j+4-(rotate%4))%4<usize::from(v%4)));
    let energy=if policy&1!=0{divide(e)}else{[GRAIN_E;4]};
    let water=if policy&2!=0{divide(w)}else{[1;4]};
    (energy,water,w-water.iter().copied().sum::<u8>())
}
pub(crate) fn r241_mode(u:&mut Universe,m:&str){
    u.test_grains.r241_watch=true;
    u.test_grains.r241_policy=match m{"crown"=>0,"energy"=>1,"water"=>2,"both"=>3,_=>panic!("unknown mode")};
}
pub(crate) fn r241_transfers(u:&Universe)->&[(u32,usize,usize,u8,u8,[u8;4],[u8;4],u8)]{&u.test_grains.r241_transfers}
pub(crate) fn r241_settled(u:&Universe)->&[(usize,usize,u32,u8,u8,u8,u8)]{&u.test_grains.r241_settled}
