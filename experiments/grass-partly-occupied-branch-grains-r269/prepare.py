"""Reassemble exact R258 without tuning or altering any ecological mechanism."""
from pathlib import Path
import os,subprocess as sp,shutil
root=Path.cwd();old=root/'.prior239/experiments/grass-historical-packet-transfer-r239';lab='grass-partly-occupied-branch-grains-r269'
def git(*a,cwd=root):return sp.check_output(['git',*a],cwd=cwd,text=True).strip()
assert os.environ['GITHUB_REPOSITORY']=='SeptYagu/sandspiel' and os.environ['GITHUB_REF']=='refs/heads/dot/test-'+lab
assert git('rev-parse','HEAD')==os.environ['GITHUB_SHA'] and git('rev-parse','HEAD^')=='6629b867044450bc7630dbc12277e7fe2697aec1' and git('rev-parse','HEAD^^{tree}')=='b2311f52fa1547fd9709ba0f71d0fa23eb25032e'
assert git('rev-parse','HEAD^:crate')=='e639cbf0f610efa50dd19d615dcb5c929e7cfdba' and git('rev-parse','HEAD^:js')=='ec8d0c2577eb73cfd2ed3e116af4242a173da033'
paths=['.github/workflows/'+lab+'.yml']+['experiments/'+lab+'/'+n for n in ['PREREG.md','prepare.py','compare.py','run.sh','module.rs','guard.rs']]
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
assert git('rev-parse','HEAD',cwd=root/'.prior261')=='858910951beebb6cde1c8bb04cebe96d4e3c6588' and git('rev-parse','HEAD^{tree}',cwd=root/'.prior261')=='d4b293881ebff4d08c7a5e72964aacdc074496bb'
assert git('rev-parse','HEAD',cwd=root/'.prior265')=='2439c7c0bbadd76fbd69a4860bb6461e04ecea94' and git('rev-parse','HEAD^{tree}',cwd=root/'.prior265')=='232c75f5f54272a7e27113083a8c85036ff3007b'
prev265=root/'.prior265/experiments/grass-airborne-physical-grain-wind-r265';origfile=prev265/'prepare.py';assert git('hash-object',str(origfile))=='7c4d3a2415f21c4b20afb43d7e90be0ce805eb61'
shutil.copytree(prev265,root/'experiments'/prev265.name)
s=origfile.read_text();assembly=s[:s.index('assert os.environ')]+s[s.index('prev261=root'):s.rindex("Path('proof').mkdir()")]
ns={};exec(compile(assembly,str(origfile),'exec'),ns);edit=ns['edit'];n=ns['n'];b=root/'crate/src/botany.rs';k=root/'crate/src/lifetime/seed_grains_r70/mod.rs'
edit(k,'pub(crate) struct Kernel {','pub(crate) struct Kernel {\n    r269_mode:u8,r269_visits:[u64;4],r269_parents:BTreeMap<usize,[u64;4]>,r269_births:Vec<R269Birth>,')
with k.open('a')as f:f.write((root/'experiments'/lab/'module.rs').read_text())
with (k.parent/'guards.rs').open('a')as f:f.write((root/'experiments'/lab/'guard.rs').read_text())
edit(k,'u.test_grains.born.iter().any(|b|b.4.contains(&id))','u.test_grains.born.iter().any(|b|b.4.contains(&id))||u.test_grains.r269_births.iter().any(|b|b.ids.contains(&id))')
edit(k,'"realBirths":k.born.len()*4,','"realBirths":k.born.len()*4+k.r269_births.iter().map(|b|b.ids.len()).sum::<usize>(),')
edit(b,'''                }
            }
            u.cells[i].ra=e;u.cells[i].rb=pack(a,n);
        },
        Species::Fungus=>{''','''                } else {
                    #[cfg(test)] {
                        let chance=(if generous{if season==super::climate::Season::Autumn{1}else{2}}else if season==super::climate::Season::Autumn{2}else{4})*if matches!(stage,Stage::Old){2}else{1};
                        super::lifetime::seed_grains_r70::r269_branch(u,i,[ns[3],ns[1],ns[2]],&mut a,&mut n,&mut e,matches!(stage,Stage::Mature|Stage::Old),if generous{77}else{85},chance);
                    }
                }
            }
            u.cells[i].ra=e;u.cells[i].rb=pack(a,n);
        },
        Species::Fungus=>{''')
edit(n,'packet::r265_begin(&mut s.u,&r265_mode);','packet::r265_begin(&mut s.u,&r265_mode);let r269_mode=env::var("R269_MODE").unwrap();packet::r269_begin(&mut s.u,&r269_mode);')
edit(n,'let mut own_age7=BTreeMap::new();','let mut own_age7=BTreeMap::new();let mut r269_second_age7=BTreeMap::new();')
edit(n,'        let actual_animal=|k:Species|','''        for (id,r) in t.records.iter().enumerate(){
            if r.species!=Plant||r.arrival||r.finish.is_some()||!(7*DAY..8*DAY).contains(&(tick-r.birth)){continue;}
            if r.parent.is_some_and(|seed|{
                let s=&t.records[seed];
                s.species==Seed&&!s.arrival&&s.parent.is_some_and(|p|{
                    let mom=&t.records[p];mom.species==Plant&&!mom.arrival&&mom.parent.is_some_and(|a|direct(a))
                })
            }){assert!(r269_second_age7.insert(id,(rooted.contains(&id),food.contains(&id),tick)).is_none());}
        }
        let actual_animal=|k:Species|''')
edit(n,'"r265":{"mode":r265_mode,','"r269":{"mode":r269_mode,"facts":packet::r269_facts(&s.u),"G2Own7":r269_second_age7},"r265":{"mode":r265_mode,')
Path('proof').mkdir();Path('proof/source').write_text('\n'.join([git('rev-parse','HEAD'),git('rev-parse','HEAD^{tree}'),git('rev-parse','HEAD^'),'2439c7c0bbadd76fbd69a4860bb6461e04ecea94'])+'\n')
