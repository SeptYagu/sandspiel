"""Reassemble R251 exactly. Separate global RNG consumption from genuine new sprouting."""
from pathlib import Path
import os,subprocess as sp,shutil
root=Path.cwd();old=root/'.prior239/experiments/grass-historical-packet-transfer-r239';lab='grass-seed-shared-draw-control-r252'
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
assert git('rev-parse','HEAD',cwd=root/'.prior251')=='4e61b3303e464df837b4442231c027e678c144fa' and git('rev-parse','HEAD^{tree}',cwd=root/'.prior251')=='6bf723383707af8a0e852a41a1a56bb5db5fc71d'
prev251=root/'.prior251/experiments/grass-hydrated-grain-dry-soil-r251';origfile=prev251/'prepare.py';assert git('hash-object',str(origfile))=='64c3482945bcaa573bf96e1356a2d0293e61b9b4'
shutil.copytree(prev251,root/'experiments'/'grass-hydrated-grain-dry-soil-r251')
s=origfile.read_text();assembly=s[:s.index('assert os.environ')]+s[s.index('prev244=root'):s.rindex("Path('proof').mkdir()")]
ns={};exec(compile(assembly,str(origfile),'exec'),ns);edit=ns['edit'];n=ns['n'];kern=ns['kern']
edit(kern,'pub(crate) struct Kernel {','pub(crate) struct Kernel {\n    r252_mode:u8,r252_attempts:u64,r252_zero:u64,r252_first:Option<[u64;9]>,')
edit(kern,'let chance=if u.generous_ecology(){2}else{4};\n        if u.rng.gen_range(0..chance)!=0 {return false;}','''let chance:i32=if u.generous_ecology(){2}else{4};
        if dw==0 && self.r252_mode!=0 {
            let before=u.rng.position;
            let roll=if self.r252_mode==3 {
                let key=before^(g.id as u64).rotate_left(17)^(i as u64).rotate_left(37)^u64::from(u.simulation_ticks).rotate_left(53);
                crate::SimulationRandom::new(key).gen_range(0..chance)
            } else {u.rng.gen_range(0..chance)};
            let after=u.rng.position;self.r252_attempts+=1;
            if roll==0{self.r252_zero+=1;}
            if self.r252_first.is_none(){self.r252_first=Some([u.simulation_ticks as u64,g.id as u64,g.owner as u64,i as u64,
              self.r252_mode as u64,chance as u64,roll as u64,before,after]);}
            if self.r252_mode==2 || roll!=0{return false;}
        } else if u.rng.gen_range(0..chance)!=0 {return false;}''')
with kern.open('a') as h:h.write('''
pub(crate) fn r252_begin(u:&mut Universe,m:&str){u.test_grains.r252_mode=match m{"two"=>0,"own"=>1,"shadow"=>2,"local"=>3,_=>panic!("unknown R252 mode")};}
pub(crate) fn r252_facts(u:&Universe)->serde_json::Value{let k=&u.test_grains;serde_json::json!({"attempts":k.r252_attempts,"acceptedDraws":k.r252_zero,"first":k.r252_first})}
''')
with (kern.parent/'guards.rs').open('a') as h:h.write((root/'experiments'/lab/'guard.rs').read_text())
edit(n,'packet::r251_begin(&mut s.u,&r251_mode);','packet::r251_begin(&mut s.u,&r251_mode);let r252_mode=env::var("R252_MODE").unwrap();packet::r252_begin(&mut s.u,&r252_mode);')
edit(n,'"r251":{"mode":r251_mode,','"r252":{"mode":r252_mode,"facts":packet::r252_facts(&s.u)},"r251":{"mode":r251_mode,')
Path('proof').mkdir();Path('proof/source').write_text('\n'.join([git('rev-parse','HEAD'),git('rev-parse','HEAD^{tree}'),git('rev-parse','HEAD^'),'4e61b3303e464df837b4442231c027e678c144fa'])+'\n')
