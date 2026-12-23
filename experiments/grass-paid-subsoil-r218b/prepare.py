"""Apply frozen instrumentation only inside a disposable GitHub runner checkout."""
from pathlib import Path
import os, subprocess as sp, json, shutil
p=Path(__file__).resolve().parent
root=Path.cwd(); crate=root/'crate/src'
def git(*args,cwd=root):return sp.check_output(['git',*args],text=True,cwd=cwd).strip()
assert os.environ['GITHUB_REPOSITORY']=='SeptYagu/sandspiel'
assert os.environ['GITHUB_REF']=='refs/heads/dot/test-grass-paid-subsoil-r218b'
assert git('rev-parse','HEAD')==os.environ['GITHUB_SHA']
assert git('rev-parse','HEAD^')=='e4edb8366e3d4141304b22c4f376cd45372aaa1a'
assert git('rev-parse','HEAD^^')=='61683be02216b2d00d6deaad335c28002828450e'
assert git('rev-parse','HEAD^^^{tree}')=='47c038b7266b3138aa0d4e698d39c6ee6ceb4144'
assert git('diff','--name-status','61683be02216b2d00d6deaad335c28002828450e','HEAD').splitlines()==['A\t'+s for s in sorted([".github/workflows/grass-paid-subsoil-r218b.yml","experiments/grass-paid-subsoil-r218b/PREREG.md","experiments/grass-paid-subsoil-r218b/prepare.py","experiments/grass-paid-subsoil-r218b/observe.rs","experiments/grass-paid-subsoil-r218b/run.sh","experiments/grass-paid-subsoil-r218b/compare.py"])]
prior=root/'.prior219'; assert git('rev-parse','HEAD',cwd=prior)=='9f52f40f22ddd4de4f810f03835d624a745bdc7d'
src=prior/'experiments/map-fixed-seedless-spring-r219'
for f,h in {"native.rs":"8baee4d42a155842a5b4eae0b3b75ad5c36a0a94","observe.patch":"e26aad6d5371040a26acd942eb3e394a1cfabfe5","open.mjs":"3d3e82b65835affaea30b498b04a0b122dcab0a4"}.items(): assert git('hash-object',str(src/f))==h
for f,h in {'botany.rs':'80f19242f1df593c1ab6dee4c3e4494d9a40ad6d','lib.rs':'28eb8e2a7c4b2f9fff2b55ad94d6393591e25407','lifetime.rs':'9d68925b858a6a3991485dc7b56d5455acd3f610','fauna.rs':'44763875895157f295fe289f690bdeb065484b89'}.items():assert git('hash-object',str(crate/f))==h
old=root/'experiments/map-fixed-seedless-spring-r219';old.mkdir(parents=True,exist_ok=False)
shutil.copyfile(src/'open.mjs',old/'open.mjs')
priorroot=root/'.prior218'; assert git('rev-parse','HEAD',cwd=priorroot)=='69b62ea412e8b8dd4a33f9554ee98bf589cc31f4'
assert git('rev-parse','HEAD^{tree}',cwd=priorroot)=='82b414e61ccb70749a61d7d17a0cd267a213304a'
rootlab=priorroot/'experiments/grass-paid-subsoil-root-r218'
for n,expected in [('native.rs','80e1813b85ab2f507c0257fd75bcb6fdf853b800'),('mechanism.patch','34fc2b8127146233d8da0352561de10842e91447')]:assert git('hash-object',str(rootlab/n))==expected
sp.run(['git','apply','--check',str(rootlab/'mechanism.patch')],check=True)
sp.run(['git','apply',str(rootlab/'mechanism.patch')],check=True)
r218=crate/'lifetime/grass_paid_subsoil_root_r218.rs';assert not r218.exists()
shutil.copyfile(rootlab/'native.rs',r218)
# Both upstream test modules declare themselves at the same area in lifetime.rs.
# Apply R219's unchanged animal meal observation; add its one separate module declaration once.
sp.run(['git','apply','--check','--include=crate/src/fauna.rs',str(src/'observe.patch')],check=True)
sp.run(['git','apply','--include=crate/src/fauna.rs',str(src/'observe.patch')],check=True)
life=crate/'lifetime.rs';body=life.read_text();anchor='mod fungus_cold_rest;';assert body.count(anchor)==1
life.write_text(body.replace(anchor,anchor+'\npub(crate) mod map_fixed_seedless_spring_r219;'))
new=crate/'lifetime/map_fixed_seedless_spring_r219.rs';assert not new.exists()
shutil.copyfile(src/'native.rs',new)
r218.write_text(r218.read_text()+'\n'+(p/'observe.rs').read_text())
for f,a,b in [["lib.rs","    #[cfg(test)]\n    test_plant_day_cost_stride: usize,","    #[cfg(test)]\n    r218b_on: bool,\n    #[cfg(test)]\n    r218b_tickets: Vec<[usize;5]>,\n    #[cfg(test)]\n    test_plant_day_cost_stride: usize,"],["lib.rs","            #[cfg(test)]\n            test_plant_day_cost_stride:1,","            #[cfg(test)]\n            r218b_on:false,\n            #[cfg(test)]\n            r218b_tickets:Vec::new(),\n            #[cfg(test)]\n            test_plant_day_cost_stride:1,"],["botany.rs","            let (mut a,mut b)=(water(u.cells[i].rb),nutrient(u.cells[i].rb));","            #[cfg(test)] let prior=u.cells[j];\n            let (mut a,mut b)=(water(u.cells[i].rb),nutrient(u.cells[i].rb));"],["botany.rs","            u.cells[i].rb=pack(a,b);\n        }\n    }\n}\nfn fungus_water_source","            u.cells[i].rb=pack(a,b);\n            #[cfg(test)] if !u.r218b_tickets.is_empty(){super::lifetime::grass_paid_subsoil_root_r218::field_debit(u,i,j,prior);}\n        }\n    }\n}\nfn fungus_water_source"],["lifetime/map_fixed_seedless_spring_r219.rs","    s.u.test_shared_bed=true;","    s.u.r218b_on=match env::var(\"R218B_MODE\").unwrap().as_str(){\"base\"=>false,\"paid\"=>true,_=>panic!(\"unknown mode\")};\n    super::grass_paid_subsoil_root_r218::mode(s.u.r218b_on);\n    s.u.test_shared_bed=true;"],["lifetime/map_fixed_seedless_spring_r219.rs","      if u.cells[i].ra>=46 && n.iter()","      let paid_root=u.r218b_tickets.iter().any(|t| t[1]==i&&t[2]==owner);\n      if !paid_root && u.cells[i].ra>=46 && n.iter()"],["lifetime/map_fixed_seedless_spring_r219.rs","\"nativeStock\":true,","\"nativeStock\":!u.r218b_on,\"paidRootTickets\":u.r218b_tickets,\"paidRootLedger\":super::grass_paid_subsoil_root_r218::take().unwrap_or_default(),"],["lifetime/grass_paid_subsoil_root_r218.rs","fn mode(x:bool)","pub(super) fn mode(x:bool)"],["lifetime/grass_paid_subsoil_root_r218.rs","fn take()->","pub(super) fn take()->"],["lifetime/grass_paid_subsoil_root_r218.rs","    OBS.with(|o|o.borrow_mut().as_mut().unwrap().push","    u.r218b_tickets.push([u.simulation_ticks as usize,j,owner,0,0]);\n    OBS.with(|o|o.borrow_mut().as_mut().unwrap().push"]]:
    path=crate/f;s=path.read_text();assert s.count(a)==1,(f,a);path.write_text(s.replace(a,b))
Path('proof').mkdir()
Path('proof/source').write_text('\n'.join((os.environ['GITHUB_SHA'],git('rev-parse','HEAD^{tree}'),git('rev-parse','HEAD^'),git('rev-parse','HEAD^^'),git('rev-parse','HEAD',cwd=prior),git('rev-parse','HEAD',cwd=priorroot)))+'\n')
