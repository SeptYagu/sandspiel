"""Rebuild the exact R239 test-only assembly before changing only how existing reserves leave a paid ripe head."""
from pathlib import Path
import os,subprocess as sp
root=Path.cwd();old=root/'.prior239/experiments/grass-historical-packet-transfer-r239';lab='grass-maternal-reserve-transfer-r241'
def git(*a,cwd=root):return sp.check_output(['git',*a],cwd=cwd,text=True).strip()
assert os.environ['GITHUB_REPOSITORY']=='SeptYagu/sandspiel' and os.environ['GITHUB_REF']=='refs/heads/dot/test-'+lab
assert git('rev-parse','HEAD')==os.environ['GITHUB_SHA'] and git('rev-parse','HEAD^')=='61683be02216b2d00d6deaad335c28002828450e' and git('rev-parse','HEAD^^{tree}')=='47c038b7266b3138aa0d4e698d39c6ee6ceb4144'
paths=['.github/workflows/'+lab+'.yml']+['experiments/'+lab+'/'+n for n in ['PREREG.md','prepare.py','compare.py','run.sh','reserve.rs','guard.rs']]
assert git('diff','--name-status','HEAD^','HEAD').splitlines()==['A\t'+n for n in sorted(paths)]
assert git('rev-parse','HEAD',cwd=root/'.prior239')=='7967a4609604d0c0a9b698bb1341eff3a0eb774c' and git('rev-parse','HEAD^{tree}',cwd=root/'.prior239')=='f07a7e6b093ab71e13a558f430060029bb0e62a5'
assert git('rev-parse','HEAD',cwd=root/'.prior95')=='a62f7bfcad9c9d8728bb6f0b67302100f7f07fec' and git('rev-parse','HEAD',cwd=root/'.prior210')=='682eb0e396ea8cbeb9fe4e0112adeb4a33de9a97'
origfile=old/'prepare.py';assert git('hash-object',str(origfile))=='0f20fc67a768817091b353fda4beb92d9ab33d78' and git('hash-object',str(old/'compare.py'))=='f973ceed6e795fb5b84a454091552781cdd5e3a8'
script=origfile.read_text()
# Use the immutable predecessor assembly verbatim; its workflow-specific ref/path whitelist is enforced above for THIS isolated stage instead.
assembly=script[:script.index('assert os.environ')]+script[script.index('def blobs('):script.index("Path('proof').mkdir()")]
ns={};exec(compile(assembly,str(origfile),'exec'),ns);edit=ns['edit'];src=root/'crate/src';mod=src/'lifetime/seed_grains_r70';n=src/'lifetime/stock_hundred_planted_r210.rs';ra=root/'experiments'/lab
edit(mod/'mod.rs','pub(crate) struct Kernel {','pub(crate) struct Kernel {\n    r241_watch:bool,r241_policy:u8,r241_settled:Vec<(usize,usize,u32,u8,u8,u8,u8)>,r241_transfers:Vec<(u32,usize,usize,u8,u8,[u8;4],[u8;4],u8)>,')
edit(mod/'mod.rs','let mut ids=[0;GRAINS];','let mut ids=[0;GRAINS];\n    let (ee,ww,husk_w)=r241_reserves(e,w,k.r241_policy,(tick/8) as usize+i);')
edit(mod/'mod.rs','temp,w:1,e:GRAIN_E','temp,w:ww[j],e:ee[j]')
edit(mod/'mod.rs','if w>4 {k.husks.entry(p[0]).or_default().w+=u32::from(w-4);}','if husk_w>0 {k.husks.entry(p[0]).or_default().w+=u32::from(husk_w);}\n    if k.r241_watch {k.r241_transfers.push((tick,i,parent,e,w,ee,ww,husk_w));}')
edit(mod/'mod.rs','self.settled.push((g.id,child,','if self.r241_watch{self.r241_settled.push((g.id,child,u.simulation_ticks,g.e,g.w,u.cells[i].ra,botany::water(u.cells[i].rb)));}\n        self.settled.push((g.id,child,')
with (mod/'mod.rs').open('a') as a:a.write((ra/'reserve.rs').read_text())
with (mod/'guards.rs').open('a') as a:a.write((ra/'guard.rs').read_text())
edit(n,'assert!(matches!(strategy.as_str(),"base"|"crown"|"lateral"));','assert!(matches!(strategy.as_str(),"crown"|"energy"|"water"|"both"));')
edit(n,'if strategy=="lateral" {packet::enable_quarter_field(&mut s.u,true);}','packet::r241_mode(&mut s.u,&strategy);')
edit(n,'"r239":{"mode":strategy,','"r241":{"mode":strategy,"transfers":packet::r241_transfers(&s.u),"settled":packet::r241_settled(&s.u)},"r239":{"mode":strategy,')
Path('proof').mkdir();Path('proof/source').write_text('\n'.join([git('rev-parse','HEAD'),git('rev-parse','HEAD^{tree}'),git('rev-parse','HEAD^'),'7967a4609604d0c0a9b698bb1341eff3a0eb774c'])+'\n')
