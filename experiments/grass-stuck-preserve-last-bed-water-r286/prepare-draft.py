"""R286 unlaunched historical engine assembly and narrow own-water refinement.
Run only inside a disposable exact 61683be checkout assembled from original R256 refs.
Current branch/parent and original artifact scope must still be frozen before any Actions run.
"""
from pathlib import Path
import subprocess as sp, shutil
root=Path.cwd();lab='grass-stuck-preserve-last-bed-water-r286'
git=lambda *a,cwd=root:sp.check_output(['git',*a],cwd=cwd,text=True).strip()
assert git('rev-parse','HEAD')=='61683be02216b2d00d6deaad335c28002828450e' and git('rev-parse','HEAD^{tree}')=='47c038b7266b3138aa0d4e698d39c6ee6ceb4144'
prev=root/'.prior256/experiments/grass-stuck-crowded-local-soil-r256';orig=prev/'prepare.py'
assert git('rev-parse','HEAD',cwd=root/'.prior256')=='d33af0a7e50dec606d1493e4ac26137416930a62' and git('rev-parse','HEAD^{tree}',cwd=root/'.prior256')=='3bc524973c7cb989e9d8ab05a8a74230e1e7e332' and git('hash-object',str(orig))=='742ec7862e8b1d8c2a15dfa131b255400275920b'
pins={'prior210':('682eb0e396ea8cbeb9fe4e0112adeb4a33de9a97',None),'prior95':('a62f7bfcad9c9d8728bb6f0b67302100f7f07fec',None),'prior239':('7967a4609604d0c0a9b698bb1341eff3a0eb774c','f07a7e6b093ab71e13a558f430060029bb0e62a5'),'prior243':('fc7f1f81f6743153884ed83627075e79e8abab9e','edbe037e822c8af596bc8cd16c935717a4e9b907'),'prior107':('358f5a8d2426dcfc61c10130bbddaff9187cf023',None),'prior244':('1955e237eadda659f600d84eb7cc9f3aea4092d8','42f42ee31405d2ecb3a06b14cfddea2835db098e'),'prior251':('4e61b3303e464df837b4442231c027e678c144fa','6bf723383707af8a0e852a41a1a56bb5db5fc71d'),'prior252':('f7e91115ebbaa30a3783fa06bd082a79277b3746','1ecd3d398212211d935bf789bb9d55d13cc790d5')}
for name,(commit,tree) in pins.items():
 d=root/('.'+name);assert git('rev-parse','HEAD',cwd=d)==commit
 if tree:assert git('rev-parse','HEAD^{tree}',cwd=d)==tree
# Full prior refs/trees verified by the final runner before assembly; each
# historical source is exactly as assembled in R256 (read-only isolated checkout).
shutil.copytree(prev,root/'experiments'/'grass-stuck-crowded-local-soil-r256')
s=orig.read_text();assembly=s[:s.index('assert os.environ')]+s[s.index('prev252=root'):s.rindex("Path('proof').mkdir()")]
ns={};exec(compile(assembly,str(orig),'exec'),ns);edit=ns['edit'];n=ns['n'];kern=ns['kern']
edit(kern,'pub(crate) struct Kernel {','pub(crate) struct Kernel {\n    r286_preserve:bool,r286_paid:Vec<[u64;15]>,')
edit(kern,'fn settle(&mut self,u:&mut Universe,p:Pos,g:Grain)->bool {','''fn settle(&mut self,u:&mut Universe,p:Pos,g:Grain)->bool { self.settle_with_water(u,p,g,false) }
    fn settle_with_water(&mut self,u:&mut Universe,p:Pos,g:Grain,preserve:bool)->bool {''')
edit(kern,'let dw=u8::from(bed.rb>0);\n        if dw==0 {','''// Only the already-qualified actual trapped wet crowd may spend its own W1
        // without withdrawing the sole existing W1 from its real structural bed.
        if preserve {assert!(g.w==1&&bed.rb==1&&present>1&&self.r286_preserve&&self.r256_active&&self.one_sprout_per_crowded_bed);}
        let dw=u8::from(bed.rb>0&&!preserve);
        if dw==0 && !preserve {''')
# The wet candidate keeps the original ordinary native RNG draw, not R252's
# genuinely different local dry-singleton sampler, despite paying dw==0.
edit(kern,'if dw==0 && self.r252_mode!=0 {','if dw==0 && !preserve && self.r252_mode!=0 {')
edit(kern,'if dw==0{self.r251_used.push','if dw==0&&!preserve{self.r251_used.push')
edit(kern,'let paid=self.settle(u,p,g);self.one_sprout_per_crowded_bed=was;','''let preserve=self.r286_preserve&&g.w==1&&bed.rb==1;
        let paid=self.settle_with_water(u,p,g,preserve);self.one_sprout_per_crowded_bed=was;''')
edit(kern,'self.r256_paid.push(([t as u64,g.id as u64,pay.1 as u64,g.owner as u64,i as u64,j as u64,present as u64,bed.ra as u64,u.cells[j].ra as u64,bed.rb as u64,u.cells[j].rb as u64,pre,u.rng.position],ids));','''self.r256_paid.push(([t as u64,g.id as u64,pay.1 as u64,g.owner as u64,i as u64,j as u64,present as u64,bed.ra as u64,u.cells[j].ra as u64,bed.rb as u64,u.cells[j].rb as u64,pre,u.rng.position],ids));
        if preserve {
            let plantw=botany::water(u.cells[i].rb);
            assert_eq!((g.w,plantw,bed.rb,u.cells[j].rb),(1,1,1,1));assert_eq!(bed.ra,u.cells[j].ra+1);
            self.r286_paid.push([t as u64,g.id as u64,pay.1 as u64,g.owner as u64,i as u64,j as u64,present as u64,g.w as u64,plantw as u64,bed.ra as u64,u.cells[j].ra as u64,bed.rb as u64,u.cells[j].rb as u64,pre,u.rng.position]);
        }''')
with kern.open('a')as h:h.write('''
pub(crate) fn r286_begin(u:&mut Universe,m:&str){u.test_grains.r286_preserve=match m{"stuck"=>false,"preserve"=>true,_=>panic!("unknown R286 policy")};}
pub(crate) fn r286_facts(u:&Universe,m:&str)->serde_json::Value{serde_json::json!({"mode":m,"paid":u.test_grains.r286_paid})}
''')
with (kern.parent/'guards.rs').open('a')as f:f.write((root/'experiments'/lab/'guard.rs').read_text())
edit(n,'packet::r256_begin(&mut s.u,&r256_mode);','packet::r256_begin(&mut s.u,&r256_mode);let r286_mode=env::var("R286_MODE").unwrap();packet::r286_begin(&mut s.u,&r286_mode);')
edit(n,'"r256":{"mode":r256_mode,','"r286":packet::r286_facts(&s.u,&r286_mode),"r256":{"mode":r256_mode,')
