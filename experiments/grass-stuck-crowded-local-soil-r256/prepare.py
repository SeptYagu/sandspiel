"""Reassemble R252 exactly; distinguish a food grain that can move from one truly pinned at a payable bed."""
from pathlib import Path
import os,subprocess as sp,shutil
root=Path.cwd();old=root/'.prior239/experiments/grass-historical-packet-transfer-r239';lab='grass-stuck-crowded-local-soil-r256'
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
prev252=root/'.prior252/experiments/grass-seed-shared-draw-control-r252';origfile=prev252/'prepare.py';assert git('hash-object',str(origfile))=='78cf3a6c44ab8b9e008d67e2f131a400977299e7'
shutil.copytree(prev252,root/'experiments'/'grass-seed-shared-draw-control-r252')
s=origfile.read_text();assembly=s[:s.index('assert os.environ')]+s[s.index('prev251=root'):s.rindex("Path('proof').mkdir()")]
ns={};exec(compile(assembly,str(origfile),'exec'),ns);edit=ns['edit'];n=ns['n'];kern=ns['kern']
edit(kern,'pub(crate) struct Kernel {','pub(crate) struct Kernel {\n    r256_watch:bool,r256_active:bool,r256_ready:BTreeMap<usize,[u64;8]>,r256_paid:Vec<([u64;13],Vec<[usize;3]>)>,r256_bite:Vec<[i64;15]>,')
edit(kern,'        }\n        self.slide_husks(u);','''            if self.r256_watch {self.r256_after_transport(u,old,g);}
        }
        self.slide_husks(u);''')
edit(kern,'let Some(g)=self.grains.remove(&p) else {return false;};','''if self.r256_watch{if let Some(&before)=self.grains.get(&p){let row=self.r256_posture(u,p,before);self.r256_bite.push(row);}}
        let Some(g)=self.grains.remove(&p) else {return false;};''')
with kern.open('a') as f:f.write('''
impl Kernel {
    // Called only at the end of normal movement for this particular actual old slot.
    // No observer ever moves a sibling or issues an uncommitted main-stream random draw.
    fn r256_after_transport(&mut self,u:&mut Universe,p:Pos,g:Grain) {
        if !self.r256_watch || p.1%2==0 || self.grains.get(&p)!=Some(&g) {return;}
        let i=Self::grid(u,p);let h=u.height as usize;let y=i%h;
        if u.cells[i].species!=Species::Empty || y+1>=h {return;}
        let present=self.density(u,i);if present<2 {return;}
        let j=i+1;let bed=u.cells[j];
        if bed.species!=Species::Soil||bed.ra==0||bed.rb==0||u.temperatures[j]<=0||
           !(botany::TEMP_MIN..=botany::TEMP_MAX).contains(&u.temperatures[i])||
           crate::sprout::cover_blocker(u,i,y)!=0 {return;}
        // The original routine tries downward, diagonal and outward movement before this hook.
        // Independently require there is no remaining legal native move, including the same-level entrance to a diagonal.
        let below=(p.0,p.1+1);
        if Self::air(u,below)&&!self.occupied(&below){return;}
        let sides=[p.0.checked_sub(1),p.0.checked_add(1)];
        if sides.iter().flatten().any(|&x|{let v=(x,p.1+1);Self::air(u,v)&&Self::air(u,(x,p.1))&&!self.occupied(&v)}){return;}
        let side=sides[p.0%2];if let Some(x)=side {let v=(x,p.1);if Self::air(u,v)&&!self.occupied(&v){return;}}
        let t=u.simulation_ticks;let pre=u.rng.position;self.r256_ready.entry(g.id).or_insert([t as u64,g.id as u64,g.owner as u64,i as u64,j as u64,present as u64,bed.rb as u64,bed.ra as u64]);
        if !self.r256_active{return;}
        let mut look=u.rng.clone();let chance:i32=if u.generous_ecology(){2}else{4};if look.gen_range(0..chance)!=0{return;}
        let x=(i/h)*2;let y=(i%h)*2;let siblings:Vec<_>=[(x,y),(x+1,y),(x,y+1),(x+1,y+1)].iter().filter(|&&pt|pt!=p)
            .filter_map(|pt|self.grains.get(pt).map(|k|(*pt,*k))).collect();
        assert_eq!(siblings.len()+1,present);
        let was=self.one_sprout_per_crowded_bed;self.one_sprout_per_crowded_bed=true;
        let paid=self.settle(u,p,g);self.one_sprout_per_crowded_bed=was;
        assert!(paid);assert_eq!(u.rng.position,look.position);assert_ne!(pre,u.rng.position);
        assert!(siblings.iter().all(|(pt,k)|self.grains.get(pt)==Some(k)));let pay=self.settled.last().unwrap();
        assert_eq!((pay.0,pay.2,pay.3,pay.4),(g.id,t,i,j));let ids=siblings.iter().map(|(pt,k)|[pt.0,pt.1,k.id]).collect();
        self.r256_paid.push(([t as u64,g.id as u64,pay.1 as u64,g.owner as u64,i as u64,j as u64,present as u64,bed.ra as u64,u.cells[j].ra as u64,bed.rb as u64,u.cells[j].rb as u64,pre,u.rng.position],ids));
    }

    fn r256_posture(&self,u:&Universe,p:Pos,g:Grain)->[i64;15] {
        let i=Self::grid(u,p);let h=u.height as usize;let y=i%h;
        let (s,a,b,t)=if y+1<h{let v=u.cells[i+1];(v.species as i64,v.ra as i64,v.rb as i64,u.temperatures[i+1] as i64)}else{(-1,-1,-1,-99)};
        let c=if y+1<h && u.cells[i].species==Species::Empty {crate::sprout::cover_blocker(u,i,y) as i64}else{-1};
        [u.simulation_ticks as i64,g.id as i64,g.owner as i64,g.born as i64,p.0 as i64,p.1 as i64,u.cells[i].species as i64,
           s,a,b,t,self.density(u,i) as i64,g.w as i64,u.temperatures[i] as i64,c]
    }
}
pub(crate) fn r256_begin(u:&mut Universe,m:&str){let k=&mut u.test_grains;k.r256_watch=true;k.r256_active=match m{"normal"=>false,"stuck"=>true,_=>panic!("unknown policy")};}
pub(crate) fn r256_facts(u:&Universe)->serde_json::Value{let k=&u.test_grains;serde_json::json!({"speciesCodes":{"Empty":Species::Empty as u8,"Soil":Species::Soil as u8,"Organic":Species::Organic as u8,"Plant":Species::Plant as u8,"Water":Species::Water as u8,"Wall":Species::Wall as u8},"firstReady":k.r256_ready.values().collect::<Vec<_>>(),"paid":k.r256_paid,"eaten":k.r256_bite,"endBank":k.grains.iter().map(|(&p,&g)|k.r256_posture(u,p,g)).collect::<Vec<_>>()})}
''')
with (kern.parent/'guards.rs').open('a') as h:h.write((root/'experiments'/lab/'guard.rs').read_text())
edit(n,'packet::r252_begin(&mut s.u,&r252_mode);','packet::r252_begin(&mut s.u,&r252_mode);let r256_mode=env::var("R256_MODE").unwrap();packet::r256_begin(&mut s.u,&r256_mode);')
edit(n,'"r252":{"mode":r252_mode,','"r256":{"mode":r256_mode,"facts":packet::r256_facts(&s.u)},"r252":{"mode":r252_mode,')
Path('proof').mkdir();Path('proof/source').write_text('\n'.join([git('rev-parse','HEAD'),git('rev-parse','HEAD^{tree}'),git('rev-parse','HEAD^'),'f7e91115ebbaa30a3783fa06bd082a79277b3746'])+'\n')
