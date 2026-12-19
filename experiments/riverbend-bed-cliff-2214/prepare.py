#!/usr/bin/env python3
"""Run in a disposable Linux Actions checkout, never on a server, never on UZ801."""
import hashlib,os,re,shutil,subprocess,sys
from pathlib import Path
B=Path(__file__).resolve().parent
assert os.environ.get("GITHUB_ACTIONS")=="true"
root=Path.cwd()
def sha(p):return hashlib.sha256(p.read_bytes()).hexdigest()
def put(p,s):
    with p.open('x') as f:f.write(s)
assert sha(B/'Cargo.lock')=='eeaf4db0f8dafb78646ed943f8d9b68b1c4d154206855e318c3337e1c03a40a9'
assert sha(B/'riverbend-bed-ab.patch')=='dd44291ae2235c19a44dafc0ba261a20101a590132634ded531f50e98b3f46f2'
assert subprocess.check_output(['git','hash-object','experiments/uz801-pilot/driver.rs'],text=True).strip()=="5ff2647089c6c9df38c7c1f9c5d56e0a13cde0dc"
doc=B.joinpath('native.rs.in').read_text()
driver=Path('experiments/uz801-pilot/driver.rs').read_text()
ctor=driver[driver.index('    fn make_world('):driver.index('    fn emit(kind:')].rstrip()
assert ctor in doc, "native constructor differs from historical fixture"
subprocess.run(['python3',str(B/'check_geometry.py')],check=True)
subprocess.run(['git','apply','--check',str(B/'riverbend-bed-ab.patch')],check=True)
subprocess.run(['git','apply',str(B/'riverbend-bed-ab.patch')],check=True)
# Require tracker constructor comes from same source except exact RNG injection & fixing preset=1.
p=Path('crate/src/lifetime/rb_bed_ab.rs')
s=p.read_text()
tracked_ctor=ctor.replace('fn make_world(preset:u8)->Universe {','fn physical_layout(rng_seed:u32)->Universe {\n        let preset=1u8;').replace('map_seed(SEED,preset)','rng_seed')
assert tracked_ctor in s
report=doc[doc.index('fn report('):]
q='let stat=u.ecology_stats();assert_eq!'
assert s.count(q)==1
s=s.replace('345600,480000','345600,403200,480000').replace('336504,1149100,cap','336504,1147748,1148643,1149100,cap')
p.write_text(s.replace(q,'report(&u);'+q)+'\n'+report)
src=Path('crate/src')
put(src/'rb_gold_ci.rs', (src/'lib.rs').read_text()+'\nmod rb_native {\n'+doc+'\n}\nfn main(){rb_native::golden()}\n')
with Path('crate/Cargo.toml').open('a') as f:
    f.write('\n[dependencies.sha2]\nversion = "0.10"\n[[bin]]\nname="rb-gold-ci"\npath="src/rb_gold_ci.rs"\ntest=false\nbench=false\n')
assert not Path('crate/Cargo.lock').exists()
shutil.copyfile(B/'Cargo.lock','crate/Cargo.lock')
