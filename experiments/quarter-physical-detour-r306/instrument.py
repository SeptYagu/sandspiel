from pathlib import Path
import sys
src=Path(sys.argv[1]);lab=Path(sys.argv[2]);k=src/'lifetime/seed_grains_r70/mod.rs';n=src/'lifetime/stock_hundred_planted_r210.rs'
def ch(p,a,b):
 t=p.read_text();assert t.count(a)==1,(p,a,t.count(a));p.write_text(t.replace(a,b))
ch(k,'pub(crate) struct Kernel {','pub(crate) struct Kernel {\n    r306_physical_order:bool,r306_both_legal:u64,r306_different_moves:u64,r306_examples:Vec<serde_json::Value>,r306_offer_scope_counts:[u64;4],r306_offer_no_below:u64,r306_offer_scope_examples:Vec<serde_json::Value>,')
ch(k,'let order=if (g.id+(u.simulation_ticks/8) as usize)%2==0 {[0,1]}else{[1,0]};','let (order,r306_difference)=self.r306_detour_order(u,old,g,diag);')
ch(k,'if let Some(p)=next {\n                self.grains.remove(&old).unwrap();\n                assert!(self.grains.insert(p,g).is_none());\n                self.trace_move(g.id,old,p);continue;','if let Some(p)=next {\n                self.grains.remove(&old).unwrap();\n                assert!(self.grains.insert(p,g).is_none());\n                if let Some((former,r))=r306_difference{self.r306_real_move(u,old,g,p,former,r);}\n                self.trace_move(g.id,old,p);continue;')
scope=(lab/'offer-scope-observer.rs').read_text()
ch(k,'if y+1>=h||t.positions[i+1]!=Some(parent)||u.cells[i+1].species!=Species::Plant {return false;}',
   scope+'\n    if k.r306_physical_order&&(y+1>=h||u.cells[i+1].species!=Species::Plant){k.r306_offer_no_below+=1;}\n    if y+1>=h||t.positions[i+1]!=Some(parent)||u.cells[i+1].species!=Species::Plant {return false;}')
# Field mode must be chosen from an actual strongest prior comparator after
# R305b completes; only the new physical selector is active.
ch(n,'"r305b":packet::r305b_report(&s.u),','"r306":packet::r306_report(&s.u),"r305b":packet::r305b_report(&s.u),')
ch(n,'let mut packet_days=Vec::new();','packet::r306_begin(&mut s.u);\n    let mut packet_days=Vec::new();')
with k.open('a')as o:o.write((lab/'module.rs').read_text())
