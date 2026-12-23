"""Compose exact stock R210 harness into the Actions-only disposable compilation."""
from pathlib import Path
import os,subprocess as sp,shutil
root=Path.cwd();crate=root/'crate/src';p=root/'experiments/grass-new-seed-draw-commit-r221';src=root/'.prior210/experiments/stock-hundred-planted-field-r210'
def git(*a,cwd=root):return sp.check_output(['git',*a],cwd=cwd,text=True).strip()
assert os.environ['GITHUB_REPOSITORY']=='SeptYagu/sandspiel' and os.environ['GITHUB_REF']=='refs/heads/dot/test-grass-new-seed-draw-commit-r221'
assert git('rev-parse','HEAD')==os.environ['GITHUB_SHA']
assert git('rev-parse','HEAD^')=='61683be02216b2d00d6deaad335c28002828450e'
assert git('rev-parse','HEAD^^{tree}')=='47c038b7266b3138aa0d4e698d39c6ee6ceb4144'
assert git('diff','--name-status','HEAD^','HEAD').splitlines()==['A\t'+s for s in sorted([".github/workflows/grass-new-seed-draw-commit-r221.yml","experiments/grass-new-seed-draw-commit-r221/PREREG.md","experiments/grass-new-seed-draw-commit-r221/prepare.py","experiments/grass-new-seed-draw-commit-r221/observe.rs","experiments/grass-new-seed-draw-commit-r221/compare.py","experiments/grass-new-seed-draw-commit-r221/run.sh"])]
assert git('rev-parse','HEAD',cwd=root/'.prior210')=='682eb0e396ea8cbeb9fe4e0112adeb4a33de9a97'
for f,h in {'native.rs':'c1f5d6fa382d6b1b19d597e76004a73e4bea8e16','open.mjs':'20d722a774b0d443bbb1b8099c1c0aff80984230','observe.patch':'b58db4b583477a0cbc2d7c73707fd21125eae8f7'}.items():
 assert git('hash-object',str(src/f))==h
for f,h in {'botany.rs':'80f19242f1df593c1ab6dee4c3e4494d9a40ad6d','lib.rs':'28eb8e2a7c4b2f9fff2b55ad94d6393591e25407','lifetime.rs':'9d68925b858a6a3991485dc7b56d5455acd3f610','fauna.rs':'44763875895157f295fe289f690bdeb065484b89'}.items():assert git('hash-object',str(crate/f))==h
p220=root/'.prior220/experiments/grass-funded-mature-branch-r220'
assert git('rev-parse','HEAD',cwd=root/'.prior220')=='977e7220cb46179fa09554400ec4375131117794'
assert git('rev-parse','HEAD^{tree}',cwd=root/'.prior220')=='080f406436b348e4350b8eb4d99010d72987785b'
for f,h in {'observe.rs':'0edfc816f50761a69761094eb9aa16db50fe779c','compare.py':'c6a423d83fc45b65fba73f15e9515cf6eaafaee9','prepare.py':'6ce4f5b45f8225a7c3ad3bf5879e84206c629235'}.items():
 assert git('hash-object',str(p220/f))==h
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
native.write_text(native.read_text()+'\n'+(p220/'observe.rs').read_text()+'\n'+(p/'observe.rs').read_text())
# Exactly isolate the marginal decision admitted by the earlier R220. All other random paths unchanged.
edit(bot,'let species=if mature&&e>=seed_threshold&&u.rng.gen_range(0..seed_chance)==0{Species::Seed}else{Species::Plant};',
'''let species=if mature&&e>=seed_threshold&&{
                        #[cfg(test)]
                        {if generous&&e<77&&super::lifetime::stock_hundred_planted_r210::r220_enabled(){
                            super::lifetime::stock_hundred_planted_r210::r221_choice(u,i,j,seed_chance)
                        }else{u.rng.gen_range(0..seed_chance)==0}}
                        #[cfg(not(test))]
                        {u.rng.gen_range(0..seed_chance)==0}
                    }{Species::Seed}else{Species::Plant};''')
edit(native,'    r220_mode(match env::var("R220_MODE").unwrap().as_str(){"base"=>false,"paid"=>true,_=>panic!("unknown trial arm")});',
'''    let r221_arm=env::var("R220_MODE").unwrap();
    r220_mode(match r221_arm.as_str(){"base"=>false,"paid"|"commit"=>true,_=>panic!("unknown trial arm")});
    r221_mode(r221_arm=="commit");''')
edit(native,'fn r220_mode(on:bool){','fn r220_mode(on:bool){\n r221_mode(false);')
edit(native,'"r220FounderAge7":owner_age7,','"r220FounderAge7":owner_age7,"r221Cursors":r221_take(),')

Path('proof').mkdir()
Path('proof/source').write_text('\n'.join((os.environ['GITHUB_SHA'],git('rev-parse','HEAD^{tree}'),git('rev-parse','HEAD^'),git('rev-parse','HEAD',cwd=root/'.prior210'),git('rev-parse','HEAD',cwd=root/'.prior220')))+'\n')
