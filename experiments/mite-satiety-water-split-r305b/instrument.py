from pathlib import Path
import sys
src=Path(sys.argv[1]);lab=Path(sys.argv[2]);k=src/'lifetime/seed_grains_r70/mod.rs';f=src/'fauna.rs';n=src/'lifetime/stock_hundred_planted_r210.rs'
def ch(p,a,b):
 t=p.read_text();assert t.count(a)==1,(p,a,t.count(a));p.write_text(t.replace(a,b))
ch(k,'pub(crate) struct Kernel {','pub(crate) struct Kernel {\n    pub(crate) r305b_bucket:u8,r305b_water_targets:u64,r305b_wander_targets:u64,')
ch(k,'if a.species!=Species::Mite||a.ra<=79{return false;}','if a.species!=Species::Mite||a.ra<=79{return false;}\n    let dry=a.rb&15==0;\n    if (u.test_grains.r305b_bucket==1&&!dry)||(u.test_grains.r305b_bucket==2&&dry){return false;}')
ch(f,'let food_target=if !hungry&&crate::lifetime::seed_grains_r70::r305_sated_target(u,i,food_target){None}else{food_target};','let suppressed_sated_target=!hungry&&crate::lifetime::seed_grains_r70::r305_sated_target(u,i,food_target);\n    #[cfg(test)]\n    let food_target=if suppressed_sated_target{None}else{food_target};')
ch(f,'let mut best=None;let mut score=i32::MIN;\n    for (dx,dy) in adjacent() {','#[cfg(test)]\n    if suppressed_sated_target{crate::lifetime::seed_grains_r70::r305b_target_after(u,i,target);}\n    let mut best=None;let mut score=i32::MIN;\n    for (dx,dy) in adjacent() {')
ch(n,'s.u.test_grains.r305_sated_pursuit=true;','s.u.test_grains.r305_sated_pursuit=true;s.u.test_grains.r305b_bucket=match env::var("R305B_MODE").unwrap().as_str(){"dry"=>1,"wet"=>2,_=>panic!("unknown satiety water split")};')
ch(n,'"r305":packet::r305_sated_report(&s.u),','"r305b":packet::r305b_report(&s.u),"r305":packet::r305_sated_report(&s.u),')
with k.open('a')as o:o.write((lab/'module.rs').read_text())
with(k.parent/'guards.rs').open('a')as o:o.write((lab/'guard.rs').read_text())
