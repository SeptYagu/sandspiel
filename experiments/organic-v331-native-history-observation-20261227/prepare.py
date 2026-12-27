#!/usr/bin/env python3
"""Exact candidate v331 source plus append-only observation in research test."""
from pathlib import Path
import json,copy,hashlib,difflib
D=Path(__file__).parent
git=lambda b:hashlib.sha1(b'blob '+str(len(b)).encode()+b'\0'+b).hexdigest()
sha=lambda b:hashlib.sha256(b).hexdigest()
old=(D/'source/crate/src/replay.rs').read_bytes();assert git(old)=='3ba680cf4bb886159f7c2b0e31b883e7a76fcc74'
new=old+(D/'append-observer.rs').read_bytes();assert new.startswith(old)
p='crate/src/replay.rs';patch=D/'test-only-observer.patch'
patch.write_text('diff --git a/'+p+' b/'+p+'\n'+''.join(difflib.unified_diff(old.decode().splitlines(keepends=True),new.decode().splitlines(keepends=True),fromfile='a/'+p,tofile='b/'+p,n=3)))
proof=json.load(open('sand-organic-second-reserve-v331-qualification-20261227/static-proof.json'))
trees=json.load(open('sand-canopy-formal-qualification-20261227/original-tree-entries.json'))
def tree(es):
 b=b''.join(e['mode'].lstrip('0').encode()+b' '+e['path'].encode()+b'\0'+bytes.fromhex(e['sha'])for e in sorted(es,key=lambda e:e['path']+('/'if e['type']=='tree'else'')))
 return hashlib.sha1(b'tree '+str(len(b)).encode()+b'\0'+b).hexdigest()
for q in trees.values():assert tree(q['tree'])==q['sha']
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
assert compose(x)==proof['newTree']
before=compose(x);setblob(x,p,git(old),git(new));after=compose(x)
z=dict(scope='append-only test observer; original history fixed tests and private replay function untouched; current standalone candidate unchanged; not executed',candidateSourceTree=before,observerTestTree=after,path=p,originalGit=git(old),originalBytes=len(old),newGit=git(new),newBytes=len(new),newSHA256=sha(new),appendBytes=len(new)-len(old),originalAllBytesUnchanged=True,patch=dict(bytes=patch.stat().st_size,git=git(patch.read_bytes()),sha256=sha(patch.read_bytes())),notNativeRun=True)
(D/'static-proof.json').write_text(json.dumps(z,indent=2)+'\n');print(json.dumps(z,indent=2))
