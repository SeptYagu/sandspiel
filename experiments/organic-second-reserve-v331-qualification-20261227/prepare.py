#!/usr/bin/env python3
"""Exact current v331 standalone source, excluding research mechanics."""
from pathlib import Path
import json,hashlib,copy,difflib,tomllib
D=Path(__file__).parent;P=Path('sand-organic-second-reserve-proposal-20261227')
git=lambda b:hashlib.sha1(b'blob '+str(len(b)).encode()+b'\0'+b).hexdigest()
sha=lambda b:hashlib.sha256(b).hexdigest()
basecargo=(D/'source/crate/Cargo.toml').read_bytes();basebot=(D/'source/crate/src/botany.rs').read_bytes()
assert git(basecargo)=='4813e7196b77c39287848f8b58cde6cc42187a5c'and git(basebot)=='31fb7542bd415be46864545720be5a4d1ce141e9'
oldroot=(P/'check/crate/src/root_organic_mineral_research.rs').read_bytes()
assert git(oldroot)=='021af00613e869e2efde4e7c3748e4cdd3a2c7cc'
realbot=Path('sand-g1-support-d19-probe-20261227/check/crate/src/botany.rs').read_bytes();assert git(realbot)=='26bcf26368f4a3fec8572e53edb9956142ef4f42'
def repl(x,a,b):
 assert x.count(a)==1;x1=x.replace(a,b);assert x1.replace(b,a)==x;return x1
cargo=repl(basecargo,b'\n[dependencies]\n',b'\n# Separate paid Organic root working reserve, optional and default off.\ngrass-root-organic-mineral = []\ngrass-root-organic-second-reserve = ["grass-root-organic-mineral"]\n\n[dependencies]\n')
old,new=tomllib.loads(basecargo.decode()),tomllib.loads(cargo.decode())
assert new['features'].pop('grass-root-organic-second-reserve')==['grass-root-organic-mineral']and new['features'].pop('grass-root-organic-mineral')==[]and old==new
root=repl(oldroot,b'#[cfg(test)]\nmod second_reserve_controls',b'#[cfg(all(test,feature="grass-root-organic-mineral"))]\nmod second_reserve_controls')
root+=(D/'public-tick-controls.rs').read_bytes()
# Exact physical feature source through actual non-test draw is unchanged.
assert oldroot.split(b'#[cfg(test)]\nmod census')[0]==root.split(b'#[cfg(test)]\nmod census')[0]
assert b'grass-follows-falling-litter'not in cargo and b'grass-follows-moving-soil'not in cargo
files={'crate/Cargo.toml':(basecargo,cargo),'crate/src/botany.rs':(basebot,realbot),'crate/src/root_organic_mineral_research.rs':(None,root)}
out=[]
for p,(a,b) in files.items():
 out.append(f'diff --git a/{p} b/{p}\n')
 if a is None:out.append('new file mode 100644\n')
 out.extend(difflib.unified_diff([]if a is None else a.decode().splitlines(keepends=True),b.decode().splitlines(keepends=True),fromfile='/dev/null'if a is None else'a/'+p,tofile='b/'+p,n=3))
patch=D/'standalone-candidate.patch';patch.write_text(''.join(out))
trees=json.load(open('sand-canopy-formal-qualification-20261227/original-tree-entries.json'))
def tree(es):
 b=b''.join(e['mode'].lstrip('0').encode()+b' '+e['path'].encode()+b'\0'+bytes.fromhex(e['sha'])for e in sorted(es,key=lambda e:e['path']+('/'if e['type']=='tree'else'')));return hashlib.sha1(b'tree '+str(len(b)).encode()+b'\0'+b).hexdigest()
for d in trees.values():assert tree(d['tree'])==d['sha']
def compose(x):
 ts=tree(x['s']['tree']);next(e for e in x['c']['tree']if e['path']=='src')['sha']=ts
 tc=tree(x['c']['tree']);next(e for e in x['r']['tree']if e['path']=='crate')['sha']=tc
 return dict(root=tree(x['r']['tree']),crate=tc,src=ts)
def setblob(x,path,old,new):
 k='c'if path=='crate/Cargo.toml'else's';name=path.split('/')[-1];es=x[k]['tree'];q=[a for a in es if a['path']==name]
 if old is None:assert not q;es.append(dict(path=name,mode='100644',type='blob',sha=new))
 else:assert len(q)==1 and q[0]['sha']==old;q[0]['sha']=new
x=copy.deepcopy(trees)
setblob(x,'crate/Cargo.toml','a599530be8c133981bc3474c5673be41f62eb294','4813e7196b77c39287848f8b58cde6cc42187a5c')
setblob(x,'crate/src/scenarios.rs','6a6e5f0d65546c97f2bd18b127408f35a0d01c5f','888e9c8bad806986260119b727f35506bf53cad0')
setblob(x,'crate/src/species.rs','84bdfd51f2ad7307cf785a3f632108f54eeaed4a','580051e0590efd366a113cb4c273761015d9b777')
oldtree=compose(x);assert oldtree['root']=='e6386a067e9278e6003db3cae6fdd68275d360b6'
proof={}
for path,(a,b) in files.items():
 old=None if a is None else git(a);new=git(b)
 proof[path]=dict(oldGit=old,newGit=new,bytes=len(b),sha256=sha(b));setblob(x,path,old,new)
newtree=compose(x)
m=dict(scope='static isolated current v331 three-file source and test-only native/WASM public tick controls; no actual execution or release',oldCommit='cf73d78a2c3fee45b278e8b75c3c3d4600ac9645',oldTree=oldtree,newTree=newtree,sourceFiles=proof,
 patch=dict(bytes=patch.stat().st_size,git=git(patch.read_bytes()),sha256=sha(patch.read_bytes())),
 defaultUnchanged=True,exactResearchActualNonTestDraw=True,unrelatedMechanicalFactorsExcluded=True,originalBotanyLineNumbersAndWasmDefaultPreservedInText=True,
 existingCurrentCanopyGit='580051e0590efd366a113cb4c273761015d9b777',existingResearchCombinedCore='4c07768beaec6e1aefa0db65aede9a150909caa6',notNativeOrWasmBuilt=True)
(D/'static-proof.json').write_text(json.dumps(m,indent=2)+'\n');print(json.dumps(m,indent=2))
