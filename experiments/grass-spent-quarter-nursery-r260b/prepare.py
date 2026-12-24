"""Reassemble exact R258 without tuning or altering any ecological mechanism."""
from pathlib import Path
import os,subprocess as sp,shutil
root=Path.cwd();old=root/'.prior239/experiments/grass-historical-packet-transfer-r239';lab='grass-spent-quarter-nursery-r260b'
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
assert git('rev-parse','HEAD',cwd=root/'.prior258')=='44277be2623a9c5761a631990fe1f306a6d59273' and git('rev-parse','HEAD^{tree}',cwd=root/'.prior258')=='3e3bf0623a9d93a3e09d4176b146e2d5310df565'
assert git('rev-parse','HEAD',cwd=root/'.prior259')=='c3b520de05b51662b4a6b60e9843114d9cc4e216' and git('rev-parse','HEAD^{tree}',cwd=root/'.prior259')=='b35b08080f71d1cb0ae5b4e9d55b6b7cf4b0d300'
prev259=root/'.prior259/experiments/grass-four-unseen-terrain-holdouts-r259';origfile=prev259/'prepare.py';assert git('hash-object',str(origfile))=='6ab4d0657136c3a97534e14102231da3f735ec52'
shutil.copytree(prev259,root/'experiments'/'grass-four-unseen-terrain-holdouts-r259')
s=origfile.read_text();assembly=s[:s.index('assert os.environ')]+s[s.index('prev258=root'):s.rindex("Path('proof').mkdir()")]
ns={};exec(compile(assembly,str(origfile),'exec'),ns);edit=ns['edit'];n=ns['n'];kern=ns['kern']
edit(kern,'pub(crate) struct Kernel {','pub(crate) struct Kernel {\n    r260_on:bool,r260_watch:bool,r260_first:BTreeMap<usize,[u64;10]>,r260_recycled:Vec<([u64;16],Vec<[u64;6]>)>,')
edit(kern,'if bed.species!=Species::Soil||bed.ra==0||u.temperatures[j]<=0||','if bed.species!=Species::Soil||u.temperatures[j]<=0||')
edit(kern,'let dw=u8::from(bed.rb>0);','''let recycled=bed.ra==0;
        let mut payments=Vec::new();
        if recycled {
            if !self.r260_watch || present!=1 || p.1%2!=1 || bed.rb==0 {return false;}
            if y>0 && !matches!(u.cells[i-1].species,Species::Empty|Species::Steam|Species::Cloud|Species::Gas) {return false;}
            let (actual,orig)=self.r260_shells(u,i);
            self.r260_first.entry(g.id).or_insert([u.simulation_ticks as u64,g.id as u64,g.owner as u64,i as u64,j as u64,actual as u64,g.w as u64,bed.rb as u64,p.0 as u64,p.1 as u64]);
            // Four already-spent quarters belong to the native soil recycler; no fallback replacement.
            if actual!=3||!self.r260_on{return false;}
            payments=orig;
        }
        let dw=u8::from(bed.rb>0);''')
edit(kern,'} else if candidate_pre.is_none() {','''} else if recycled {
            assert!(candidate_pre.is_none() && present==1 && dw==1);
            let shell_key=u.rng.position^(i as u64).rotate_left(27)^u64::from(g.born).rotate_left(9)^u64::from(u.simulation_ticks).rotate_left(43);
            if crate::SimulationRandom::new(shell_key).gen_range(0..chance)!=0 {return false;}
        } else if candidate_pre.is_none() {''')
edit(kern,'u.cells[j].ra-=1;u.cells[j].rb-=dw;','if !recycled {u.cells[j].ra-=1;} u.cells[j].rb-=dw;')
edit(kern,'self.record_dead(u,g,p,Outcome::Germinated,0);','''self.record_dead(u,g,p,Outcome::Germinated,0);
        let mut debits=Vec::new();
        if recycled {
            // Directly retain this actual seed's structural quarter in the emerging plant.
            // record_dead has just added that one, without returning any of the seed's live water.
            let q=self.husks.get_mut(&p).unwrap();assert!(q.q>=1);q.q-=1;
            for (at,prepaid) in payments {
                let h=self.husks.get_mut(&at).unwrap();let prior=h.q;let water=h.w;
                assert_eq!(prior,prepaid);h.q-=prepaid;
                debits.push([at.0 as u64,at.1 as u64,prior as u64,h.q as u64,water as u64,h.w as u64]);
            }
            assert_eq!(debits.iter().map(|r|r[2]-r[3]).sum::<u64>(),3);
        }''')
edit(kern,'self.settled.push((g.id,child,','''if recycled {self.r260_recycled.push(([u.simulation_ticks as u64,g.id as u64,child as u64,g.owner as u64,p.0 as u64,p.1 as u64,i as u64,j as u64,
            bed.ra as u64,u.cells[j].ra as u64,bed.rb as u64,u.cells[j].rb as u64,g.w as u64,botany::water(u.cells[i].rb) as u64,u.cells[i].ra as u64,u.temperatures[j] as u64],debits));}
        self.settled.push((g.id,child,''')
with kern.open('a') as f:f.write('''
impl Kernel {
 fn r260_shells(&self,u:&Universe,i:usize)->(u32,Vec<(Pos,u32)>) {
    let h=u.height as usize;let x=2*(i/h);let y=2*(i%h);
    let mut residues=Vec::new();let mut total=0u32;
    for dx in 0..2 {for dy in 0..4 {let p=(x+dx,y+dy);
        if let Some(h)=self.husks.get(&p) {if h.q!=0{residues.push((p,h.q));total+=h.q;}}
    }} (total,residues)
 }
}
pub(crate) fn r260_begin(u:&mut Universe,m:&str){let k=&mut u.test_grains;k.r260_watch=true;k.r260_on=match m{"standard"=>false,"residue"=>true,_=>panic!("unknown R260 mode")};}
pub(crate) fn r260_facts(u:&Universe)->serde_json::Value{let k=&u.test_grains;serde_json::json!({"firstWetDepletedSingleton":k.r260_first.values().collect::<Vec<_>>(),"paid":k.r260_recycled})}
''')
with (kern.parent/'guards.rs').open('a') as f:f.write((root/'experiments'/lab/'guard.rs').read_text())
edit(n,'packet::r258_begin(&mut s.u,&r258_mode);','packet::r258_begin(&mut s.u,&r258_mode);let r260_mode=env::var("R260_MODE").unwrap();packet::r260_begin(&mut s.u,&r260_mode);')
edit(n,'"r258":{"mode":r258_mode,','"r260":{"mode":r260_mode,"facts":packet::r260_facts(&s.u)},"r258":{"mode":r258_mode,')

Path('proof').mkdir();Path('proof/source').write_text('\n'.join([git('rev-parse','HEAD'),git('rev-parse','HEAD^{tree}'),git('rev-parse','HEAD^'),'c3b520de05b51662b4a6b60e9843114d9cc4e216'])+'\n')
