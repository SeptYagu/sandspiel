from pathlib import Path
import sys,subprocess
src=Path(sys.argv[1]);lab=Path(sys.argv[2]);prior=lab.parent/'mite-f0-surplus-mineral-priority-r310'
if len(sys.argv)>3:
 prior=Path(sys.argv[3]);subprocess.run([sys.executable,str(prior/'instrument.py'),str(src),str(prior),sys.argv[4],sys.argv[5]],check=True)
else:subprocess.run([sys.executable,str(prior/'instrument.py'),str(src),str(prior)],check=True)
f=src/'fauna.rs';l=src/'lifetime.rs';o=src/'fauna/mite_window_observation.rs';field=src/'lifetime/mite_founder_window_diagnosis.rs'
def ch(p,a,b):
 t=p.read_text();assert t.count(a)==1,(p,a,t.count(a));p.write_text(t.replace(a,b))
ch(l,'    pub f0_mineral_policy:u8,','    pub f0_mineral_policy:u8,\n    pub f0_litter:bool,')
ch(field,'s.u.habitat.f0_mineral_policy==0);','s.u.habitat.f0_mineral_policy==0 && !s.u.habitat.f0_litter);')
ch(field,'s.u.habitat.f0_mineral_policy=2;},_=>panic!', 's.u.habitat.f0_mineral_policy=2;},"crown-wet-litter"=>{s.u.habitat.f0_crown=true;s.u.habitat.f0_wet=true;s.u.habitat.f0_litter=true;},_=>panic!')
ch(f,'    let a=u.cells[i];\n    let ready=mature &&','    #[cfg(test)] f0_litter_mineral(u,i,x,y,offset,mature,t);\n    let a=u.cells[i];\n    let ready=mature &&')
ch(o,'    pub(crate) food_gain:[u64;3],','    pub(crate) food_gain:[u64;3],\n    pub(crate) litter_mineral:u64,')
ch(o,'n as i64+gn as i64-bn as i64','n as i64+gn as i64+a.litter_mineral as i64-bn as i64')
ch(o,'    pending_mineral:Option<Value>,','    pending_mineral:Option<Value>,\n    pub(crate) litter_supplements:Vec<Value>,')
ch(field,'"actualMineralChoices":fauna::mite_window_observation::mineral_report(screen)', '"actualMineralChoices":fauna::mite_window_observation::mineral_report(screen),"actualLitterSupplements":screen.litter_supplements')
with f.open('a')as q:q.write((lab/'guard-and-select.rs').read_text())
with o.open('a')as q:q.write((lab/'receipt.rs').read_text())
