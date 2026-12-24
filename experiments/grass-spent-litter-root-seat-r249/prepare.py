"""Reassemble R244 verbatim; compare genuine grain establishment over normal fertile litter."""
from pathlib import Path
import os,subprocess as sp,shutil
root=Path.cwd();old=root/'.prior239/experiments/grass-historical-packet-transfer-r239';lab='grass-spent-litter-root-seat-r249'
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
prev248=root/'.prior248/experiments/grass-native-natal-bed-loss-r248';origfile=prev248/'prepare.py';assert git('hash-object',str(origfile))=='3f94c2f69ac02f3801d90287f86d22b8b248ffc6'
shutil.copytree(prev248,root/'experiments'/'grass-native-natal-bed-loss-r248')
script=origfile.read_text();assembly=script[:script.index('assert os.environ')]+script[script.index('prev247=root'):script.rindex("Path('proof').mkdir()")]
ns={};exec(compile(assembly,str(origfile),'exec'),ns);edit=ns['edit'];n=ns['n'];kern=ns['kern'];guard=ns['guard']
edit(kern,'pub(crate) struct Kernel {','pub(crate) struct Kernel {\n    r249_seat:bool,r249_observe:bool,r249_sites:Vec<[i64;19]>,')
edit(root/'crate/src/shared_bed.rs','impl Bank{','impl Bank{\n    #[cfg(test)] pub(crate) fn r249_occupied(&self,i:usize)->bool {self.slots.contains_key(&i)}')
edit(kern,'// Only the one elected grain became an organism.','''if self.r249_observe && litter && present==1 && newn==0 && neww==0 && y+2<h &&
            matches!(u.cells[j+1].species,Species::Organic|Species::Soil) && !u.shared_bed.r249_occupied(i) && !u.shared_bed.r249_occupied(j) &&
            self.density(u,j)==0 && !self.micro.keys().any(|&pos| {let k=Self::grid(u,pos);k==i || k==j}) {
            let c=u.cells[i];let spent=u.cells[j];let ground=u.cells[j+1].species;let temp0=u.temperatures[i];let temp1=u.temperatures[j];let born=u.birth[i];
            assert_eq!((spent.species,spent.ra,spent.rb),(Species::Organic,0,bed.rb));
            if self.r249_seat {
                crate::SandApi{x:(i/h) as i32,y:y as i32,universe:u}.move_to(0,1,c,true);
                assert_eq!((u.cells[j].species,u.cells[j].ra,u.cells[j].rb),(Species::Plant,c.ra,c.rb));
                assert_eq!((u.cells[i].species,u.cells[i].ra,u.cells[i].rb),(Species::Organic,spent.ra,spent.rb));
                assert_eq!((u.temperatures[i],u.temperatures[j],u.birth[j]),(temp1,temp0,born));
                let trial=u.life_trial.as_ref().unwrap();assert_eq!(trial.positions[j],Some(child));assert!(trial.positions[i].is_none());
            }
            self.r249_sites.push([u.simulation_ticks as i64,g.id as i64,child as i64,g.owner as i64,i as i64,j as i64,ground as i64,
                spent.rb as i64,c.ra as i64,c.rb as i64,born as i64,temp0 as i64,temp1 as i64,self.r249_seat as i64,
                u.cells[i].species as i64,u.cells[j].species as i64,u.temperatures[i] as i64,u.temperatures[j] as i64,if self.r249_seat{u.birth[j]}else{u.birth[i]} as i64]);
        }
        // Only the one elected grain became an organism.''')
with kern.open('a') as h:h.write('''
pub(crate) fn r249_begin(u:&mut Universe,m:&str){assert!(matches!(m,"control"|"seated"));u.test_grains.r249_observe=true;u.test_grains.r249_seat=m=="seated";}
pub(crate) fn r249_sites(u:&Universe)->serde_json::Value{serde_json::json!(&u.test_grains.r249_sites)}
''')
with guard.open('a') as h:h.write((root/'experiments'/lab/'guard.rs').read_text())
edit(n,'packet::r247_begin(&mut s.u,&r247_mode);','packet::r247_begin(&mut s.u,&r247_mode);let r249_mode=env::var("R249_MODE").unwrap();packet::r249_begin(&mut s.u,&r249_mode);')
edit(n,'"r248":crate::lifetime::r248_bed::snapshot(),','"r249":{"mode":r249_mode,"sites":packet::r249_sites(&s.u)},"r248":crate::lifetime::r248_bed::snapshot(),')
Path('proof').mkdir();Path('proof/source').write_text('\n'.join([git('rev-parse','HEAD'),git('rev-parse','HEAD^{tree}'),git('rev-parse','HEAD^'),'93b7edf4f7578295263778ca979f2729464ee442'])+'\n')
