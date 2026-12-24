
fn r243_floor(k:&Kernel)->u8{if k.r243_watch{k.r243_threshold}else{4}}
fn r243_water(w:u8,turn:usize)->[u8;4]{std::array::from_fn(|j|u8::from((j+4-turn%4)%4<usize::from(w.min(4))))}
pub(crate) fn r243_mode(u:&mut Universe,m:&str){u.test_grains.r243_threshold=match m{"crown"=>4,"three"=>3,"two"=>2,_=>panic!("unknown")};u.test_grains.r243_watch=true;}
pub(crate) fn r243_paid(u:&Universe)->&[(u32,usize,usize,u8,[usize;4],[u8;4])]{&u.test_grains.r243_paid}
pub(crate) fn r243_settled(u:&Universe)->&[(usize,usize,u32,u8,u8,u8,u8,u8,u8)]{&u.test_grains.r243_settled}
