"""Compose exact stock R210 harness into the Actions-only disposable compilation."""
from pathlib import Path
import os,subprocess as sp,shutil
root=Path.cwd();crate=root/'crate/src';p=root/'experiments/grass-return-mobile-reserve-r232';src=root/'.prior210/experiments/stock-hundred-planted-field-r210'
def git(*a,cwd=root):return sp.check_output(['git',*a],cwd=cwd,text=True).strip()
assert os.environ['GITHUB_REPOSITORY']=='SeptYagu/sandspiel' and os.environ['GITHUB_REF']=='refs/heads/dot/test-grass-return-mobile-reserve-r232'
assert git('rev-parse','HEAD')==os.environ['GITHUB_SHA']
assert git('rev-parse','HEAD^')=='61683be02216b2d00d6deaad335c28002828450e'
assert git('rev-parse','HEAD^^{tree}')=='47c038b7266b3138aa0d4e698d39c6ee6ceb4144'
assert git('diff','--name-status','HEAD^','HEAD').splitlines()==['A\t'+s for s in sorted([".github/workflows/grass-return-mobile-reserve-r232.yml","experiments/grass-return-mobile-reserve-r232/PREREG.md","experiments/grass-return-mobile-reserve-r232/prepare.py","experiments/grass-return-mobile-reserve-r232/observe.rs","experiments/grass-return-mobile-reserve-r232/compare.py","experiments/grass-return-mobile-reserve-r232/run.sh"])]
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
edit(bot,'fn move_reserves(u:&mut Universe,a:usize,b:usize,vertical:bool) {','#[cfg(test)] pub(crate) fn r232_native_reserves(u:&mut Universe,a:usize,b:usize,vertical:bool){move_reserves(u,a,b,vertical)}\nfn move_reserves(u:&mut Universe,a:usize,b:usize,vertical:bool) {')
a='''    if bn>0 && an<MAX_RESERVE && (if vertical {bn>=an}else{bn>=an+2}) {bn-=1;an+=1;}
    else if !vertical&&an>=bn+2&&bn<MAX_RESERVE {an-=1;bn+=1;}'''
edit(bot,a,a+'''
    #[cfg(test)]
    {
        if vertical && bw>0 && bn==0 && an>=3 && u.birth[a]!=0 && u.birth[a]==u.birth[b] &&
            matches!(super::lifecycle::stage_at(u,b),super::lifecycle::Stage::Mature|super::lifecycle::Stage::Old) &&
            u.cells[b].ra>=46 && u.temperatures[a]>0 && u.temperatures[b]>0 &&
            super::lifetime::stock_hundred_planted_r210::r232_reflux(u,a,b,an,bn) { an-=1;bn+=1; }
        super::lifetime::stock_hundred_planted_r210::r232_exchange(u,a,b,an,bn);
    }''')
# The existing upward/exchange is always authoritative. No treatment if it made any change.
a='if vertical && bw>0 && bn==0 && an>=3'
edit(bot,a,'if vertical && nutrient(u.cells[b].rb)==0 && nutrient(u.cells[a].rb)==an && bw>0 && bn==0 && an>=3')
a='''            u.cells[i].rb=pack(a,b);
        }
    }
}

// A fungus'''
if a not in bot.read_text():
 a='''            u.cells[i].rb=pack(a,b);
        }
    }
}'''
edit(bot,a,a.replace('            u.cells[i].rb=pack(a,b);','            #[cfg(test)] super::lifetime::stock_hundred_planted_r210::r232_soil_change(u,i,b);\n            u.cells[i].rb=pack(a,b);'))
a='''                    #[cfg(test)]
                    super::lifetime::grow(u,i,j,species,species==Species::Seed);'''
edit(bot,a,a+'''
                    #[cfg(test)] super::lifetime::stock_hundred_planted_r210::r232_branch(u,i,j,species,n+1);''')
native=crate/'lifetime/stock_hundred_planted_r210.rs'
edit(native,'    let start=s.u.simulation_ticks;','''    r232_mode(match env::var("R232_MODE").unwrap().as_str(){"base"=>false,"return"=>true,_=>panic!("unknown trial arm")});
    let start=s.u.simulation_ticks;''')
edit(native,'    let mut own_age7=BTreeMap::new();','    let mut owner_age7=BTreeMap::new();\n    let mut own_age7=BTreeMap::new();')
edit(native,'        let actual_animal=|k:Species|','''        for (i,r) in t.records.iter().enumerate(){
            if r.species==Plant&&!r.arrival&&r.finish.is_none()&&r.parent.is_some_and(|p|planted.contains(&p))&&(7*DAY..8*DAY).contains(&(tick-r.birth)){
               assert!(owner_age7.insert(i,(rooted.contains(&i),food.contains(&i),tick)).is_none());
            }
        }
        let actual_animal=|k:Species|''')
edit(native,'"normalAge":true,"untreated":true,','"normalAge":true,"untreated":!r232_enabled(),"r232Transfers":r232_take(),"r232FounderAge7":owner_age7,')
native.write_text(native.read_text()+'\n'+(p/'observe.rs').read_text())
Path('proof').mkdir()
Path('proof/source').write_text('\n'.join((os.environ['GITHUB_SHA'],git('rev-parse','HEAD^{tree}'),git('rev-parse','HEAD^'),git('rev-parse','HEAD',cwd=root/'.prior210')))+'\n')
