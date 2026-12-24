"""Reassemble R252 exactly; test the genuine shallow-soil boundary on physical seed bodies."""
from pathlib import Path
import os,subprocess as sp,shutil
root=Path.cwd();old=root/'.prior239/experiments/grass-historical-packet-transfer-r239';lab='grass-shallow-buried-paid-emergence-r257'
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
edit(kern,'pub(crate) struct Kernel {','pub(crate) struct Kernel {\n    r257_watch:bool,r257_active:bool,r257_enter:BTreeMap<usize,[i64;14]>,r257_ready:BTreeMap<usize,[i64;14]>,r257_paid:Vec<[u64;16]>,')
edit(kern,'if self.r256_watch {self.r256_after_transport(u,old,g);}','if self.r256_watch {self.r256_after_transport(u,old,g);}\n            if self.r257_watch {self.r257_shallow_sprout(u,old,g);}')
with kern.open('a') as f:f.write('''
impl Kernel {
    fn r257_shallow_sprout(&mut self,u:&mut Universe,p:Pos,g:Grain) {
        if !self.r257_watch||p.1==0||p.1%2!=0||self.grains.get(&p)!=Some(&g){return;}
        let j=Self::grid(u,p);let h=u.height as usize;let bed=u.cells[j];if j%h==0||bed.species!=Species::Soil{return;}
        let q=(p.0,p.1-1);let i=Self::grid(u,q);assert_eq!(i+1,j);let y=i%h;let occupancy=self.density(u,i);let host=u.cells[i].species;
        let cover=if host==Species::Empty{crate::sprout::cover_blocker(u,i,y) as i64}else{-1};
        let t=u.simulation_ticks;let cfg=[i64::from(t),g.id as i64,g.owner as i64,p.0 as i64,p.1 as i64,j as i64,i as i64,i64::from(bed.ra),i64::from(bed.rb),i64::from(u.temperatures[j]),host as i64,i64::from(u.temperatures[i]),occupancy as i64,cover];
        self.r257_enter.entry(g.id).or_insert(cfg);
        if host!=Species::Empty||occupancy!=0||bed.ra==0||bed.rb==0||u.temperatures[j]<=0||!(botany::TEMP_MIN..=botany::TEMP_MAX).contains(&u.temperatures[i])||cover!=0{return;}
        self.r257_ready.entry(g.id).or_insert(cfg);
        if !self.r257_active{return;}
        let pre=u.rng.position;let mut look=u.rng.clone();let chance:i32=if u.generous_ecology(){2}else{4};
        if look.gen_range(0..chance)!=0{return;}
        // Directly adjoining half-cell, only as an inseparable part of an actual successful conventional germination.
        assert_eq!(self.grains.remove(&p),Some(g));assert!(self.grains.insert(q,g).is_none());self.trace_move(g.id,p,q);
        assert!(self.settle(u,q,g));let at=self.settled.last().unwrap();
        assert_eq!((at.0,at.2,at.3,at.4),(g.id,t,i,j));assert_eq!(u.rng.position,look.position);assert_ne!(u.rng.position,pre);
        assert_eq!((at.5-at.6,at.7-at.8),(1,1));assert_eq!(u.cells[j].species,Species::Soil);
        assert_eq!((u.cells[i].species,u.cells[i].ra,botany::water(u.cells[i].rb)),(Species::Plant,g.e,g.w+1));
        self.r257_paid.push([t as u64,g.id as u64,at.1 as u64,g.owner as u64,p.0 as u64,p.1 as u64,q.0 as u64,q.1 as u64,i as u64,j as u64,at.5 as u64,at.6 as u64,at.7 as u64,at.8 as u64,pre,u.rng.position]);
    }
}
pub(crate) fn r257_begin(u:&mut Universe,m:&str){let k=&mut u.test_grains;k.r257_watch=true;k.r257_active=match m{"stock"=>false,"shallow"=>true,_=>panic!("unknown policy")};}
pub(crate) fn r257_facts(u:&Universe)->serde_json::Value{let k=&u.test_grains;serde_json::json!({"physicallyEntered":k.r257_enter.values().collect::<Vec<_>>(),"firstReady":k.r257_ready.values().collect::<Vec<_>>(),"paid":k.r257_paid})}

''')
with (kern.parent/'guards.rs').open('a') as h:h.write((root/'experiments'/lab/'guard.rs').read_text())
edit(n,'packet::r256_begin(&mut s.u,&r256_mode);','packet::r256_begin(&mut s.u,&r256_mode);let r257_mode=env::var("R257_MODE").unwrap();packet::r257_begin(&mut s.u,&r257_mode);')
edit(n,'"r256":{"mode":r256_mode,','"r257":{"mode":r257_mode,"facts":packet::r257_facts(&s.u)},"r256":{"mode":r256_mode,')
Path('proof').mkdir();Path('proof/source').write_text('\n'.join([git('rev-parse','HEAD'),git('rev-parse','HEAD^{tree}'),git('rev-parse','HEAD^'),'d33af0a7e50dec606d1493e4ac26137416930a62'])+'\n')
