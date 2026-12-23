from pathlib import Path
import os,subprocess as sp,shutil
root=Path.cwd();crate=root/'crate/src';lab=root/'experiments/perf-wet-soil-pairs-r223'
def git(*a,cwd=root):return sp.check_output(['git',*a],cwd=cwd,text=True).strip()
assert os.environ['GITHUB_REPOSITORY']=='SeptYagu/sandspiel' and os.environ['GITHUB_REF']=='refs/heads/dot/test-perf-wet-soil-pairs-r223'
assert git('rev-parse','HEAD')==os.environ['GITHUB_SHA'] and git('rev-parse','HEAD^')=='61683be02216b2d00d6deaad335c28002828450e'
assert git('rev-parse','HEAD^^{tree}')=='47c038b7266b3138aa0d4e698d39c6ee6ceb4144'
assert git('diff','--name-status','HEAD^','HEAD').splitlines()==['A\t'+x for x in sorted(['.github/workflows/perf-wet-soil-pairs-r223.yml','experiments/perf-wet-soil-pairs-r223/PREREG.md','experiments/perf-wet-soil-pairs-r223/prepare.py','experiments/perf-wet-soil-pairs-r223/acceptance.rs','experiments/perf-wet-soil-pairs-r223/compare.py','experiments/perf-wet-soil-pairs-r223/run.sh'])]
for n,h in {'lib.rs':'28eb8e2a7c4b2f9fff2b55ad94d6393591e25407','botany.rs':'80f19242f1df593c1ab6dee4c3e4494d9a40ad6d','woodland.rs':'6a1d96019be32303edd528b894a3a676b4ef28e0','ecology_work.rs':'c0e9439b2484a103384d6a1d847536b23a211f5f'}.items():assert git('hash-object',str(crate/n))==h
assert git('rev-parse','HEAD',cwd=root/'.prior151')=='381b65f946bf250fb9669994cb40eafad7f9a161'
old=root/'.prior151/experiments/perf-ground-groups-r151/layout.mjs';assert git('hash-object',str(old))=='514d9a40869c98b2482e97b9a48eaca999cf7101'
op=root/'experiments/perf-ground-groups-r151';op.mkdir();shutil.copyfile(old,op/'layout.mjs')
def edit(path,a,b):
 s=path.read_text();assert s.count(a)==1,(path,a);path.write_text(s.replace(a,b))
edit(crate/'lib.rs','mod bench;','mod bench;\n#[cfg(test)]\nmod r223_wet_soil_span;')
assert not (crate/'r223_wet_soil_span.rs').exists()
shutil.copyfile(lab/'acceptance.rs',crate/'r223_wet_soil_span.rs')
assert git('hash-object',str(crate/'dispatch.rs'))=='f3d0e6fadacf613cf2caf3b02b35004e6cd0d088'
edit(crate/'dispatch.rs','''            Soil => return y + N < h && cells[end].species == Soil
                && group.iter().all(|c| c.species == Soil && c.rb != 0),''','''            Soil => return y + N < h && cells[end].species == Soil && {
                #[cfg(test)]
                { super::r223_wet_soil_span::check::<N>(group) }
                #[cfg(not(test))]
                { group.iter().all(|c| c.species == Soil && c.rb != 0) }
            },''')
Path('proof').mkdir()
Path('proof/source').write_text('\n'.join((os.environ['GITHUB_SHA'],git('rev-parse','HEAD^{tree}'),git('rev-parse','HEAD^'),git('rev-parse','HEAD',cwd=root/'.prior151')))+'\n')
