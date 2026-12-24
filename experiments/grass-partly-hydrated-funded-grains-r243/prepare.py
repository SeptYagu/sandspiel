"""Rebuild the exact R239 test-only assembly before changing only the minimum water carried by a fully paid group of four."""
from pathlib import Path
import os,subprocess as sp
root=Path.cwd();old=root/'.prior239/experiments/grass-historical-packet-transfer-r239';lab='grass-partly-hydrated-funded-grains-r243'
def git(*a,cwd=root):return sp.check_output(['git',*a],cwd=cwd,text=True).strip()
assert os.environ['GITHUB_REPOSITORY']=='SeptYagu/sandspiel' and os.environ['GITHUB_REF']=='refs/heads/dot/test-'+lab
assert git('rev-parse','HEAD')==os.environ['GITHUB_SHA'] and git('rev-parse','HEAD^')=='61683be02216b2d00d6deaad335c28002828450e' and git('rev-parse','HEAD^^{tree}')=='47c038b7266b3138aa0d4e698d39c6ee6ceb4144'
paths=['.github/workflows/'+lab+'.yml']+['experiments/'+lab+'/'+n for n in ['PREREG.md','prepare.py','compare.py','run.sh','hydration.rs','guard.rs']]
assert git('diff','--name-status','HEAD^','HEAD').splitlines()==['A\t'+n for n in sorted(paths)]
assert git('rev-parse','HEAD',cwd=root/'.prior239')=='7967a4609604d0c0a9b698bb1341eff3a0eb774c' and git('rev-parse','HEAD^{tree}',cwd=root/'.prior239')=='f07a7e6b093ab71e13a558f430060029bb0e62a5'
assert git('rev-parse','HEAD',cwd=root/'.prior95')=='a62f7bfcad9c9d8728bb6f0b67302100f7f07fec' and git('rev-parse','HEAD',cwd=root/'.prior210')=='682eb0e396ea8cbeb9fe4e0112adeb4a33de9a97'
origfile=old/'prepare.py';assert git('hash-object',str(origfile))=='0f20fc67a768817091b353fda4beb92d9ab33d78' and git('hash-object',str(old/'compare.py'))=='f973ceed6e795fb5b84a454091552781cdd5e3a8'
script=origfile.read_text()
# Use the immutable predecessor assembly verbatim; its workflow-specific ref/path whitelist is enforced above for THIS isolated stage instead.
assembly=script[:script.index('assert os.environ')]+script[script.index('def blobs('):script.index("Path('proof').mkdir()")]
ns={};exec(compile(assembly,str(origfile),'exec'),ns);edit=ns['edit'];src=root/'crate/src';mod=src/'lifetime/seed_grains_r70';n=src/'lifetime/stock_hundred_planted_r210.rs';ra=root/'experiments'/lab
edit(mod/'mod.rs','pub(crate) struct Kernel {','pub(crate) struct Kernel {\n    r243_watch:bool,r243_threshold:u8,r243_paid:Vec<(u32,usize,usize,u8,[usize;4],[u8;4])>,r243_settled:Vec<(usize,usize,u32,u8,u8,u8,u8,u8,u8)>,')
edit(mod/'mod.rs','||w<4||n!=0||e<4*GRAIN_E','||w<r243_floor(&u.test_grains)||n!=0||e<4*GRAIN_E')
edit(mod/'mod.rs','let mut ids=[0;GRAINS];','let mut ids=[0;GRAINS];\n    let funded_w=r243_water(w,(tick/8) as usize+i);')
edit(mod/'mod.rs','temp,w:1,e:GRAIN_E','temp,w:funded_w[j],e:GRAIN_E')
edit(mod/'mod.rs','k.born.push((tick,i,parent,e as usize,ids));','if k.r243_watch&&w<4{k.r243_paid.push((tick,i,parent,w,ids,funded_w));}\n    k.born.push((tick,i,parent,e as usize,ids));')
edit(mod/'mod.rs','self.settled.push((g.id,child,','if self.r243_watch{self.r243_settled.push((g.id,child,u.simulation_ticks,g.w,botany::water(u.cells[i].rb),bed.ra,u.cells[j].ra,bed.rb,u.cells[j].rb));}\n        self.settled.push((g.id,child,')
with (mod/'mod.rs').open('a') as a:a.write((ra/'hydration.rs').read_text())
with (mod/'guards.rs').open('a') as a:a.write((ra/'guard.rs').read_text())
edit(n,'assert!(matches!(strategy.as_str(),"base"|"crown"|"lateral"));','assert!(matches!(strategy.as_str(),"crown"|"three"|"two"));')
edit(n,'if strategy=="lateral" {packet::enable_quarter_field(&mut s.u,true);}','packet::r243_mode(&mut s.u,&strategy);')
edit(n,'"r239":{"mode":strategy,','"r243":{"mode":strategy,"paid":packet::r243_paid(&s.u),"settled":packet::r243_settled(&s.u)},"r239":{"mode":strategy,')
Path('proof').mkdir();Path('proof/source').write_text('\n'.join([git('rev-parse','HEAD'),git('rev-parse','HEAD^{tree}'),git('rev-parse','HEAD^'),'7967a4609604d0c0a9b698bb1341eff3a0eb774c'])+'\n')
