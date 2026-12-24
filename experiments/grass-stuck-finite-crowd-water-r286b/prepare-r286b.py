"""Exact official R286 source and original ancestors reassembly, then one narrow policy predicate."""
from pathlib import Path
import subprocess as sp,shutil,runpy
root=Path.cwd();git=lambda *a,cwd=root:sp.check_output(['git',*a],cwd=cwd,text=True).strip()
assert git('rev-parse','HEAD')=='61683be02216b2d00d6deaad335c28002828450e'
prior=root/'.prior286';assert git('rev-parse','HEAD',cwd=prior)=='73391e40d5e81cc8d340e2e8972d61aaa39b0ec1' and git('rev-parse','HEAD^{tree}',cwd=prior)=='6af9f5d67038efa2ca9429b5b1010c6e8010a2de'
oldlab='experiments/grass-stuck-preserve-last-bed-water-r286';ours=root/'experiments/grass-stuck-finite-crowd-water-r286b';dest=root/oldlab;dest.mkdir(parents=True)
for n,h in {'prepare-draft.py':'a5434711c09964ccf0c7ce47af99e4c1f31e960b','guard.rs':'67429b91ae5eb25b3084bb41c6b2911cae80ca3c'}.items():
 src=prior/oldlab/n;assert git('hash-object',str(src))==h;shutil.copyfile(src,dest/n)
sp.run(['python3',str(dest/'prepare-draft.py')],cwd=root,check=True)
runpy.run_path(str(ours/'patch.py'))['apply'](root/'crate/src/lifetime/seed_grains_r70/mod.rs',ours/'guard.rs')
