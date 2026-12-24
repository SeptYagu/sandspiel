"""Reassemble R244 verbatim; compare genuine grain establishment over normal fertile litter."""
from pathlib import Path
import os,subprocess as sp,shutil
root=Path.cwd();old=root/'.prior239/experiments/grass-historical-packet-transfer-r239';lab='grass-settling-litter-seedbed-r247'
def git(*a,cwd=root):return sp.check_output(['git',*a],cwd=cwd,text=True).strip()
assert os.environ['GITHUB_REPOSITORY']=='SeptYagu/sandspiel' and os.environ['GITHUB_REF']=='refs/heads/dot/test-'+lab
assert git('rev-parse','HEAD')==os.environ['GITHUB_SHA'] and git('rev-parse','HEAD^')=='61683be02216b2d00d6deaad335c28002828450e' and git('rev-parse','HEAD^^{tree}')=='47c038b7266b3138aa0d4e698d39c6ee6ceb4144'
paths=['.github/workflows/'+lab+'.yml']+['experiments/'+lab+'/'+n for n in ['PREREG.md','prepare.py','compare.py','run.sh','resting-guard.rs']]
assert git('diff','--name-status','HEAD^','HEAD').splitlines()==['A\t'+n for n in sorted(paths)]
assert git('rev-parse','HEAD',cwd=root/'.prior239')=='7967a4609604d0c0a9b698bb1341eff3a0eb774c' and git('rev-parse','HEAD^{tree}',cwd=root/'.prior239')=='f07a7e6b093ab71e13a558f430060029bb0e62a5'
assert git('rev-parse','HEAD',cwd=root/'.prior95')=='a62f7bfcad9c9d8728bb6f0b67302100f7f07fec' and git('rev-parse','HEAD',cwd=root/'.prior210')=='682eb0e396ea8cbeb9fe4e0112adeb4a33de9a97'
assert git('rev-parse','HEAD',cwd=root/'.prior243')=='fc7f1f81f6743153884ed83627075e79e8abab9e' and git('rev-parse','HEAD^{tree}',cwd=root/'.prior243')=='edbe037e822c8af596bc8cd16c935717a4e9b907'
assert git('rev-parse','HEAD',cwd=root/'.prior107')=='358f5a8d2426dcfc61c10130bbddaff9187cf023'
assert git('rev-parse','HEAD',cwd=root/'.prior244')=='1955e237eadda659f600d84eb7cc9f3aea4092d8' and git('rev-parse','HEAD^{tree}',cwd=root/'.prior244')=='42f42ee31405d2ecb3a06b14cfddea2835db098e'
assert git('rev-parse','HEAD',cwd=root/'.prior246')=='4919c0627305f0908ea1df207c99853c5a833c9f' and git('rev-parse','HEAD^{tree}',cwd=root/'.prior246')=='72461aa0c481004210e078a348cd8820ae34bee8'
prev246=root/'.prior246/experiments/grass-fertile-litter-seedbed-r246';origfile=prev246/'prepare.py';assert git('hash-object',str(origfile))=='32c4d80029b89c14a8f161b902a6f67f8f476008'
shutil.copytree(prev246,root/'experiments'/'grass-fertile-litter-seedbed-r246')
script=origfile.read_text();assembly=script[:script.index('assert os.environ')]+script[script.index('prev244=root'):script.rindex("Path('proof').mkdir()")]
ns={};exec(compile(assembly,str(origfile),'exec'),ns);edit=ns['edit'];n=ns['n'];kern=ns['kern'];guard=ns['guard']
edit(kern,'pub(crate) struct Kernel {','pub(crate) struct Kernel {\n    r247_resting:bool,r247_watch:bool,r247_contacts:BTreeMap<(usize,bool),[u32;8]>,r247_beds:Vec<[u32;8]>,')
edit(kern,'if !self.r246_active{return false;}','''if !self.r246_active{return false;}
            let under=if y+2<h{u.cells[j+1].species}else{Species::Wall};
            let vacancy=matches!(under,Species::Empty|Species::Fungus);
            if self.r247_watch {self.r247_contacts.entry((g.id,vacancy)).or_insert([u.simulation_ticks,g.id as u32,g.owner as u32,i as u32,j as u32,under as u32,oldn as u32,oldw as u32]);}
            if self.r247_resting&&vacancy{return false;}''')
edit(kern,'if litter{self.r246_paid.push','''if litter&&self.r247_watch {let under=if y+2<h{u.cells[j+1].species}else{Species::Wall};
            self.r247_beds.push([u.simulation_ticks,g.id as u32,child as u32,g.owner as u32,i as u32,j as u32,under as u32,u32::from(matches!(under,Species::Empty|Species::Fungus))]);}
        if litter{self.r246_paid.push''')
with kern.open('a') as h:h.write('''
pub(crate) fn r247_begin(u:&mut Universe,m:&str){assert!(matches!(m,"litter"|"resting"));u.test_grains.r247_watch=true;u.test_grains.r247_resting=m=="resting";}
pub(crate) fn r247_facts(u:&Universe)->serde_json::Value{let k=&u.test_grains;serde_json::json!({"contacts":k.r247_contacts.values().copied().collect::<Vec<_>>(),"beds":k.r247_beds,"empty":Species::Empty as u32,"fungus":Species::Fungus as u32})}
''')
with guard.open('a') as h:h.write((root/'experiments'/lab/'resting-guard.rs').read_text())
edit(n,'packet::r246_begin(&mut s.u,&r246_mode);','packet::r246_begin(&mut s.u,&r246_mode);let r247_mode=env::var("R247_MODE").unwrap();packet::r247_begin(&mut s.u,&r247_mode);')
edit(n,'"r246":{"mode":r246_mode,','"r247":{"mode":r247_mode,"facts":packet::r247_facts(&s.u)},"r246":{"mode":r246_mode,')
Path('proof').mkdir();Path('proof/source').write_text('\n'.join([git('rev-parse','HEAD'),git('rev-parse','HEAD^{tree}'),git('rev-parse','HEAD^'),'4919c0627305f0908ea1df207c99853c5a833c9f'])+'\n')
