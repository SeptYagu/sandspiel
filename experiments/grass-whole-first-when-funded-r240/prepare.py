"""Rebuild the exact R239 test-only assembly before the one change in pathway selection."""
from pathlib import Path
import os,subprocess as sp
root=Path.cwd();old=root/'.prior239/experiments/grass-historical-packet-transfer-r239';lab='grass-whole-first-when-funded-r240'
def git(*a,cwd=root):return sp.check_output(['git',*a],cwd=cwd,text=True).strip()
assert os.environ['GITHUB_REPOSITORY']=='SeptYagu/sandspiel' and os.environ['GITHUB_REF']=='refs/heads/dot/test-'+lab
assert git('rev-parse','HEAD')==os.environ['GITHUB_SHA'] and git('rev-parse','HEAD^')=='61683be02216b2d00d6deaad335c28002828450e' and git('rev-parse','HEAD^^{tree}')=='47c038b7266b3138aa0d4e698d39c6ee6ceb4144'
paths=['.github/workflows/'+lab+'.yml']+['experiments/'+lab+'/'+n for n in ['PREREG.md','prepare.py','compare.py','run.sh','route.rs','guard.rs']]
assert git('diff','--name-status','HEAD^','HEAD').splitlines()==['A\t'+n for n in sorted(paths)]
assert git('rev-parse','HEAD',cwd=root/'.prior239')=='7967a4609604d0c0a9b698bb1341eff3a0eb774c' and git('rev-parse','HEAD^{tree}',cwd=root/'.prior239')=='f07a7e6b093ab71e13a558f430060029bb0e62a5'
assert git('rev-parse','HEAD',cwd=root/'.prior95')=='a62f7bfcad9c9d8728bb6f0b67302100f7f07fec' and git('rev-parse','HEAD',cwd=root/'.prior210')=='682eb0e396ea8cbeb9fe4e0112adeb4a33de9a97'
origfile=old/'prepare.py';assert git('hash-object',str(origfile))=='0f20fc67a768817091b353fda4beb92d9ab33d78' and git('hash-object',str(old/'compare.py'))=='f973ceed6e795fb5b84a454091552781cdd5e3a8'
script=origfile.read_text()
# Use the immutable predecessor assembly verbatim; its workflow-specific ref/path whitelist is enforced above for THIS isolated stage instead.
assembly=script[:script.index('assert os.environ')]+script[script.index('def blobs('):script.index("Path('proof').mkdir()")]
ns={};exec(compile(assembly,str(origfile),'exec'),ns);edit=ns['edit'];src=root/'crate/src';mod=src/'lifetime/seed_grains_r70';n=src/'lifetime/stock_hundred_planted_r210.rs';ra=root/'experiments'/lab
assert git('hash-object',str(src/'shared_bed.rs'))=='9e008b0b7ceb77d3f978c7f7ee8f1b7a5165b34d'
edit(src/'shared_bed.rs','impl Bank{','impl Bank{\n    #[cfg(test)] pub(crate) fn r240_claim_at(&self,i:usize)->bool{self.slots.contains_key(&i)}')
edit(mod/'mod.rs','pub(crate) struct Kernel {','pub(crate) struct Kernel {\n    r240_watch:bool,r240_whole_first:bool,r240_contacts:Vec<[u32;11]>,')
edit(mod/'mod.rs','let anchored=if self.rooted_quarter {self.begin_micro(u,old,g)} else {self.settle(u,old,g)};','let anchored=if self.r240_watch && self.rooted_quarter {self.r240_choose(u,old,g)}else if self.rooted_quarter{self.begin_micro(u,old,g)}else{self.settle(u,old,g)};')
with (mod/'micro.rs').open('a') as a:a.write((ra/'route.rs').read_text())
with (mod/'guards.rs').open('a') as a:a.write((ra/'guard.rs').read_text())
with (mod/'mod.rs').open('a') as a:a.write('\npub(crate) fn r240_mode(u:&mut Universe,hybrid:bool){u.test_grains.r240_watch=true;u.test_grains.r240_whole_first=hybrid;}\npub(crate) fn r240_contact(u:&Universe)->&[[u32;11]]{&u.test_grains.r240_contacts}\n')
edit(n,'assert!(matches!(strategy.as_str(),"base"|"crown"|"lateral"));','assert!(matches!(strategy.as_str(),"lateral"|"hybrid"));')
edit(n,'if strategy=="lateral" {packet::enable_quarter_field(&mut s.u,true);}','packet::enable_quarter_field(&mut s.u,true);packet::r240_mode(&mut s.u,strategy=="hybrid");')
edit(n,'"r239":{"mode":strategy,','"r240":{"mode":strategy,"readyContacts":packet::r240_contact(&s.u)},"r239":{"mode":strategy,')
Path('proof').mkdir();Path('proof/source').write_text('\n'.join([git('rev-parse','HEAD'),git('rev-parse','HEAD^{tree}'),git('rev-parse','HEAD^'),'7967a4609604d0c0a9b698bb1341eff3a0eb774c'])+'\n')
