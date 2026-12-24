"""Reassemble exact R256; allocate its admitted wet, physically trapped seed lottery to a deterministic local stream."""
from pathlib import Path
import os,subprocess as sp,shutil
root=Path.cwd();old=root/'.prior239/experiments/grass-historical-packet-transfer-r239';lab='grass-crowded-seed-local-stream-r258'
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
assert git('rev-parse','HEAD',cwd=root/'.prior252')=='f7e91115ebbaa30a3783fa06bd082a79277b3746' and git('rev-parse','HEAD^{tree}',cwd=root/'.prior252')=='1ecd3d398212211d935bf789bb9d55d13cc790d5'
assert git('rev-parse','HEAD',cwd=root/'.prior256')=='d33af0a7e50dec606d1493e4ac26137416930a62' and git('rev-parse','HEAD^{tree}',cwd=root/'.prior256')=='3bc524973c7cb989e9d8ab05a8a74230e1e7e332'
prev256=root/'.prior256/experiments/grass-stuck-crowded-local-soil-r256';origfile=prev256/'prepare.py';assert git('hash-object',str(origfile))=='742ec7862e8b1d8c2a15dfa131b255400275920b'
shutil.copytree(prev256,root/'experiments'/'grass-stuck-crowded-local-soil-r256')
s=origfile.read_text();assembly=s[:s.index('assert os.environ')]+s[s.index('prev252=root'):s.rindex("Path('proof').mkdir()")]
ns={};exec(compile(assembly,str(origfile),'exec'),ns);edit=ns['edit'];n=ns['n'];kern=ns['kern']
edit(kern,'pub(crate) struct Kernel {','pub(crate) struct Kernel {\n    r258_watch:bool,r258_private:bool,r258_position:Option<u64>,r258_draws:Vec<[u64;12]>,')
edit(kern,'fn settle(&mut self,u:&mut Universe,p:Pos,g:Grain)->bool {','''fn settle(&mut self,u:&mut Universe,p:Pos,g:Grain)->bool { self.settle_admitted(u,p,g,None) }
    fn settle_admitted(&mut self,u:&mut Universe,p:Pos,g:Grain,candidate_pre:Option<u64>)->bool {''')
edit(kern,'} else if u.rng.gen_range(0..chance)!=0 {return false;}','''} else if candidate_pre.is_none() {
            if u.rng.gen_range(0..chance)!=0{return false;}
        } else {
            assert!(self.r258_watch&&self.r258_private&&self.one_sprout_per_crowded_bed&&present>1&&bed.rb>0);
            assert_eq!(candidate_pre,Some(u.rng.position));
        }''')
edit(kern,'let mut look=u.rng.clone();let chance:i32=if u.generous_ecology(){2}else{4};if look.gen_range(0..chance)!=0{return;}','''let chance:i32=if u.generous_ecology(){2}else{4};
        let seed_stream=if self.r258_private{self.r258_position.unwrap_or(pre)}else{pre};
        let mut look=if self.r258_private{crate::SimulationRandom::new(seed_stream)}else{u.rng.clone()};
        let roll:i32=look.gen_range(0..chance);let next=look.position;assert_ne!(seed_stream,next);
        if self.r258_private{self.r258_position=Some(next);}
        if self.r258_watch {self.r258_draws.push([t as u64,g.id as u64,g.owner as u64,i as u64,j as u64,present as u64,pre,seed_stream,next,chance as u64,roll as u64,u.rng.position]);}
        if roll!=0{return;}''')
edit(kern,'let paid=self.settle(u,p,g);self.one_sprout_per_crowded_bed=was;','''let paid=if self.r258_private{self.settle_admitted(u,p,g,Some(pre))}else{self.settle(u,p,g)};self.one_sprout_per_crowded_bed=was;''')
edit(kern,'assert!(paid);assert_eq!(u.rng.position,look.position);assert_ne!(pre,u.rng.position);','''assert!(paid);assert_eq!(u.rng.position,if self.r258_private{pre}else{look.position});
        if self.r258_watch{self.r258_draws.last_mut().unwrap()[11]=u.rng.position;}''')
with kern.open('a') as f:f.write('''
pub(crate) fn r258_begin(u:&mut Universe,m:&str){let k=&mut u.test_grains;k.r258_watch=true;k.r258_private=match m{"global"=>false,"local"=>true,_=>panic!("unknown R258 mode")};}
pub(crate) fn r258_facts(u:&Universe)->serde_json::Value{let k=&u.test_grains;serde_json::json!({"attempts":k.r258_draws,"lastPrivate":k.r258_position})}
''')
with (kern.parent/'guards.rs').open('a') as h:h.write((root/'experiments'/lab/'guard.rs').read_text())
edit(n,'packet::r256_begin(&mut s.u,&r256_mode);','packet::r256_begin(&mut s.u,&r256_mode);let r258_mode=env::var("R258_MODE").unwrap();packet::r258_begin(&mut s.u,&r258_mode);')
edit(n,'"r256":{"mode":r256_mode,','"r258":{"mode":r258_mode,"facts":packet::r258_facts(&s.u)},"r256":{"mode":r256_mode,')
Path('proof').mkdir();Path('proof/source').write_text('\n'.join([git('rev-parse','HEAD'),git('rev-parse','HEAD^{tree}'),git('rev-parse','HEAD^'),'d33af0a7e50dec606d1493e4ac26137416930a62'])+'\n')
