#!/usr/bin/env python3
"""Current exact standalone v331 candidate + existing native field harness + append-only standalone field tests."""
from pathlib import Path
import json,hashlib,copy,difflib
D=Path(__file__).parent
git=lambda b:hashlib.sha1(b'blob '+str(len(b)).encode()+b'\0'+b).hexdigest()
sha=lambda b:hashlib.sha256(b).hexdigest()
old=(D/'source/crate/src/root_organic_mineral_field_research.rs').read_bytes()
assert git(old)=='2bb157ddf3b5c2cb20eeabdd5508eeaf81bf1599'
new=old+(D/'field-append.rs').read_bytes();assert new.startswith(old)
p='crate/src/root_organic_mineral_field_research.rs';patch=D/'test-only-standalone-field.patch'
patch.write_text('diff --git a/'+p+' b/'+p+'\n'+''.join(difflib.unified_diff(old.decode().splitlines(keepends=True),new.decode().splitlines(keepends=True),fromfile='a/'+p,tofile='b/'+p,n=3)))
proof=json.load(open('sand-organic-second-reserve-v331-qualification-20261227/static-proof.json'));oldh=json.load(open('sand-organic-root-mineral-proposal-20261227/static-patchproof.json'))
trees=json.load(open('sand-canopy-formal-qualification-20261227/original-tree-entries.json'))
def tree(es):
 b=b''.join(e['mode'].lstrip('0').encode()+b' '+e['path'].encode()+b'\0'+bytes.fromhex(e['sha'])for e in sorted(es,key=lambda e:e['path']+('/'if e['type']=='tree'else'')))
 return hashlib.sha1(b'tree '+str(len(b)).encode()+b'\0'+b).hexdigest()
for x in trees.values():assert tree(x['tree'])==x['sha']
def compose(x):
 ts=tree(x['s']['tree']);next(e for e in x['c']['tree']if e['path']=='src')['sha']=ts
 tc=tree(x['c']['tree']);next(e for e in x['r']['tree']if e['path']=='crate')['sha']=tc
 return dict(root=tree(x['r']['tree']),crate=tc,src=ts)
def setblob(x,path,prev,nxt):
 k='c'if path=='crate/Cargo.toml'else's';name=path.split('/')[-1];es=x[k]['tree'];q=[a for a in es if a['path']==name]
 if prev is None:assert not q;es.append(dict(path=name,mode='100644',type='blob',sha=nxt))
 else:assert len(q)==1 and q[0]['sha']==prev;q[0]['sha']=nxt
x=copy.deepcopy(trees)
setblob(x,'crate/Cargo.toml','a599530be8c133981bc3474c5673be41f62eb294','4813e7196b77c39287848f8b58cde6cc42187a5c')
setblob(x,'crate/src/scenarios.rs','6a6e5f0d65546c97f2bd18b127408f35a0d01c5f','888e9c8bad806986260119b727f35506bf53cad0')
setblob(x,'crate/src/species.rs','84bdfd51f2ad7307cf785a3f632108f54eeaed4a','580051e0590efd366a113cb4c273761015d9b777')
assert compose(x)==proof['oldTree']
for k,v in proof['sourceFiles'].items():setblob(x,k,v['oldGit'],v['newGit'])
assert compose(x)==proof['newTree'];core=compose(x)
for k,v in oldh['testOnly'].items():setblob(x,k,v['oldGit'],v['newGit'])
base=compose(x);setblob(x,p,git(old),git(new));newtree=compose(x)
m=dict(scope='current isolated standalone v331 candidate unchanged; existing actual #116 field harness plus two appended observer tests; no native new run',
 candidateTree=core,baseHarnessTree=base,newTestTree=newtree,path=p,oldGit=git(old),oldBytes=len(old),newGit=git(new),newBytes=len(new),newSHA256=sha(new),appendOnly=True,
 patch=dict(bytes=patch.stat().st_size,git=git(patch.read_bytes()),sha256=sha(patch.read_bytes())),notNativeRun=True)
(D/'static-proof.json').write_text(json.dumps(m,indent=2)+'\n');print(json.dumps(m,indent=2))
