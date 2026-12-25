from pathlib import Path
import sys
src=Path(sys.argv[1]);lab=Path(sys.argv[2]);k=src/'lifetime/seed_grains_r70/mod.rs';f=src/'fauna.rs';n=src/'lifetime/stock_hundred_planted_r210.rs';s=src/'shared_bed.rs'
def ch(p,a,b):
 t=p.read_text();assert t.count(a)==1,(p,a,t.count(a));p.write_text(t.replace(a,b))
ch(k,'pub(crate) struct Kernel {','pub(crate) struct Kernel {\n    r301_mode:u8,r301_priority_opportunities:usize,r301_capacity_counts:[u64;29],r301_capacity_potential_overflow:[u64;29],r301_capacity_examples:Vec<serde_json::Value>,r301_seen_pairs:std::collections::BTreeSet<(usize,usize)>,r301_real_consumption:[[u64;6];29],r301_priority:Vec<serde_json::Value>,')
with k.open('a')as o:o.write((lab/'module.rs').read_text())
with (k.parent/'guards.rs').open('a')as o:o.write((lab/'guard.rs').read_text())
ch(s,'pub(super) fn consume(u:&mut Universe,eater:usize,k:usize)->bool {','''// Read-only test projection of existing actual sparse seed identity, never a pretend seed.
#[cfg(test)]
pub(super) fn r301_actual_parked_seed(u:&Universe,k:usize)->Option<(Cell,Option<usize>)>{
    if u.cells[k].species!=Plant{return None;}
    u.shared_bed.slots.get(&k).filter(|q|q.cell.species==Seed).map(|q|(q.cell,q.id))
}
pub(super) fn consume(u:&mut Universe,eater:usize,k:usize)->bool {''')
ch(f,'if !super::shared_bed::consume(u,i,j){eat(u,i,j);}','''#[cfg(test)]
                    if crate::lifetime::seed_grains_r70::r301_capacity_defers(u,i,j){continue;}
                    if !super::shared_bed::consume(u,i,j){
                        #[cfg(test)]
                        {
                            let ring:[Option<usize>;8]=std::array::from_fn(|at|{let(xx,yy)=ADJ[(offset+at)%8];index(u,x+xx,y+yy)});
                            if crate::lifetime::seed_grains_r70::r301_priority_before(u,i,j,ring){return;}
                        }
                        eat(u,i,j);
                    }''')
ch(f,'        u.cells[j].ra=b.ra-bite;','''        u.cells[j].ra=b.ra-bite;
        #[cfg(test)]
        {let after=u.cells[i];crate::lifetime::seed_grains_r70::r301_actual_meal(u,a,b,after,bite);}''')
ch(f,'    u.cells[i].ra=a.ra.saturating_add(if a.species==Species::Predator {PREY_ENERGY}else{30}).min(100);','''    u.cells[i].ra=a.ra.saturating_add(if a.species==Species::Predator {PREY_ENERGY}else{30}).min(100);
    #[cfg(test)]
    {let after=u.cells[i];crate::lifetime::seed_grains_r70::r301_actual_meal(u,a,b,after,if a.species==Species::Predator{PREY_ENERGY}else{30});}''')
ch(n,'if quarter{packet::r300_begin(&mut s.u);}','if quarter{packet::r300_begin(&mut s.u);let mode=env::var("R301_MODE").unwrap();packet::r301_begin(&mut s.u,&mode);}')
ch(n,'"r300":{"enabled":quarter,','"r301":packet::r301_report(&s.u),"r300":{"enabled":quarter,')
