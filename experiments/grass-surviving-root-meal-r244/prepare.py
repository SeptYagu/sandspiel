"""Reassemble the exact R243 field; compare actual basal grazing treatments."""
from pathlib import Path
import os,subprocess as sp,shutil
root=Path.cwd();old=root/'.prior239/experiments/grass-historical-packet-transfer-r239';lab='grass-surviving-root-meal-r244'
def git(*a,cwd=root):return sp.check_output(['git',*a],cwd=cwd,text=True).strip()
assert os.environ['GITHUB_REPOSITORY']=='SeptYagu/sandspiel' and os.environ['GITHUB_REF']=='refs/heads/dot/test-'+lab
assert git('rev-parse','HEAD')==os.environ['GITHUB_SHA'] and git('rev-parse','HEAD^')=='61683be02216b2d00d6deaad335c28002828450e' and git('rev-parse','HEAD^^{tree}')=='47c038b7266b3138aa0d4e698d39c6ee6ceb4144'
paths=['.github/workflows/'+lab+'.yml']+['experiments/'+lab+'/'+n for n in ['PREREG.md','prepare.py','compare.py','run.sh','observer.rs','guard.rs']]
assert git('diff','--name-status','HEAD^','HEAD').splitlines()==['A\t'+n for n in sorted(paths)]
assert git('rev-parse','HEAD',cwd=root/'.prior239')=='7967a4609604d0c0a9b698bb1341eff3a0eb774c' and git('rev-parse','HEAD^{tree}',cwd=root/'.prior239')=='f07a7e6b093ab71e13a558f430060029bb0e62a5'
assert git('rev-parse','HEAD',cwd=root/'.prior95')=='a62f7bfcad9c9d8728bb6f0b67302100f7f07fec' and git('rev-parse','HEAD',cwd=root/'.prior210')=='682eb0e396ea8cbeb9fe4e0112adeb4a33de9a97'
assert git('rev-parse','HEAD',cwd=root/'.prior243')=='fc7f1f81f6743153884ed83627075e79e8abab9e' and git('rev-parse','HEAD^{tree}',cwd=root/'.prior243')=='edbe037e822c8af596bc8cd16c935717a4e9b907'
assert git('rev-parse','HEAD',cwd=root/'.prior107')=='358f5a8d2426dcfc61c10130bbddaff9187cf023'
prev=root/'.prior243/experiments/grass-partly-hydrated-funded-grains-r243';origfile=prev/'prepare.py';r107=root/'.prior107/experiments/grass-rooted-graze-field-r107'
assert git('hash-object',str(r107/'module.patch'))=='b21e51b6cbaf5580e8db2a22e00577752f8e1f1e' and git('hash-object',str(r107/'rooted_graze_r106.rs'))=='72b769e15d478b3be3cc6a29352bd9962d0bbbe1'
shutil.copytree(prev,root/'experiments'/'grass-partly-hydrated-funded-grains-r243')
base=origfile.read_text();assembly=base[:base.index('assert os.environ')]+base[base.index('origfile=old'):base.rindex("Path('proof').mkdir()")]
ns={};exec(compile(assembly,str(origfile),'exec'),ns);edit=ns['edit'];src=ns['src'];n=ns['n'];ra=root/'experiments'/lab
pre=(r107/'module.patch').read_text();rooted='\n'.join(s[1:] for s in pre.split('+++ b/crate/src/botany.rs',1)[1].split('--- a/crate/src/fauna.rs',1)[0].splitlines() if s.startswith('+'))
with (src/'botany.rs').open('a') as z:z.write('\n'+rooted+'\n')
edit(src/'lifetime.rs','mod fungus_cold_rest;','mod fungus_cold_rest;\npub(super) mod rooted_graze_r106;')
dest=src/'lifetime/rooted_graze_r106.rs';shutil.copyfile(r107/'rooted_graze_r106.rs',dest)
with dest.open('a') as z:z.write((ra/'observer.rs').read_text()+(ra/'guard.rs').read_text())
f=src/'fauna.rs'
edit(f,'    if grazes&&a.species==Species::Mite&&matches!(b.species,Species::Plant|Species::TreeLeaf)&&b.ra>=46 {','''    #[cfg(test)]
    let r244=crate::lifetime::rooted_graze_r106::before(u,i,j,grazes);
    #[cfg(test)]
    let small=r244.as_ref().and_then(|m|m.dose);
    #[cfg(not(test))]
    let small:Option<u8>=None;
    if (grazes&&a.species==Species::Mite&&matches!(b.species,Species::Plant|Species::TreeLeaf)&&b.ra>=46)||small.is_some() {''')
edit(f,'let bite=24;','let bite=small.unwrap_or(24);')
s=f.read_text();look='crate::lifetime::stock_hundred_planted_r210::meal(a.species,b.species);';assert s.count(look)==2
s=s.replace(look,look+'\n    #[cfg(test)]\n    crate::lifetime::rooted_graze_r106::after_r244(u,i,j,a,b,r244);');f.write_text(s)
edit(n,'let mut r239_days=Vec::new();','let r244_strategy=env::var("R244_MODE").unwrap();super::rooted_graze_r106::begin(&r244_strategy);\n    let mut r244_days=Vec::new();let mut r239_days=Vec::new();')
edit(n,'let q=u.ecology_stats();let w=', 'r244_days.push(super::rooted_graze_r106::snapshot(u));\n        let q=u.ecology_stats();let w=')
edit(n,'"r243":{"mode":strategy,','"r244":{"mode":r244_strategy,"days":r244_days,"events":super::rooted_graze_r106::events()},"r243":{"mode":strategy,')
Path('proof').mkdir();Path('proof/source').write_text('\n'.join([git('rev-parse','HEAD'),git('rev-parse','HEAD^{tree}'),git('rev-parse','HEAD^'),'fc7f1f81f6743153884ed83627075e79e8abab9e','358f5a8d2426dcfc61c10130bbddaff9187cf023'])+'\n')
