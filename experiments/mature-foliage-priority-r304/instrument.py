from pathlib import Path
import sys
src=Path(sys.argv[1]);lab=Path(sys.argv[2]);k=src/'lifetime/seed_grains_r70/mod.rs';f=src/'fauna.rs';n=src/'lifetime/stock_hundred_planted_r210.rs'
def ch(p,a,b):
 t=p.read_text();assert t.count(a)==1,(p,a,t.count(a));p.write_text(t.replace(a,b))
ch(k,'pub(crate) struct Kernel {','pub(crate) struct Kernel {\n    pub(crate) r304_mature_priority:bool,r304_mature_opportunities:u64,r304_actual_mature:Vec<serde_json::Value>,')
ch(f,'if crate::lifetime::seed_grains_r70::r301_priority_before(u,i,j,ring){return;}','if crate::lifetime::seed_grains_r70::r301_priority_before(u,i,j,ring){return;}\n                            if crate::lifetime::seed_grains_r70::r304_mature_before(u,i,j,ring){return;}')
ch(n,'packet::r301_begin(&mut s.u,&mode);','packet::r301_begin(&mut s.u,&mode);s.u.test_grains.r304_mature_priority=true;')
ch(n,'"r301":packet::r301_report(&s.u),','"r304":packet::r304_mature_report(&s.u),"r301":packet::r301_report(&s.u),')
with k.open('a')as o:o.write((lab/'module.rs').read_text())
with (k.parent/'guards.rs').open('a')as o:o.write((lab/'guard.rs').read_text())
