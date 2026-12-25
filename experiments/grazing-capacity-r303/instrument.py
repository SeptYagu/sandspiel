from pathlib import Path
import sys
src=Path(sys.argv[1]);lab=Path(sys.argv[2]);k=src/'lifetime/seed_grains_r70/mod.rs';f=src/'fauna.rs'
def ch(p,a,b):
 t=p.read_text();assert t.count(a)==1,(p,a,t.count(a));p.write_text(t.replace(a,b))
ch(k,'r302_rejected:[u64;4],','r303_saved_counts:[[u64;3];29],r303_first_saved:Option<serde_json::Value>,r302_rejected:[u64;4],')
ch(k,'serde_json::json!({"mode":k.r301_mode,"r302Rejected":','serde_json::json!({"mode":k.r301_mode,"r303SavedPartialByFood":k.r303_saved_counts,"r303FirstActualSaved":k.r303_first_saved,"r302Rejected":')
ch(f,'{let after=u.cells[i];crate::lifetime::seed_grains_r70::r301_actual_meal(u,a,b,after,bite);}', '{let after=u.cells[i];crate::lifetime::seed_grains_r70::r301_actual_meal(u,a,b,after,bite);crate::lifetime::seed_grains_r70::r303_actual_saved_partial(u,i,j,a,b,bite);}')
with k.open('a')as o:o.write((lab/'module.rs').read_text())
