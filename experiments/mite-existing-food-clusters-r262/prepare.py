"""Reassemble exact R258 without tuning or altering any ecological mechanism."""
from pathlib import Path
import os,subprocess as sp,shutil
root=Path.cwd();old=root/'.prior239/experiments/grass-historical-packet-transfer-r239';lab='mite-existing-food-clusters-r262'
def git(*a,cwd=root):return sp.check_output(['git',*a],cwd=cwd,text=True).strip()
assert os.environ['GITHUB_REPOSITORY']=='SeptYagu/sandspiel' and os.environ['GITHUB_REF']=='refs/heads/dot/test-'+lab
assert git('rev-parse','HEAD')==os.environ['GITHUB_SHA'] and git('rev-parse','HEAD^')=='61683be02216b2d00d6deaad335c28002828450e' and git('rev-parse','HEAD^^{tree}')=='47c038b7266b3138aa0d4e698d39c6ee6ceb4144'
paths=['.github/workflows/'+lab+'.yml']+['experiments/'+lab+'/'+n for n in ['PREREG.md','prepare.py','compare.py','run.sh','guard.rs','meter.rs']]
assert git('diff','--name-status','HEAD^','HEAD').splitlines()==['A\t'+n for n in sorted(paths)]
assert git('rev-parse','HEAD',cwd=root/'.prior239')=='7967a4609604d0c0a9b698bb1341eff3a0eb774c' and git('rev-parse','HEAD^{tree}',cwd=root/'.prior239')=='f07a7e6b093ab71e13a558f430060029bb0e62a5'
assert git('rev-parse','HEAD',cwd=root/'.prior95')=='a62f7bfcad9c9d8728bb6f0b67302100f7f07fec' and git('rev-parse','HEAD',cwd=root/'.prior210')=='682eb0e396ea8cbeb9fe4e0112adeb4a33de9a97'
assert git('rev-parse','HEAD',cwd=root/'.prior243')=='fc7f1f81f6743153884ed83627075e79e8abab9e' and git('rev-parse','HEAD^{tree}',cwd=root/'.prior243')=='edbe037e822c8af596bc8cd16c935717a4e9b907'
assert git('rev-parse','HEAD',cwd=root/'.prior107')=='358f5a8d2426dcfc61c10130bbddaff9187cf023'
assert git('rev-parse','HEAD',cwd=root/'.prior244')=='1955e237eadda659f600d84eb7cc9f3aea4092d8' and git('rev-parse','HEAD^{tree}',cwd=root/'.prior244')=='42f42ee31405d2ecb3a06b14cfddea2835db098e'
assert git('rev-parse','HEAD',cwd=root/'.prior251')=='4e61b3303e464df837b4442231c027e678c144fa' and git('rev-parse','HEAD^{tree}',cwd=root/'.prior251')=='6bf723383707af8a0e852a41a1a56bb5db5fc71d'
assert git('rev-parse','HEAD',cwd=root/'.prior252')=='f7e91115ebbaa30a3783fa06bd082a79277b3746' and git('rev-parse','HEAD^{tree}',cwd=root/'.prior252')=='1ecd3d398212211d935bf789bb9d55d13cc790d5'
assert git('rev-parse','HEAD',cwd=root/'.prior256')=='d33af0a7e50dec606d1493e4ac26137416930a62' and git('rev-parse','HEAD^{tree}',cwd=root/'.prior256')=='3bc524973c7cb989e9d8ab05a8a74230e1e7e332'
assert git('rev-parse','HEAD',cwd=root/'.prior258')=='44277be2623a9c5761a631990fe1f306a6d59273' and git('rev-parse','HEAD^{tree}',cwd=root/'.prior258')=='3e3bf0623a9d93a3e09d4176b146e2d5310df565'
assert git('rev-parse','HEAD',cwd=root/'.prior259')=='c3b520de05b51662b4a6b60e9843114d9cc4e216' and git('rev-parse','HEAD^{tree}',cwd=root/'.prior259')=='b35b08080f71d1cb0ae5b4e9d55b6b7cf4b0d300'
prev259=root/'.prior259/experiments/grass-four-unseen-terrain-holdouts-r259';origfile=prev259/'prepare.py';assert git('hash-object',str(origfile))=='6ab4d0657136c3a97534e14102231da3f735ec52'
shutil.copytree(prev259,root/'experiments'/'grass-four-unseen-terrain-holdouts-r259')
s=origfile.read_text();assembly=s[:s.index('assert os.environ')]+s[s.index('prev258=root'):s.rindex("Path('proof').mkdir()")]
ns={};exec(compile(assembly,str(origfile),'exec'),ns);edit=ns['edit'];n=ns['n'];kern=ns['kern']

col=root/'crate/src/colonization.rs'
assert git('hash-object',str(col))=='fe1e4afc340211536d0ad83f1bb0b01859df5853'
edit(col,'fn establish(u:&mut Universe,i:usize,roll:u32) {','''fn mite_extra_food(u:&Universe,i:usize,p:&Patch)->bool{
    #[cfg(test)] {r262::proposal(u,i,p)}
    #[cfg(not(test))] {let _=(u,i);p.grass+p.leaves+p.seeds+p.trees+p.fungi>=4}
}
fn establish(u:&mut Universe,i:usize,roll:u32) {''')
edit(col,'3 if p.grass>=4 && p.mites<2=>Mite,','3 if p.mites<2 && (p.grass>=4 || mite_extra_food(u,i,&p))=>Mite,')
edit(col,'    if !pay(u,i,s)', '''    #[cfg(test)] let r262_prior=if s==Mite && p.grass<4 {Some((u.cells[i],if y+1<h{u.cells[i+1]}else{u.cells[i]}))}else{None};
    if !pay(u,i,s)''')
edit(col,'    u.colony_arrivals.record(s);','''    u.colony_arrivals.record(s);
    #[cfg(test)] if let Some((c,d))=r262_prior {r262::commit(u,i,&p,c,d);}''')
edit(col,'    #[test]\n    fn five_arrivals_require_free_sites_and_conserve_material()', (root/'experiments'/lab/'guard.rs').read_text()+'\n    #[test]\n    fn five_arrivals_require_free_sites_and_conserve_material()')
with col.open('a') as f:f.write((root/'experiments'/lab/'meter.rs').read_text())
f=root/'crate/src/fauna.rs'
edit(f,'pub(super) fn eat(u:&mut Universe,i:usize,j:usize) {','''pub(super) fn eat(u:&mut Universe,i:usize,j:usize) {
    #[cfg(test)] crate::colonization::r262::meal(u,i,j);''')
edit(n,'packet::r258_begin(&mut s.u,&r258_mode);','''packet::r258_begin(&mut s.u,&r258_mode);
    let r262_mode=env::var("R262_MODE").unwrap();assert!(matches!(r262_mode.as_str(),"stock"|"diet"));crate::colonization::r262::begin(r262_mode=="diet");''')
edit(n,'let report=json!(','''let r262_lives:Vec<_>=t.records.iter().enumerate().filter(|(_,a)|a.species==Mite).map(|(id,a)|json!([id,a.birth,a.arrival,a.parent,a.finish])).collect();
    let report=json!(''')
edit(n,'"r258":{"mode":r258_mode,','"r262":{"mode":r262_mode,"facts":crate::colonization::r262::facts(),"mites":r262_lives},"r258":{"mode":r258_mode,')
Path('proof').mkdir();Path('proof/source').write_text('\n'.join([git('rev-parse','HEAD'),git('rev-parse','HEAD^{tree}'),git('rev-parse','HEAD^'),'c3b520de05b51662b4a6b60e9843114d9cc4e216'])+'\n')
