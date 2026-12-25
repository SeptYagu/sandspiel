from pathlib import Path
import sys,subprocess
src=Path(sys.argv[1]);lab=Path(sys.argv[2]);prior=lab.parent/'mite-detrital-mineral-r313'
subprocess.run([sys.executable,str(prior/'instrument.py'),str(src),str(prior)],check=True)
f=src/'fauna.rs';l=src/'lifetime.rs';o=src/'fauna/mite_window_observation.rs';field=src/'lifetime/mite_founder_window_diagnosis.rs'
def ch(p,a,b):
 t=p.read_text();assert t.count(a)==1,(p,a,t.count(a));p.write_text(t.replace(a,b))
ch(l,'    pub f0_mineral_policy:u8,','    pub f0_mineral_policy:u8,\n    pub f0_metabolic_discount:bool,')
ch(field,'!s.u.habitat.f0_litter);','!s.u.habitat.f0_litter && !s.u.habitat.f0_metabolic_discount);')
ch(field,'s.u.habitat.f0_litter=true;},_=>panic!', 's.u.habitat.f0_litter=true;},"crown-wet-demand"=>{s.u.habitat.f0_crown=true;s.u.habitat.f0_wet=true;s.u.habitat.f0_metabolic_discount=true;},"crown-wet-litter-demand"=>{s.u.habitat.f0_crown=true;s.u.habitat.f0_wet=true;s.u.habitat.f0_litter=true;s.u.habitat.f0_metabolic_discount=true;},_=>panic!')
ch(f,'    u.cells[i].ra=c.ra.min(100).saturating_sub(cost);\n    #[cfg(test)] mite_window_observation::life_maintenance(u,i,c.ra);',
'''    #[cfg(test)] let old_mite_cost=cost;
    #[cfg(test)] {cost=f0_mild_hydrated_mite_payment(c,t,resting,phase,stride,cost,u.habitat.f0_metabolic_discount);}
    u.cells[i].ra=c.ra.min(100).saturating_sub(cost);
    #[cfg(test)] mite_window_observation::life_maintenance(u,i,c.ra);
    #[cfg(test)] mite_window_observation::life_mite_discount(u,i,c,old_mite_cost,cost,phase,stride,t);''')
ch(o,'    pub(crate) maintenance:u64,','    pub(crate) maintenance:u64,\n    pub(crate) discounted_payments:u64,\n    pub(crate) discounted_actual_debit:u64,\n    pub(crate) discounted_same_state_counterfactual_debit:u64,')
ch(o,'    pending_mineral:Option<Value>,','    pending_mineral:Option<Value>,\n    pub(crate) mite_discount_rows:Vec<Value>,')
ch(field,'"actualLitterSupplements":screen.litter_supplements', '"actualLitterSupplements":screen.litter_supplements,"actualMiteDiscountReceipts":screen.mite_discount_rows')
with f.open('a')as q:q.write((lab/'guard.rs').read_text())
with o.open('a')as q:q.write((lab/'receipt.rs').read_text())
