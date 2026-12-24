"""Reassemble R244 verbatim; compare genuine grain establishment over normal fertile litter."""
from pathlib import Path
import os,subprocess as sp,shutil
root=Path.cwd();old=root/'.prior239/experiments/grass-historical-packet-transfer-r239';lab='grass-native-natal-bed-loss-r248'
def git(*a,cwd=root):return sp.check_output(['git',*a],cwd=cwd,text=True).strip()
assert os.environ['GITHUB_REPOSITORY']=='SeptYagu/sandspiel' and os.environ['GITHUB_REF']=='refs/heads/dot/test-'+lab
assert git('rev-parse','HEAD')==os.environ['GITHUB_SHA'] and git('rev-parse','HEAD^')=='61683be02216b2d00d6deaad335c28002828450e' and git('rev-parse','HEAD^^{tree}')=='47c038b7266b3138aa0d4e698d39c6ee6ceb4144'
paths=['.github/workflows/'+lab+'.yml']+['experiments/'+lab+'/'+n for n in ['PREREG.md','prepare.py','compare.py','run.sh','watch.rs','guard.rs']]
assert git('diff','--name-status','HEAD^','HEAD').splitlines()==['A\t'+n for n in sorted(paths)]
assert git('rev-parse','HEAD',cwd=root/'.prior239')=='7967a4609604d0c0a9b698bb1341eff3a0eb774c' and git('rev-parse','HEAD^{tree}',cwd=root/'.prior239')=='f07a7e6b093ab71e13a558f430060029bb0e62a5'
assert git('rev-parse','HEAD',cwd=root/'.prior95')=='a62f7bfcad9c9d8728bb6f0b67302100f7f07fec' and git('rev-parse','HEAD',cwd=root/'.prior210')=='682eb0e396ea8cbeb9fe4e0112adeb4a33de9a97'
assert git('rev-parse','HEAD',cwd=root/'.prior243')=='fc7f1f81f6743153884ed83627075e79e8abab9e' and git('rev-parse','HEAD^{tree}',cwd=root/'.prior243')=='edbe037e822c8af596bc8cd16c935717a4e9b907'
assert git('rev-parse','HEAD',cwd=root/'.prior107')=='358f5a8d2426dcfc61c10130bbddaff9187cf023'
assert git('rev-parse','HEAD',cwd=root/'.prior244')=='1955e237eadda659f600d84eb7cc9f3aea4092d8' and git('rev-parse','HEAD^{tree}',cwd=root/'.prior244')=='42f42ee31405d2ecb3a06b14cfddea2835db098e'
assert git('rev-parse','HEAD',cwd=root/'.prior246')=='4919c0627305f0908ea1df207c99853c5a833c9f' and git('rev-parse','HEAD^{tree}',cwd=root/'.prior246')=='72461aa0c481004210e078a348cd8820ae34bee8'
assert git('rev-parse','HEAD',cwd=root/'.prior247')=='b0f06d76f878d4a3ef13bc533be33b64fe5a3660' and git('rev-parse','HEAD^{tree}',cwd=root/'.prior247')=='b73cf4b29c3c7d0f1070647e0de4d0bdd8b1044d'
prev247=root/'.prior247/experiments/grass-settling-litter-seedbed-r247';origfile=prev247/'prepare.py';assert git('hash-object',str(origfile))=='9d4b4e6107cd4491364506bc24a0a281281bbf2e'
shutil.copytree(prev247,root/'experiments'/'grass-settling-litter-seedbed-r247')
script=origfile.read_text();assembly=script[:script.index('assert os.environ')]+script[script.index('prev246=root'):script.rindex("Path('proof').mkdir()")]
ns={};exec(compile(assembly,str(origfile),'exec'),ns);edit=ns['edit'];n=ns['n'];kern=ns['kern'];guard=ns['guard']
obs=root/'crate/src/lifetime/r248_bed.rs';shutil.copyfile(root/'experiments'/lab/'watch.rs',obs)
edit(root/'crate/src/lifetime.rs','mod fungus_cold_rest;','mod fungus_cold_rest;\npub(crate) mod r248_bed;')
# Only the existing real organic-particle fall; inspect the world after move_to.
spc=root/'crate/src/species.rs';o='''pub fn update_organic(cell: Cell, mut api: SandApi) {
    // Litter can settle through loose mycelium to the soil below.
    if matches!(api.get(0,1).species,Species::Empty|Species::Fungus) {
        api.move_to(0,1,cell,true);''';edit(spc,o,o+'''
        #[cfg(test)]
        {let src=api.universe.get_index(api.x,api.y);crate::lifetime::r248_bed::fell(api.universe,src);}''')
edit(root/'crate/src/botany.rs','fn die(u:&mut Universe,i:usize,_cause:Outcome) {','fn die(u:&mut Universe,i:usize,_cause:Outcome) {\n    #[cfg(test)]\n    if matches!(_cause,Outcome::Detached){crate::lifetime::r248_bed::detached(u,i);}')
edit(n,'let mut r239_days=Vec::new();','crate::lifetime::r248_bed::begin();let mut r239_days=Vec::new();')
edit(n,'"r247":{"mode":r247_mode,','"r248":crate::lifetime::r248_bed::snapshot(),"r247":{"mode":r247_mode,')
with guard.open('a') as h:h.write((root/'experiments'/lab/'guard.rs').read_text())
Path('proof').mkdir();Path('proof/source').write_text('\n'.join([git('rev-parse','HEAD'),git('rev-parse','HEAD^{tree}'),git('rev-parse','HEAD^'),'b0f06d76f878d4a3ef13bc533be33b64fe5a3660'])+'\n')
