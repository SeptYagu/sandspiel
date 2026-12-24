"""Reassemble exact R258 without tuning or altering any ecological mechanism."""
from pathlib import Path
import os,subprocess as sp,shutil
root=Path.cwd();old=root/'.prior239/experiments/grass-historical-packet-transfer-r239';lab='grass-airborne-physical-grain-wind-r265'
def git(*a,cwd=root):return sp.check_output(['git',*a],cwd=cwd,text=True).strip()
assert os.environ['GITHUB_REPOSITORY']=='SeptYagu/sandspiel' and os.environ['GITHUB_REF']=='refs/heads/dot/test-'+lab
assert git('rev-parse','HEAD')==os.environ['GITHUB_SHA'] and git('rev-parse','HEAD^')=='61683be02216b2d00d6deaad335c28002828450e' and git('rev-parse','HEAD^^{tree}')=='47c038b7266b3138aa0d4e698d39c6ee6ceb4144'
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
prev261=root/'.prior261/experiments/grass-one-water-head-energy-division-r261';origfile=prev261/'prepare.py';assert git('hash-object',str(origfile))=='c98bceb01395585edc6491e2c32f0200bf4eaab6'
shutil.copytree(prev261,root/'experiments'/prev261.name)
s=origfile.read_text();assembly=s[:s.index('assert os.environ')]+s[s.index('prev259=root'):s.rindex("Path('proof').mkdir()")]
ns={};exec(compile(assembly,str(origfile),'exec'),ns);edit=ns['edit'];n=ns['n'];k=root/'crate/src/lifetime/seed_grains_r70/mod.rs'
edit(k,'pub(crate) struct Kernel {','pub(crate) struct Kernel {\n    r265_mode:u8,r265_bins:[u64;5],r265_open:u64,r265_rows:BTreeMap<usize,[i64;16]>,')
edit(k,'if Self::air(u,down)&&!self.occupied(&down) {','if Self::air(u,down)&&!self.occupied(&down) {\n                let down=self.r265_fall(u,old,down,g);')
with k.open('a') as z:z.write((root/'experiments'/lab/'module.rs').read_text())
with (k.parent/'guards.rs').open('a') as z:z.write((root/'experiments'/lab/'guard.rs').read_text())
edit(n,'packet::r261_begin(&mut s.u,&r261_mode);','packet::r261_begin(&mut s.u,&r261_mode);let r265_mode=env::var("R265_MODE").unwrap();packet::r265_begin(&mut s.u,&r265_mode);')
edit(n,'let report=json!({','let g1_ids:BTreeSet<usize>=children.iter().map(|r|r[0].as_u64().unwrap() as usize).collect();\n    let mut s2_ids=BTreeSet::new();\n    let g2_seed:Vec<_>=t.records.iter().enumerate().filter_map(|(id,r)|{\n      if r.species!=Seed||r.arrival||!r.parent.is_some_and(|p|g1_ids.contains(&p)){return None;}\n      let mom=r.parent.unwrap();let a=&t.records[mom];assert!(r.birth>=a.birth&&a.finish.is_none_or(|(z,_)|r.birth<=z));\n      assert!(s2_ids.insert(id));Some(json!([id,mom,r.birth,r.finish]))\n    }).collect();\n    let g2_grass:Vec<_>=t.records.iter().enumerate().filter_map(|(id,r)|{\n      if r.species!=Plant||r.arrival||!r.parent.is_some_and(|p|s2_ids.contains(&p)){return None;}\n      let seed=r.parent.unwrap();assert_eq!(t.records[seed].finish,Some((r.birth,Outcome::Germinated)));\n      Some(json!([id,seed,r.birth,r.finish]))\n    }).collect();\n    let report=json!({')
edit(n,'"r261":{"mode":r261_mode,','"r265":{"mode":r265_mode,"facts":packet::r265_facts(&s.u),"G2Seeds":g2_seed,"G2Grasses":g2_grass},"r261":{"mode":r261_mode,')
Path('proof').mkdir();Path('proof/source').write_text('\n'.join([git('rev-parse','HEAD'),git('rev-parse','HEAD^{tree}'),git('rev-parse','HEAD^'),'858910951beebb6cde1c8bb04cebe96d4e3c6588'])+'\n')
