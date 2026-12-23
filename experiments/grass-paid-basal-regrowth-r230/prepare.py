"""Compose exact stock R210 harness into the Actions-only disposable compilation."""
from pathlib import Path
import os,subprocess as sp,shutil
root=Path.cwd();crate=root/'crate/src';p=root/'experiments/grass-paid-basal-regrowth-r230';src=root/'.prior210/experiments/stock-hundred-planted-field-r210'
def git(*a,cwd=root):return sp.check_output(['git',*a],cwd=cwd,text=True).strip()
assert os.environ['GITHUB_REPOSITORY']=='SeptYagu/sandspiel' and os.environ['GITHUB_REF']=='refs/heads/dot/test-grass-paid-basal-regrowth-r230'
assert git('rev-parse','HEAD')==os.environ['GITHUB_SHA']
assert git('rev-parse','HEAD^')=='61683be02216b2d00d6deaad335c28002828450e'
assert git('rev-parse','HEAD^^{tree}')=='47c038b7266b3138aa0d4e698d39c6ee6ceb4144'
assert git('diff','--name-status','HEAD^','HEAD').splitlines()==['A\t'+s for s in sorted([".github/workflows/grass-paid-basal-regrowth-r230.yml","experiments/grass-paid-basal-regrowth-r230/PREREG.md","experiments/grass-paid-basal-regrowth-r230/prepare.py","experiments/grass-paid-basal-regrowth-r230/observe.rs","experiments/grass-paid-basal-regrowth-r230/compare.py","experiments/grass-paid-basal-regrowth-r230/run.sh"])]
assert git('rev-parse','HEAD',cwd=root/'.prior210')=='682eb0e396ea8cbeb9fe4e0112adeb4a33de9a97'
for f,h in {'native.rs':'c1f5d6fa382d6b1b19d597e76004a73e4bea8e16','open.mjs':'20d722a774b0d443bbb1b8099c1c0aff80984230','observe.patch':'b58db4b583477a0cbc2d7c73707fd21125eae8f7'}.items():
 assert git('hash-object',str(src/f))==h
for f,h in {'botany.rs':'80f19242f1df593c1ab6dee4c3e4494d9a40ad6d','lib.rs':'28eb8e2a7c4b2f9fff2b55ad94d6393591e25407','lifetime.rs':'9d68925b858a6a3991485dc7b56d5455acd3f610','fauna.rs':'44763875895157f295fe289f690bdeb065484b89'}.items():assert git('hash-object',str(crate/f))==h
sp.run(['git','apply','--check',str(src/'observe.patch')],check=True)
sp.run(['git','apply',str(src/'observe.patch')],check=True)
assert not (crate/'lifetime/stock_hundred_planted_r210.rs').exists()
shutil.copyfile(src/'native.rs',crate/'lifetime/stock_hundred_planted_r210.rs')
old=root/'experiments/stock-hundred-planted-field-r210';old.mkdir()
shutil.copyfile(src/'open.mjs',old/'open.mjs')
def edit(path,a,b):
 s=path.read_text();assert s.count(a)==1,(path,a);path.write_text(s.replace(a,b))
# Read exact previous isolated physical root study; experiment changes checkout only.
prior=root/'.prior145'
assert git('rev-parse','HEAD',cwd=prior)=='a9652ca12f1a40c57f3bc919d01a18d14d986faa'
mat=prior/'experiments/grass-basal-root-r145/model.rs'
assert git('hash-object',str(mat))=='f33e0573ab3e2fe37f33b10e9d231622303d8aed'
mod=crate/'lifetime/basal_r230.rs';assert not mod.exists()
shutil.copyfile(mat,mod)
ed=lambda a,b:edit(mod,a,b)
ed('    roots:BTreeMap<usize,Root>,','    roots:BTreeMap<usize,Root>,\n    host:BTreeMap<usize,usize>,\n    ever:std::collections::BTreeSet<usize>,')
ed('for rr in r.roots.values_mut(){if rr.soil==a||rr.soil==b{rr.invalid=true;}}','for p in [a,b]{if let Some(&id)=r.host.get(&p){r.roots.get_mut(&id).unwrap().invalid=true;}}')
ed('if g.roots.contains_key(&id)||g.roots.values().any(|o|o.soil==soil){return None;}', 'if g.host.contains_key(&soil)||!g.ever.insert(id){return None;}\n        assert!(g.host.insert(soil,id).is_none());')
ed('    let t=u.life_trial.as_mut().unwrap();let actual=&mut t.records[r.id];','    assert_eq!(g.host.remove(&r.soil),Some(r.id));\n    let t=u.life_trial.as_mut().unwrap();let actual=&mut t.records[r.id];')
ed('        assert_eq!(w[1],1); // the root alone holds the only mineral in this arm\n        assert_eq!(s.u.ecology_stats()[26],0);','''        // Two real living structural mineral units also exist. Neither is absorbable Soil N.
        assert_eq!(w[1],3);
        assert_eq!(s.u.ecology_stats()[26],2);
        assert_eq!(s.u.cells.iter().filter(|c|c.species==Species::Soil).map(|c|u32::from(c.ra)).sum::<u32>(),0);
        assert_eq!(LAYER.with(|v|v.borrow().as_ref().unwrap().roots.len()),1);''')
# Add obstacle protection: occupied parked grain is not a vacant leaf destination.
for find in ('j%size>0&&u.cells[p].species==Species::Empty','checked_sub(size).filter(|&p|u.cells[p].species==Species::Empty','p<len&&u.cells[p].species==Species::Empty','r.w>0&&u.cells[r.above].species==Species::Empty'):
 ed(find,find+('&&!u.shared_bed.r230_claim(r.above)' if 'above' in find else '&&!u.shared_bed.r230_claim(p)'))
ed('if !genuine_support(u,soil)||','if u.shared_bed.r230_claim(soil)||!genuine_support(u,soil)||')
ed('if r.invalid||u.cells[r.soil].species!=Species::Soil','if r.invalid||u.cells[r.soil].species!=Species::Soil||u.shared_bed.r230_claim(r.soil)')
mod.write_text(mod.read_text()+'\n'+(p/'observe.rs').read_text())
shared=crate/'shared_bed.rs';assert git('hash-object',str(shared))=='9e008b0b7ceb77d3f978c7f7ee8f1b7a5165b34d'
edit(shared,'impl Bank{','impl Bank{\n    #[cfg(test)] pub(crate) fn r230_claim(&self,i:usize)->bool{self.slots.contains_key(&i)}')
life=crate/'lifetime.rs'
edit(life,'mod checkpoint;', 'pub(crate) mod basal_r230;\nmod checkpoint;')
edit(life,'        super::shared_bed::audit_life(u,&mut owned);', '        super::shared_bed::audit_life(u,&mut owned);\n        basal_r230::audit(u,&mut owned);')
edit(life,'        if !record.living() && record.finish.is_none() {','        basal_r230::loss(id,role,tick,record.parts[0],outcome);\n        if !record.living() && record.finish.is_none() {')
lib=crate/'lib.rs'
edit(lib,'        let birth_src=self.universe.birth[src];','        #[cfg(test)] lifetime::basal_r230::movement(self.universe,src,dst);\n        let birth_src=self.universe.birth[src];')
edit(lib,'            shared_bed::step(self);','            #[cfg(test)] lifetime::basal_r230::phase(self);\n            shared_bed::step(self);')
bot=crate/'botany.rs'
edit(bot,'    let has_roots=!queue.is_empty();', '    #[cfg(test)] super::lifetime::basal_r230::field_enroll(u,&queue);\n    let has_roots=!queue.is_empty();')
native=crate/'lifetime/stock_hundred_planted_r210.rs'
edit(native,'    let mut own_age7=BTreeMap::new();','    let mut owner_age7=BTreeMap::new();\n    let mut own_age7=BTreeMap::new();')
edit(native,'        let actual_animal=|k:Species|','''        for (i,r) in t.records.iter().enumerate(){
            if r.species==Plant&&!r.arrival&&r.finish.is_none()&&r.parent.is_some_and(|p|planted.contains(&p))&&(7*DAY..8*DAY).contains(&(tick-r.birth)){
               assert!(owner_age7.insert(i,(rooted.contains(&i),food.contains(&i),tick)).is_none());
            }
        }
        let actual_animal=|k:Species|''')
edit(native,'    let start=s.u.simulation_ticks;', '''    let roots=super::basal_r230::field_mode();
    let stockOpening=full_field_state(&s.u);\n    let start=s.u.simulation_ticks;''')
edit(native,'        let q=u.ecology_stats();let w=u.ecology_water_ledger();let n=u.ecology_mineral_ledger();','''        let mut q=u.ecology_stats();let mut w=u.ecology_water_ledger();let mut n=u.ecology_mineral_ledger();
        // Separate explicitly named underground and temporarily undeposited accounts; visible stock never faked.
        if roots {let pool=super::basal_r230::pool();q[25]+=pool[0]+pool[2];q[26]+=pool[1]+pool[3];
                  w.extend([pool[0],pool[2]]);n.extend([pool[1],pool[3]]);}''')
edit(native,'"state":full_field_state(u)', '"state":if roots{format!("{:x}",Sha256::digest(serde_json::to_vec(&(full_field_state(u),super::basal_r230::state())).unwrap()))}else{full_field_state(u)}')
edit(native,'"normalAge":true,"untreated":true,','"normalAge":true,"untreated":!roots,"r230Root":super::basal_r230::finish(roots),"r230FounderAge7":owner_age7,"r230OpeningFullSHA":stockOpening,')
Path('proof').mkdir()
Path('proof/source').write_text('\n'.join((os.environ['GITHUB_SHA'],git('rev-parse','HEAD^{tree}'),git('rev-parse','HEAD^'),git('rev-parse','HEAD',cwd=root/'.prior210')))+'\n')
