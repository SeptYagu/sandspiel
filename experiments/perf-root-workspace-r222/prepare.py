from pathlib import Path
import os,subprocess as sp,shutil
root=Path.cwd();crate=root/'crate/src';lab=root/'experiments/perf-root-workspace-r222'
def git(*a,cwd=root):return sp.check_output(['git',*a],cwd=cwd,text=True).strip()
assert os.environ['GITHUB_REPOSITORY']=='SeptYagu/sandspiel' and os.environ['GITHUB_REF']=='refs/heads/dot/test-perf-root-workspace-r222'
assert git('rev-parse','HEAD')==os.environ['GITHUB_SHA'] and git('rev-parse','HEAD^')=='61683be02216b2d00d6deaad335c28002828450e'
assert git('rev-parse','HEAD^^{tree}')=='47c038b7266b3138aa0d4e698d39c6ee6ceb4144'
assert git('diff','--name-status','HEAD^','HEAD').splitlines()==['A\t'+x for x in sorted(['.github/workflows/perf-root-workspace-r222.yml','experiments/perf-root-workspace-r222/PREREG.md','experiments/perf-root-workspace-r222/prepare.py','experiments/perf-root-workspace-r222/acceptance.rs','experiments/perf-root-workspace-r222/compare.py','experiments/perf-root-workspace-r222/run.sh'])]
for n,h in {'lib.rs':'28eb8e2a7c4b2f9fff2b55ad94d6393591e25407','botany.rs':'80f19242f1df593c1ab6dee4c3e4494d9a40ad6d','woodland.rs':'6a1d96019be32303edd528b894a3a676b4ef28e0','ecology_work.rs':'c0e9439b2484a103384d6a1d847536b23a211f5f'}.items():assert git('hash-object',str(crate/n))==h
assert git('rev-parse','HEAD',cwd=root/'.prior151')=='381b65f946bf250fb9669994cb40eafad7f9a161'
old=root/'.prior151/experiments/perf-ground-groups-r151/layout.mjs';assert git('hash-object',str(old))=='514d9a40869c98b2482e97b9a48eaca999cf7101'
op=root/'experiments/perf-ground-groups-r151';op.mkdir();shutil.copyfile(old,op/'layout.mjs')
def edit(path,a,b):
 s=path.read_text();assert s.count(a)==1,(path,a);path.write_text(s.replace(a,b))
edit(crate/'lib.rs','mod bench;','mod bench;\n#[cfg(test)]\nmod r222_root_workspace;')
assert not (crate/'r222_root_workspace.rs').exists()
shutil.copyfile(lab/'acceptance.rs',crate/'r222_root_workspace.rs')
edit(crate/'botany.rs','''    rooted.resize(u.cells.len(),false);
    rooted.fill(false);
    queue.clear();''','''    #[cfg(test)]
    super::r222_root_workspace::clear(&mut rooted,&mut queue,u.cells.len());
    #[cfg(not(test))]
    { rooted.resize(u.cells.len(),false); rooted.fill(false); queue.clear(); }''')
edit(crate/'woodland.rs','''    let mut queue=std::mem::take(&mut u.root_queue);
    queue.clear();
    for &i in positions {
        let s=u.cells[i].species;
        if s==Species::TreeRoot&&edges(i/h,i%h,w,h).iter().flatten().any(|&j|
            matches!(u.cells[j].species,Species::Soil|Species::Organic)) {
            queue.push(i);
        }
    }
    let mut connected=std::mem::take(&mut u.rooted_plants);
    connected.resize(u.cells.len(),false);
    connected.fill(false);''','''    let mut queue=std::mem::take(&mut u.root_queue);
    let mut connected=std::mem::take(&mut u.rooted_plants);
    #[cfg(test)]
    super::r222_root_workspace::clear(&mut connected,&mut queue,u.cells.len());
    #[cfg(not(test))]
    { connected.resize(u.cells.len(),false); connected.fill(false); queue.clear(); }
    for &i in positions {
        let s=u.cells[i].species;
        if s==Species::TreeRoot&&edges(i/h,i%h,w,h).iter().flatten().any(|&j|
            matches!(u.cells[j].species,Species::Soil|Species::Organic)) {
            queue.push(i);
        }
    }''')
Path('proof').mkdir()
Path('proof/source').write_text('\n'.join((os.environ['GITHUB_SHA'],git('rev-parse','HEAD^{tree}'),git('rev-parse','HEAD^'),git('rev-parse','HEAD',cwd=root/'.prior151')))+'\n')
