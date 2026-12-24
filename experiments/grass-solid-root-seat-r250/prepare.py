"""Reassemble R244 verbatim; compare genuine grain establishment over normal fertile litter."""
from pathlib import Path
import os,subprocess as sp,shutil
root=Path.cwd();old=root/'.prior239/experiments/grass-historical-packet-transfer-r239';lab='grass-solid-root-seat-r250'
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
assert git('rev-parse','HEAD',cwd=root/'.prior246')=='4919c0627305f0908ea1df207c99853c5a833c9f' and git('rev-parse','HEAD^{tree}',cwd=root/'.prior246')=='72461aa0c481004210e078a348cd8820ae34bee8'
assert git('rev-parse','HEAD',cwd=root/'.prior247')=='b0f06d76f878d4a3ef13bc533be33b64fe5a3660' and git('rev-parse','HEAD^{tree}',cwd=root/'.prior247')=='b73cf4b29c3c7d0f1070647e0de4d0bdd8b1044d'
assert git('rev-parse','HEAD',cwd=root/'.prior248')=='93b7edf4f7578295263778ca979f2729464ee442' and git('rev-parse','HEAD^{tree}',cwd=root/'.prior248')=='599c606280086eca882b78af29b6ff8fd4caea67'
assert git('rev-parse','HEAD',cwd=root/'.prior249')=='0bc32632410d6acbe82d39d8afb25fb4336cf182' and git('rev-parse','HEAD^{tree}',cwd=root/'.prior249')=='a51d3072d3fc32687bb5896702c2ad0b37526ba7'
prev249=root/'.prior249/experiments/grass-spent-litter-root-seat-r249';origfile=prev249/'prepare.py';assert git('hash-object',str(origfile))=='8f66607d16c330946f4aad4dbae0958732d21c6c'
shutil.copytree(prev249,root/'experiments'/'grass-spent-litter-root-seat-r249')
script=origfile.read_text();assembly=script[:script.index('assert os.environ')]+script[script.index('prev248=root'):script.rindex("Path('proof').mkdir()")]
ns={};exec(compile(assembly,str(origfile),'exec'),ns);edit=ns['edit'];n=ns['n'];kern=ns['kern'];guard=ns['guard']
edit(kern,'pub(crate) struct Kernel {','pub(crate) struct Kernel {\n    r250_firm:bool,r250_left:Vec<[i64;12]>,')
edit(kern,'if self.r249_seat {','''if self.r250_firm && ground==Species::Organic {
                // This seed already germinated normally; leave the infant and the actual double litter intact.
                self.r250_left.push([u.simulation_ticks as i64,g.id as i64,child as i64,g.owner as i64,i as i64,j as i64,ground as i64,
                    u.cells[i].species as i64,u.cells[j].species as i64,spent.ra as i64,spent.rb as i64,u.birth[i] as i64]);
            }else{
            if self.r249_seat {''')
anchor='if self.r249_seat{u.birth[j]}else{u.birth[i]} as i64]);';edit(kern,anchor,anchor+'\n            }')
with kern.open('a') as h:h.write('''
pub(crate) fn r250_begin(u:&mut Universe,m:&str){assert!(matches!(m,"broad"|"firm"));u.test_grains.r250_firm=m=="firm";}
pub(crate) fn r250_left(u:&Universe)->serde_json::Value{serde_json::json!(&u.test_grains.r250_left)}
''')
with guard.open('a') as h:h.write((root/'experiments'/lab/'guard.rs').read_text())
edit(n,'packet::r249_begin(&mut s.u,&r249_mode);','packet::r249_begin(&mut s.u,&r249_mode);let r250_mode=env::var("R250_MODE").unwrap();packet::r250_begin(&mut s.u,&r250_mode);')
edit(n,'"r249":{"mode":r249_mode,','"r250":{"mode":r250_mode,"left":packet::r250_left(&s.u)},"r249":{"mode":r249_mode,')
Path('proof').mkdir();Path('proof/source').write_text('\n'.join([git('rev-parse','HEAD'),git('rev-parse','HEAD^{tree}'),git('rev-parse','HEAD^'),'0bc32632410d6acbe82d39d8afb25fb4336cf182'])+'\n')
