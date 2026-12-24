"""Reassemble R244 verbatim; apply a local and testable canopy-contact discriminator."""
from pathlib import Path
import os,subprocess as sp,shutil
root=Path.cwd();old=root/'.prior239/experiments/grass-historical-packet-transfer-r239';lab='grass-isolated-root-last-meal-r245'
def git(*a,cwd=root):return sp.check_output(['git',*a],cwd=cwd,text=True).strip()
assert os.environ['GITHUB_REPOSITORY']=='SeptYagu/sandspiel' and os.environ['GITHUB_REF']=='refs/heads/dot/test-'+lab
assert git('rev-parse','HEAD')==os.environ['GITHUB_SHA'] and git('rev-parse','HEAD^')=='61683be02216b2d00d6deaad335c28002828450e' and git('rev-parse','HEAD^^{tree}')=='47c038b7266b3138aa0d4e698d39c6ee6ceb4144'
paths=['.github/workflows/'+lab+'.yml']+['experiments/'+lab+'/'+n for n in ['PREREG.md','prepare.py','compare.py','run.sh','isolated.rs']]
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
edit(dest,'stamp:u16,wn:[u32;2],asks:u8','stamp:u16,wn:[u32;2],asks:u8,r245_mask:u8,r245_parts:usize')
edit(dest,'let dose=if appetite&&appetite_ok','let r245_mask=r245_neighbors(u,j);let r245_parts=t.records[owner].parts[0];\n let dose=if appetite&&appetite_ok&&(!r245_limited()||r245_mask==0)')
edit(dest,'wn:physical_wn(u,i,j),asks:needed','wn:physical_wn(u,i,j),asks:needed,r245_mask,r245_parts')
edit(dest,'let t=u.life_trial.as_ref().unwrap();let preserved=m.dose.is_some();','let t=u.life_trial.as_ref().unwrap();let preserved=m.dose.is_some();\n   r245_record(u,j,&m);')
with dest.open('a') as z:z.write((root/'experiments'/lab/'isolated.rs').read_text())
edit(n,'super::rooted_graze_r106::begin(&r244_strategy);','super::rooted_graze_r106::begin(&r244_strategy);let r245_strategy=env::var("R245_MODE").unwrap();super::rooted_graze_r106::r245_begin(&r245_strategy);')
edit(n,'"r244":{"mode":r244_strategy,','"r245":{"mode":r245_strategy,"geometry":super::rooted_graze_r106::r245_events()},"r244":{"mode":r244_strategy,')
Path('proof').mkdir();Path('proof/source').write_text('\n'.join([git('rev-parse','HEAD'),git('rev-parse','HEAD^{tree}'),git('rev-parse','HEAD^'),'1955e237eadda659f600d84eb7cc9f3aea4092d8'])+'\n')
