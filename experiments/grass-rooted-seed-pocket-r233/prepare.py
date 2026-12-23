"""Compose exact stock R210 harness into the Actions-only disposable compilation."""
from pathlib import Path
import os,subprocess as sp,shutil
root=Path.cwd();crate=root/'crate/src';p=root/'experiments/grass-rooted-seed-pocket-r233';src=root/'.prior210/experiments/stock-hundred-planted-field-r210'
def git(*a,cwd=root):return sp.check_output(['git',*a],cwd=cwd,text=True).strip()
assert os.environ['GITHUB_REPOSITORY']=='SeptYagu/sandspiel' and os.environ['GITHUB_REF']=='refs/heads/dot/test-grass-rooted-seed-pocket-r233'
assert git('rev-parse','HEAD')==os.environ['GITHUB_SHA']
assert git('rev-parse','HEAD^')=='61683be02216b2d00d6deaad335c28002828450e'
assert git('rev-parse','HEAD^^{tree}')=='47c038b7266b3138aa0d4e698d39c6ee6ceb4144'
assert git('diff','--name-status','HEAD^','HEAD').splitlines()==['A\t'+s for s in sorted([".github/workflows/grass-rooted-seed-pocket-r233.yml","experiments/grass-rooted-seed-pocket-r233/PREREG.md","experiments/grass-rooted-seed-pocket-r233/prepare.py","experiments/grass-rooted-seed-pocket-r233/observe.rs","experiments/grass-rooted-seed-pocket-r233/compare.py","experiments/grass-rooted-seed-pocket-r233/run.sh"])]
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
bot=crate/'botany.rs'
shared=crate/'shared_bed.rs'
assert git('hash-object',str(shared))=='9e008b0b7ceb77d3f978c7f7ee8f1b7a5165b34d'
edit(shared,'impl Bank{','''impl Bank{
    #[cfg(test)] pub(crate) fn r233_available(&self,i:usize)->bool{self.slots.len()<MAX_SLOTS&&!self.slots.contains_key(&i)}
    #[cfg(test)] pub(crate) fn r233_id(&self,i:usize)->Option<usize>{self.slots.get(&i).and_then(|q|q.id)}
    #[cfg(test)] pub(crate) fn r233_crown(&mut self,i:usize,cell:Cell,temp:i16,birth:u16,id:Option<usize>){
        assert!(self.r233_available(i));assert_eq!(cell.species,Seed);self.slots.insert(i,Claim{cell,temp,birth,id});
    }''')
life=crate/'lifetime.rs'
a='    pub fn offspring(&mut self, i: usize, j: usize, species: Species, tick: u32) {'
edit(life,a,'''    pub(crate) fn r233_parked_child(&mut self,i:usize,tick:u32)->usize {
        let parent=self.positions[i].take().expect("living parent");self.records[parent].last_brood=Some(tick);
        self.register(i,Seed,tick,Some(parent));let child=self.positions[i].replace(parent).unwrap();
        assert_ne!(child,parent);child
    }
'''+a)
a='                if let Some(j)=target {\n                    // Some mature shoots disperse seeds instead of a branch.'
edit(bot,a,'''                #[cfg(test)]
                if target.is_none() && a>0 && matches!(stage,Stage::Mature|Stage::Old) && e>=(if generous{77}else{85})
                   &&super::lifecycle::age(u.simulation_ticks,u.birth[i])>=57 && y>0 && y+1<h {
                    let chance=(if generous{if season==super::climate::Season::Autumn{1}else{2}}else if season==super::climate::Season::Autumn{2}else{4})*if matches!(stage,Stage::Old){2}else{1};
                    super::lifetime::stock_hundred_planted_r210::r233_head(u,i,&mut e,&mut a,&mut n,chance);
                }
'''+a)
native=crate/'lifetime/stock_hundred_planted_r210.rs'
edit(native,'    let start=s.u.simulation_ticks;','''    r233_mode(match env::var("R233_MODE").unwrap().as_str(){"base"=>false,"pocket"=>true,_=>panic!("unknown trial arm")});
    let start=s.u.simulation_ticks;''')
edit(native,'    let mut own_age7=BTreeMap::new();','    let mut owner_age7=BTreeMap::new();\n    let mut own_age7=BTreeMap::new();')
edit(native,'        let actual_animal=|k:Species|','''        for (i,r) in t.records.iter().enumerate(){
            if r.species==Plant&&!r.arrival&&r.finish.is_none()&&r.parent.is_some_and(|p|planted.contains(&p))&&(7*DAY..8*DAY).contains(&(tick-r.birth)){
               assert!(owner_age7.insert(i,(rooted.contains(&i),food.contains(&i),tick)).is_none());
            }
        }
        let actual_animal=|k:Species|''')
edit(native,'"normalAge":true,"untreated":true,','"normalAge":true,"untreated":!r233_enabled(),"r233Pocket":r233_take(),"r233Bins":r233_stats(),"r233FounderAge7":owner_age7,')
native.write_text(native.read_text()+'\n'+(p/'observe.rs').read_text())
Path('proof').mkdir()
Path('proof/source').write_text('\n'.join((os.environ['GITHUB_SHA'],git('rev-parse','HEAD^{tree}'),git('rev-parse','HEAD^'),git('rev-parse','HEAD',cwd=root/'.prior210')))+'\n')
