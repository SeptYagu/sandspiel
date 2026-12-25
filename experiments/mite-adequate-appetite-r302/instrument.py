from pathlib import Path
import sys
src=Path(sys.argv[1]);lab=Path(sys.argv[2]);k=src/'lifetime/seed_grains_r70/mod.rs'
def ch(p,a,b):
 t=p.read_text();assert t.count(a)==1,(p,a,t.count(a));p.write_text(t.replace(a,b))
ch(k,'r301_mode:u8,','r302_rejected:[u64;4],r302_first_rejected:Option<serde_json::Value>,r301_mode:u8,')
ch(k,'"priority"=>2,_=>panic!', '"priority"=>2,"adequate"=>3,_=>panic!')
ch(k,'if u.test_grains.r301_mode!=2||','if !matches!(u.test_grains.r301_mode,2|3)||')
ch(k,'let trial=u.life_trial.as_ref().expect("actual identity trial");let (plant,mite)=', 'if !r302_fit(u,m,j,g.w,0,0,at){return false;}\n let trial=u.life_trial.as_ref().expect("actual identity trial");let (plant,mite)=')
ch(k,'let tr=u.life_trial.as_ref().expect("identity");','if !r302_fit(u,m,j,botany::water(c.rb),botany::nutrient(c.rb)+1,1,at){continue;}\n  let tr=u.life_trial.as_ref().expect("identity");')
ch(k,'serde_json::json!({"mode":k.r301_mode,"actualCapacity', 'serde_json::json!({"mode":k.r301_mode,"r302Rejected":k.r302_rejected,"r302FirstRejected":k.r302_first_rejected,"actualCapacity')
with k.open('a')as o:o.write((lab/'module.rs').read_text())
with (k.parent/'guards.rs').open('a')as o:o.write((lab/'guard.rs').read_text())
