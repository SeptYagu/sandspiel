from pathlib import Path
import sys
src=Path(sys.argv[1]);lab=Path(sys.argv[2]);k=src/'lifetime/seed_grains_r70/mod.rs';f=src/'fauna.rs';n=src/'lifetime/stock_hundred_planted_r210.rs'
def ch(p,a,b):
 t=p.read_text();assert t.count(a)==1,(p,a,t.count(a));p.write_text(t.replace(a,b))
ch(k,'pub(crate) struct Kernel {','pub(crate) struct Kernel {\n    pub(crate) r305_sated_pursuit:bool,r305_sated_count:u64,r305_sated_by_food:[u64;5],r305_sated_dry:u64,r305_sated_examples:Vec<serde_json::Value>,')
ch(f,'let food_target=if pursue {nearest(u,x,y,c.species,false)} else {None};','let food_target=if pursue {nearest(u,x,y,c.species,false)} else {None};\n    #[cfg(test)]\n    let food_target=if !hungry&&crate::lifetime::seed_grains_r70::r305_sated_target(u,i,food_target){None}else{food_target};')
ch(n,'s.u.test_grains.r304_mature_priority=true;','s.u.test_grains.r304_mature_priority=true;s.u.test_grains.r305_sated_pursuit=true;')
ch(n,'"r304":packet::r304_mature_report(&s.u),','"r305":packet::r305_sated_report(&s.u),"r304":packet::r304_mature_report(&s.u),')
with k.open('a')as o:o.write((lab/'module.rs').read_text())
with(k.parent/'guards.rs').open('a')as o:o.write((lab/'guard.rs').read_text())
