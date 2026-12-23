"""Pin stock and archived observers, add only sampling and two write-only birth counters."""
from pathlib import Path
import os,subprocess as sp,shutil
root=Path.cwd();crate=root/'crate/src';p=root/'experiments/grass-parent-late-gates-r226';oldsrc=root/'.prior210/experiments/stock-hundred-planted-field-r210'
def git(*a,cwd=root):return sp.check_output(['git',*a],cwd=cwd,text=True).strip()
assert os.environ['GITHUB_REPOSITORY']=='SeptYagu/sandspiel' and os.environ['GITHUB_REF']=='refs/heads/dot/test-grass-parent-late-gates-r226'
assert git('rev-parse','HEAD')==os.environ['GITHUB_SHA'] and git('rev-parse','HEAD^')=='61683be02216b2d00d6deaad335c28002828450e' and git('rev-parse','HEAD^^{tree}')=='47c038b7266b3138aa0d4e698d39c6ee6ceb4144'
allowed=['.github/workflows/grass-parent-late-gates-r226.yml']+['experiments/grass-parent-late-gates-r226/'+n for n in ('PREREG.md','prepare.py','observe.rs','audit.py','run.sh')]
assert git('diff','--name-status','HEAD^','HEAD').splitlines()==['A\t'+f for f in sorted(allowed)]
assert git('rev-parse','HEAD',cwd=root/'.prior210')=='682eb0e396ea8cbeb9fe4e0112adeb4a33de9a97'
for filename,blob in {'native.rs':'c1f5d6fa382d6b1b19d597e76004a73e4bea8e16','open.mjs':'20d722a774b0d443bbb1b8099c1c0aff80984230','observe.patch':'b58db4b583477a0cbc2d7c73707fd21125eae8f7'}.items():assert git('hash-object',str(oldsrc/filename))==blob
for f,h in {'botany.rs':'80f19242f1df593c1ab6dee4c3e4494d9a40ad6d','lib.rs':'28eb8e2a7c4b2f9fff2b55ad94d6393591e25407','lifetime.rs':'9d68925b858a6a3991485dc7b56d5455acd3f610','fauna.rs':'44763875895157f295fe289f690bdeb065484b89'}.items():assert git('hash-object',str(crate/f))==h
sp.run(['git','apply','--check',str(oldsrc/'observe.patch')],check=True);sp.run(['git','apply',str(oldsrc/'observe.patch')],check=True)
native=crate/'lifetime/stock_hundred_planted_r210.rs';assert not native.exists();shutil.copyfile(oldsrc/'native.rs',native)
old=root/'experiments/stock-hundred-planted-field-r210';old.mkdir();shutil.copyfile(oldsrc/'open.mjs',old/'open.mjs')
def edit(file,old,new):
 s=file.read_text();assert s.count(old)==1,old;file.write_text(s.replace(old,new))
bot=crate/'botany.rs'
edit(bot,'            // A ripe terminal shoot can set seed in place.', '''            #[cfg(test)]
            super::lifetime::stock_hundred_planted_r210::r226_visit(u,i,x,y,&ns,suitable,lit,
                matches!(stage,Stage::Mature|Stage::Old),matches!(stage,Stage::Mature),generous,e,n,phase);
            // A ripe terminal shoot can set seed in place.''')
edit(bot,'                super::lifetime::seed_head(u,i);','''                {
                    super::lifetime::stock_hundred_planted_r210::r226_emit(u,i,1);
                    super::lifetime::seed_head(u,i);
                }''')
edit(bot,'                    super::lifetime::grow(u,i,j,species,species==Species::Seed);','''                    {
                        if species==Species::Seed { super::lifetime::stock_hundred_planted_r210::r226_emit(u,i,0); }
                        super::lifetime::grow(u,i,j,species,species==Species::Seed);
                    }''')
edit(native,'    let start=s.u.simulation_ticks;','    r226_start();\n    let start=s.u.simulation_ticks;')
edit(native,'"normalAge":true,"untreated":true,','"normalAge":true,"untreated":true,"r226Census":r226_take(),')
native.write_text(native.read_text()+'\n'+(p/'observe.rs').read_text())
Path('proof').mkdir()
Path('proof/source').write_text('\n'.join([git('rev-parse','HEAD'),git('rev-parse','HEAD^{tree}'),git('rev-parse','HEAD^'),git('rev-parse','HEAD',cwd=root/'.prior210')])+'\n')
