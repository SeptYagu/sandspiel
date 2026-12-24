"""Assemble two unmodified historical test implementations in the ephemeral Actions checkout."""
import os,sys,subprocess as sp,shutil
from pathlib import Path
root=Path.cwd();crate=root/'crate/src';c95=root/'.prior95';c210=root/'.prior210'
s95=c95/'experiments/grass-quarter-outgrowth-field-r95';s210=c210/'experiments/stock-hundred-planted-field-r210'
sha95='a62f7bfcad9c9d8728bb6f0b67302100f7f07fec';sha210='682eb0e396ea8cbeb9fe4e0112adeb4a33de9a97'
def git(*a,cwd=root):return sp.check_output(['git',*a],cwd=cwd,text=True).strip()
assert os.environ['GITHUB_REPOSITORY']=='SeptYagu/sandspiel' and os.environ['GITHUB_REF']=='refs/heads/dot/test-grass-historical-packet-transfer-r239'
assert git('rev-parse','HEAD')==os.environ['GITHUB_SHA'] and git('rev-parse','HEAD^')=='61683be02216b2d00d6deaad335c28002828450e'
assert git('rev-parse','HEAD^^{tree}')=='47c038b7266b3138aa0d4e698d39c6ee6ceb4144'
slug='grass-historical-packet-transfer-r239'
allowed=['.github/workflows/'+slug+'.yml']+['experiments/'+slug+'/'+k for k in ['PREREG.md','prepare.py','run.sh','compare.py']]
assert git('diff','--name-status','HEAD^','HEAD').splitlines()==['A\t'+s for s in sorted(allowed)]
assert git('rev-parse','HEAD',cwd=c95)==sha95 and git('rev-parse','HEAD',cwd=c210)==sha210
def blobs(d,hs):
 for n,h in hs.items():assert git('hash-object',str(d/n))==h,n
blobs(crate,{'botany.rs':'80f19242f1df593c1ab6dee4c3e4494d9a40ad6d','lib.rs':'28eb8e2a7c4b2f9fff2b55ad94d6393591e25407','lifetime.rs':'9d68925b858a6a3991485dc7b56d5455acd3f610','fauna.rs':'44763875895157f295fe289f690bdeb065484b89'})
blobs(s95,{'module.patch':'c6e3af58f1689eb86aeb57e820ea203464221062','grains.rs':'b87eb29843b21864fe7fc8fe38e6742018546ddc','micro.rs':'dfe51677b35f5c01736a89c33513ae73e25fdef0','guards.rs':'e23f4a88c3e16b2be9e3419689a494462b57f3f3','native.rs':'968a3b901d0cc3eaeaa53345b5c9e8ad56741267'})
blobs(s210,{'native.rs':'c1f5d6fa382d6b1b19d597e76004a73e4bea8e16','open.mjs':'20d722a774b0d443bbb1b8099c1c0aff80984230','observe.patch':'b58db4b583477a0cbc2d7c73707fd21125eae8f7'})
for flags,p in [([],s95/'module.patch'),(['--include=crate/src/fauna.rs'],s210/'observe.patch')]:
 sp.run(['git','apply','--check',*flags,str(p)],check=True);sp.run(['git','apply',*flags,str(p)],check=True)
def edit(p,a,b):
 s=p.read_text();assert s.count(a)==1,(str(p),a);p.write_text(s.replace(a,b))
edit(crate/'lifetime.rs','mod fungus_cold_rest;','mod fungus_cold_rest;\npub(crate) mod stock_hundred_planted_r210;')
mod=crate/'lifetime/seed_grains_r70';mod.mkdir()
for old,new in [('grains.rs','mod.rs'),('micro.rs','micro.rs'),('guards.rs','guards.rs')]:shutil.copyfile(s95/old,mod/new)
shutil.copyfile(s95/'native.rs',crate/'lifetime/small_real_food_r71.rs')
# Hash physical live storage only, not event histories. Read-only; no extra RNG, ecological mutation, age or identity.
with (mod/'mod.rs').open('a') as f:f.write('''
pub(crate) fn r239_live_digest(u:&Universe)->String {
 use sha2::{Digest,Sha256};
 let k=&u.test_grains;
 format!("{:x}",Sha256::digest(format!("{:?}",(&k.grains,&k.micro,&k.husks)).as_bytes()))
}
''')
n=crate/'lifetime/stock_hundred_planted_r210.rs';shutil.copyfile(s210/'native.rs',n)
od=root/'experiments/stock-hundred-planted-field-r210';od.mkdir();shutil.copyfile(s210/'open.mjs',od/'open.mjs')
edit(n,'    let start=s.u.simulation_ticks;', '''    use crate::lifetime::seed_grains_r70 as packet;
    let strategy=env::var("R239_MODE").unwrap();assert!(matches!(strategy.as_str(),"base"|"crown"|"lateral"));
    s.u.test_grains.enabled=strategy!="base";s.u.test_grains.compact_terminal=strategy!="base";s.u.test_grains.honor_existing_grain_above=strategy!="base";
    if strategy=="lateral" {packet::enable_quarter_field(&mut s.u,true);}
    let mut r239_days=Vec::new();
    let start=s.u.simulation_ticks;''')
edit(n,'assert_eq!(&q[25..=26],budget.as_slice());','''let(total_w,total_q)=packet::stock_plus_small(u);
        assert_eq!((total_w,total_q),(u64::from(budget[0]),4*u64::from(budget[1])));
        if strategy=="base"{assert_eq!(&q[25..=26],budget.as_slice());}
        r239_days.push(json!({"day":day,"tick":tick,"coarse":[q[25],q[26]],"totalWQ":[total_w,total_q],
           "layerOnly":[total_w-u64::from(q[25]),total_q-4*u64::from(q[26])],"physical":packet::r239_live_digest(u),"actual":packet::world_receipt(u)}));''')
edit(n,'"normalAge":true,"untreated":true,','''"normalAge":true,"untreated":strategy=="base",
        "r239":{"mode":strategy,"days":r239_days,"packets":s.u.test_grains.born,"quarterEvents":packet::quarter_field_events(&s.u)},''')
Path('proof').mkdir();Path('proof/source').write_text('\n'.join([git('rev-parse','HEAD'),git('rev-parse','HEAD^{tree}'),git('rev-parse','HEAD^'),sha210,sha95])+'\n')
