"""Compose exact stock R210 harness into the Actions-only disposable compilation."""
from pathlib import Path
import os,subprocess as sp,shutil
root=Path.cwd();crate=root/'crate/src';p=root/'experiments/grass-funded-mature-branch-r220';src=root/'.prior210/experiments/stock-hundred-planted-field-r210'
def git(*a,cwd=root):return sp.check_output(['git',*a],cwd=cwd,text=True).strip()
assert os.environ['GITHUB_REPOSITORY']=='SeptYagu/sandspiel' and os.environ['GITHUB_REF']=='refs/heads/dot/test-grass-funded-mature-branch-r220'
assert git('rev-parse','HEAD')==os.environ['GITHUB_SHA']
assert git('rev-parse','HEAD^')=='61683be02216b2d00d6deaad335c28002828450e'
assert git('rev-parse','HEAD^^{tree}')=='47c038b7266b3138aa0d4e698d39c6ee6ceb4144'
assert git('diff','--name-status','HEAD^','HEAD').splitlines()==['A\t'+s for s in sorted([".github/workflows/grass-funded-mature-branch-r220.yml","experiments/grass-funded-mature-branch-r220/PREREG.md","experiments/grass-funded-mature-branch-r220/prepare.py","experiments/grass-funded-mature-branch-r220/observe.rs","experiments/grass-funded-mature-branch-r220/compare.py","experiments/grass-funded-mature-branch-r220/run.sh"])]
assert git('rev-parse','HEAD',cwd=root/'.prior210')=='682eb0e396ea8cbeb9fe4e0112adeb4a33de9a97'
for f,h in {'native.rs':'c1f5d6fa382d6b1b19d597e76004a73e4bea8e16','open.mjs':'20d722a774b0d443bbb1b8099c1c0aff80984230','observe.patch':'b58db4b583477a0cbc2d7c73707fd21125eae8f7'}.items():
 assert git('hash-object',str(src/f))==h
for f,h in {'botany.rs':'80f19242f1df593c1ab6dee4c3e4494d9a40ad6d','lib.rs':'28eb8e2a7c4b2f9fff2b55ad94d6393591e25407','lifetime.rs':'9d68925b858a6a3991485dc7b56d5455acd3f610','fauna.rs':'44763875895157f295fe289f690bdeb065484b89'}.items():assert git('hash-object',str(crate/f))==h
sp.run(['git','apply','--check',str(src/'observe.patch')],check=True)
sp.run(['git','apply',str(src/'observe.patch')],check=True)
assert not (crate/'lifetime/stock_hundred_planted_r210.rs').exists()
shutil.copyfile(src/'native.rs',crate/'lifetime/stock_hundred_planted_r210.rs')
old=root/'experiments/stock-hundred-planted-field-r210';old.mkdir()
shutil.copyfile(src/'open.mjs',old/'open.mjs')
def edit(path,a,b):
 s=path.read_text();assert s.count(a)==1,(path,a);path.write_text(s.replace(a,b))
bot=crate/'botany.rs'
edit(bot,'let species=if mature&&e>=(if generous{77}else{85})&&u.rng.gen_range(0..seed_chance)==0{Species::Seed}else{Species::Plant};',
'''let seed_threshold=if generous{77}else{85};
                    #[cfg(test)]
                    let seed_threshold=if generous&&super::lifetime::stock_hundred_planted_r210::r220_enabled(){65}else{seed_threshold};
                    let species=if mature&&e>=seed_threshold&&u.rng.gen_range(0..seed_chance)==0{Species::Seed}else{Species::Plant};''')
edit(bot,'''                        u.grass_mineral_flow.record(super::grass_mineral_flow::Event::ReserveToTissue);
                    }
                }
            }
            u.cells[i].ra=e;u.cells[i].rb=pack(a,n);''','''                        u.grass_mineral_flow.record(super::grass_mineral_flow::Event::ReserveToTissue);
                    }
                    #[cfg(test)]
                    super::lifetime::stock_hundred_planted_r210::r220_branch(u,i,j,&stage,e,a,n,w);
                }
            }
            u.cells[i].ra=e;u.cells[i].rb=pack(a,n);''')
native=crate/'lifetime/stock_hundred_planted_r210.rs'
edit(native,'    let start=s.u.simulation_ticks;','''    r220_mode(match env::var("R220_MODE").unwrap().as_str(){"base"=>false,"paid"=>true,_=>panic!("unknown trial arm")});
    let start=s.u.simulation_ticks;''')
edit(native,'    let mut own_age7=BTreeMap::new();','    let mut owner_age7=BTreeMap::new();\n    let mut own_age7=BTreeMap::new();')
edit(native,'        let actual_animal=|k:Species|','''        for (i,r) in t.records.iter().enumerate(){
            if r.species==Plant&&!r.arrival&&r.finish.is_none()&&r.parent.is_some_and(|p|planted.contains(&p))&&(7*DAY..8*DAY).contains(&(tick-r.birth)){
               assert!(owner_age7.insert(i,(rooted.contains(&i),food.contains(&i),tick)).is_none());
            }
        }
        let actual_animal=|k:Species|''')
edit(native,'"normalAge":true,"untreated":true,','"normalAge":true,"untreated":!r220_enabled(),"r220Branches":r220_take(),"r220FounderAge7":owner_age7,')
native.write_text(native.read_text()+'\n'+(p/'observe.rs').read_text())
Path('proof').mkdir()
Path('proof/source').write_text('\n'.join((os.environ['GITHUB_SHA'],git('rev-parse','HEAD^{tree}'),git('rev-parse','HEAD^'),git('rev-parse','HEAD',cwd=root/'.prior210')))+'\n')
