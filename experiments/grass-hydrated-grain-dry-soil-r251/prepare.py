"""Reassemble the exact R243 field; compare actual basal grazing treatments."""
from pathlib import Path
import os,subprocess as sp,shutil
root=Path.cwd();old=root/'.prior239/experiments/grass-historical-packet-transfer-r239';lab='grass-hydrated-grain-dry-soil-r251'
def git(*a,cwd=root):return sp.check_output(['git',*a],cwd=cwd,text=True).strip()
assert os.environ['GITHUB_REPOSITORY']=='SeptYagu/sandspiel' and os.environ['GITHUB_REF']=='refs/heads/dot/test-'+lab
assert git('rev-parse','HEAD')==os.environ['GITHUB_SHA'] and git('rev-parse','HEAD^')=='61683be02216b2d00d6deaad335c28002828450e' and git('rev-parse','HEAD^^{tree}')=='47c038b7266b3138aa0d4e698d39c6ee6ceb4144'
paths=['.github/workflows/'+lab+'.yml']+['experiments/'+lab+'/'+n for n in ['PREREG.md','prepare.py','compare.py','run.sh','guard.rs']]
assert git('diff','--name-status','HEAD^','HEAD').splitlines()==['A\t'+n for n in sorted(paths)]
assert git('rev-parse','HEAD',cwd=root/'.prior239')=='7967a4609604d0c0a9b698bb1341eff3a0eb774c' and git('rev-parse','HEAD^{tree}',cwd=root/'.prior239')=='f07a7e6b093ab71e13a558f430060029bb0e62a5'
assert git('rev-parse','HEAD',cwd=root/'.prior95')=='a62f7bfcad9c9d8728bb6f0b67302100f7f07fec' and git('rev-parse','HEAD',cwd=root/'.prior210')=='682eb0e396ea8cbeb9fe4e0112adeb4a33de9a97'
assert git('rev-parse','HEAD',cwd=root/'.prior243')=='fc7f1f81f6743153884ed83627075e79e8abab9e' and git('rev-parse','HEAD^{tree}',cwd=root/'.prior243')=='edbe037e822c8af596bc8cd16c935717a4e9b907'
assert git('rev-parse','HEAD',cwd=root/'.prior107')=='358f5a8d2426dcfc61c10130bbddaff9187cf023'
assert git('rev-parse','HEAD',cwd=root/'.prior244')=='1955e237eadda659f600d84eb7cc9f3aea4092d8' and git('rev-parse','HEAD^{tree}',cwd=root/'.prior244')=='42f42ee31405d2ecb3a06b14cfddea2835db098e'
prev244=root/'.prior244/experiments/grass-surviving-root-meal-r244';origfile=prev244/'prepare.py';assert git('hash-object',str(origfile))=='f6b3ed7f54f794a759aff3cdac06affc1e710c04'
shutil.copytree(prev244,root/'experiments'/'grass-surviving-root-meal-r244')
s=origfile.read_text();assembly=s[:s.index('assert os.environ')]+s[s.index('prev=root'):s.rindex("Path('proof').mkdir()")]
ns={};exec(compile(assembly,str(origfile),'exec'),ns);edit=ns['edit'];n=ns['n'];kern=root/'crate/src/lifetime/seed_grains_r70/mod.rs'
edit(kern,'pub(crate) struct Kernel {','pub(crate) struct Kernel {\n    r251_active:bool,r251_watch:bool,r251_seen:BTreeMap<usize,[i64;11]>,r251_used:Vec<[i64;14]>,')
edit(kern,'if bed.species!=Species::Soil||bed.ra==0||bed.rb==0||u.temperatures[j]<=0||','if bed.species!=Species::Soil||bed.ra==0||u.temperatures[j]<=0||')
edit(kern,'let chance=if u.generous_ecology(){2}else{4};','''let dw=u8::from(bed.rb>0);
        if dw==0 {
            if g.w!=1 || present!=1 || y==0 || !matches!(u.cells[i-1].species,Species::Empty|Species::Gas|Species::Steam|Species::Cloud){return false;}
            if self.r251_watch{self.r251_seen.entry(g.id).or_insert([u.simulation_ticks as i64,g.id as i64,g.owner as i64,i as i64,j as i64,
                g.w as i64,bed.ra as i64,bed.rb as i64,tt as i64,u.temperatures[j] as i64,u.cells[i-1].species as i64]);}
            if !self.r251_active{return false;}
        }
        let chance=if u.generous_ecology(){2}else{4};''')
edit(kern,'u.cells[j].ra-=1;u.cells[j].rb-=1;','u.cells[j].ra-=1;u.cells[j].rb-=dw;')
edit(kern,'rb:botany::pack(g.w+1,0),clock:u.generation.wrapping_add(1)','rb:botany::pack(g.w+dw,0),clock:u.generation.wrapping_add(1)')
edit(kern,'// Only the one elected grain became an organism.','''if dw==0{self.r251_used.push([u.simulation_ticks as i64,g.id as i64,child as i64,g.owner as i64,i as i64,j as i64,
          g.w as i64,botany::water(u.cells[i].rb) as i64,bed.ra as i64,u.cells[j].ra as i64,bed.rb as i64,u.cells[j].rb as i64,
          u.cells[i].ra as i64,u.cells[i-1].species as i64]);}
        // Only the one elected grain became an organism.''')
with kern.open('a') as h:h.write('''
pub(crate) fn r251_begin(u:&mut Universe,m:&str){assert!(matches!(m,"two"|"own"));u.test_grains.r251_active=m=="own";u.test_grains.r251_watch=true;}
pub(crate) fn r251_facts(u:&Universe)->serde_json::Value{let k=&u.test_grains;serde_json::json!({"firstReady":k.r251_seen.values().collect::<Vec<_>>(),"paid":k.r251_used})}
''')
with (kern.parent/'guards.rs').open('a') as h:h.write((root/'experiments'/lab/'guard.rs').read_text())
edit(n,'let mut r244_days=Vec::new();','let r251_mode=env::var("R251_MODE").unwrap();packet::r251_begin(&mut s.u,&r251_mode);let mut r244_days=Vec::new();')
edit(n,'"r244":{"mode":r244_strategy,','"r251":{"mode":r251_mode,"facts":packet::r251_facts(&s.u)},"r244":{"mode":r244_strategy,')
Path('proof').mkdir();Path('proof/source').write_text('\n'.join([git('rev-parse','HEAD'),git('rev-parse','HEAD^{tree}'),git('rev-parse','HEAD^'),'1955e237eadda659f600d84eb7cc9f3aea4092d8'])+'\n')
