"""Reassemble R244 verbatim; compare genuine grain establishment over normal fertile litter."""
from pathlib import Path
import os,subprocess as sp,shutil
root=Path.cwd();old=root/'.prior239/experiments/grass-historical-packet-transfer-r239';lab='grass-fertile-litter-seedbed-r246'
def git(*a,cwd=root):return sp.check_output(['git',*a],cwd=cwd,text=True).strip()
assert os.environ['GITHUB_REPOSITORY']=='SeptYagu/sandspiel' and os.environ['GITHUB_REF']=='refs/heads/dot/test-'+lab
assert git('rev-parse','HEAD')==os.environ['GITHUB_SHA'] and git('rev-parse','HEAD^')=='61683be02216b2d00d6deaad335c28002828450e' and git('rev-parse','HEAD^^{tree}')=='47c038b7266b3138aa0d4e698d39c6ee6ceb4144'
paths=['.github/workflows/'+lab+'.yml']+['experiments/'+lab+'/'+n for n in ['PREREG.md','prepare.py','compare.py','run.sh','litter-guard.rs']]
assert git('diff','--name-status','HEAD^','HEAD').splitlines()==['A\t'+n for n in sorted(paths)]
assert git('rev-parse','HEAD',cwd=root/'.prior239')=='7967a4609604d0c0a9b698bb1341eff3a0eb774c' and git('rev-parse','HEAD^{tree}',cwd=root/'.prior239')=='f07a7e6b093ab71e13a558f430060029bb0e62a5'
assert git('rev-parse','HEAD',cwd=root/'.prior95')=='a62f7bfcad9c9d8728bb6f0b67302100f7f07fec' and git('rev-parse','HEAD',cwd=root/'.prior210')=='682eb0e396ea8cbeb9fe4e0112adeb4a33de9a97'
assert git('rev-parse','HEAD',cwd=root/'.prior243')=='fc7f1f81f6743153884ed83627075e79e8abab9e' and git('rev-parse','HEAD^{tree}',cwd=root/'.prior243')=='edbe037e822c8af596bc8cd16c935717a4e9b907'
assert git('rev-parse','HEAD',cwd=root/'.prior107')=='358f5a8d2426dcfc61c10130bbddaff9187cf023'
assert git('rev-parse','HEAD',cwd=root/'.prior244')=='1955e237eadda659f600d84eb7cc9f3aea4092d8' and git('rev-parse','HEAD^{tree}',cwd=root/'.prior244')=='42f42ee31405d2ecb3a06b14cfddea2835db098e'
prev244=root/'.prior244/experiments/grass-surviving-root-meal-r244';origfile=prev244/'prepare.py';assert git('hash-object',str(origfile))=='f6b3ed7f54f794a759aff3cdac06affc1e710c04'
shutil.copytree(prev244,root/'experiments'/'grass-surviving-root-meal-r244')
script=origfile.read_text();assembly=script[:script.index('assert os.environ')]+script[script.index('prev=root'):script.rindex("Path('proof').mkdir()")]
ns={};exec(compile(assembly,str(origfile),'exec'),ns);edit=ns['edit'];n=ns['n'];dest=ns['dest']
kern=root/'crate/src/lifetime/seed_grains_r70/mod.rs'
guard=kern.parent/'guards.rs'
edit(kern,'pub(crate) struct Kernel {','pub(crate) struct Kernel {\n    r246_active:bool,r246_watch:bool,r246_ready:BTreeMap<usize,[u32;8]>,r246_paid:Vec<[u32;12]>,')
edit(kern,'if bed.species!=Species::Soil||bed.ra==0||bed.rb==0||u.temperatures[j]<=0||','''let litter=bed.species==Species::Organic;
        let (oldn,oldw)=if litter{(botany::nutrient(bed.ra),botany::water(bed.ra))}else{(bed.ra,bed.rb)};
        if !(bed.species==Species::Soil||litter)||oldn==0||oldw==0||u.temperatures[j]<=0||''')
edit(kern,'let chance=if u.generous_ecology(){2}else{4};','''if litter {
            if self.r246_watch{self.r246_ready.entry(g.id).or_insert([u.simulation_ticks,g.id as u32,g.owner as u32,i as u32,j as u32,oldn as u32,oldw as u32,bed.rb as u32]);}
            if !self.r246_active{return false;}
        }
        let chance=if u.generous_ecology(){2}else{4};''')
edit(kern,'u.cells[j].ra-=1;u.cells[j].rb-=1;','''let (newn,neww)=(oldn-1,oldw-1);
        if litter{u.cells[j].ra=botany::pack(neww,newn);}else{u.cells[j].ra=newn;u.cells[j].rb=neww;}''')
# Keep old raw receipt columns semantic (N/N/W/W); for Soil the bytes are unchanged.
for anchor in ['botany::water(u.cells[i].rb),bed.ra,u.cells[j].ra,bed.rb,u.cells[j].rb','self.settled.push((g.id,child,u.simulation_ticks,i,j,bed.ra,u.cells[j].ra,bed.rb,u.cells[j].rb))']:
 edit(kern,anchor,anchor.replace('bed.ra,u.cells[j].ra,bed.rb,u.cells[j].rb','oldn,newn,oldw,neww'))
edit(kern,'// Only the one elected grain became an organism.','''if litter{self.r246_paid.push([u.simulation_ticks,g.id as u32,child as u32,g.owner as u32,i as u32,j as u32,bed.ra as u32,u.cells[j].ra as u32,bed.rb as u32,u.cells[j].rb as u32,g.w as u32,botany::water(u.cells[i].rb) as u32]);}
        // Only the one elected grain became an organism.''')
with kern.open('a') as h:h.write('''
pub(crate) fn r246_begin(u:&mut Universe,m:&str){assert!(matches!(m,"two"|"litter"));u.test_grains.r246_watch=true;u.test_grains.r246_active=m=="litter";}
pub(crate) fn r246_facts(u:&Universe)->serde_json::Value{let k=&u.test_grains;serde_json::json!({"firstReady":k.r246_ready.values().copied().collect::<Vec<_>>(),"paid":k.r246_paid})}
''')
with guard.open('a') as h:h.write((root/'experiments'/lab/'litter-guard.rs').read_text())
edit(n,'let mut r244_days=Vec::new();','let r246_mode=env::var("R246_MODE").unwrap();packet::r246_begin(&mut s.u,&r246_mode);let mut r244_days=Vec::new();')
edit(n,'"r244":{"mode":r244_strategy,','"r246":{"mode":r246_mode,"facts":packet::r246_facts(&s.u)},"r244":{"mode":r244_strategy,')
Path('proof').mkdir();Path('proof/source').write_text('\n'.join([git('rev-parse','HEAD'),git('rev-parse','HEAD^{tree}'),git('rev-parse','HEAD^'),'1955e237eadda659f600d84eb7cc9f3aea4092d8'])+'\n')
