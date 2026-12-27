#!/usr/bin/env python3
"""Actual original publisher Git readback only. This does not claim public
network GET bytes. Use the actual locked independent proof to check unchanged
blob bytes and directly fetch every changed/new published raw Git blob."""
from pathlib import Path
import urllib.request,json,base64,hashlib,zipfile,re,sys
BASE='https://api.github.com/repos/SeptYagu/sandspiel'
SRC='b3c50469510db35da72c80f4edbbe55bfe9caf03'
SRC_TREE='b2d64abc6c85461ecbc43b87c6914ae123d0b2d4'
ROLLBACK='b0c7c7688f4f0a832ab858644082fb5cf16d1338'
ROLLBACK_TREE='275d0af49da45edfa2383ce49e541c2f73dc7f34'
WASM='867aef13b9199a2a132b.module.wasm'
H=lambda b:hashlib.sha256(b).hexdigest()
J=lambda b:hashlib.sha1(('blob '+str(len(b))+'\0').encode()+b).hexdigest()
R=lambda b:dict(bytes=len(b),sha256=H(b),git=J(b))
def get(path):
 with urllib.request.urlopen(BASE+path,timeout=35)as r:
  assert r.status==200
  return json.load(r)
def files(t):
 assert not t['truncated']
 a={x['path']:{k:x[k]for k in ('mode','size','sha')}for x in t['tree']if x['type']=='blob'}
 assert len(a)==55 and all(x['mode']=='100644' for x in a.values())
 return a
def gitblob(sha):
 j=get('/git/blobs/'+sha);assert j['sha']==sha and j['encoding']=='base64'
 b=base64.b64decode(j['content']);assert len(b)==j['size'] and J(b)==sha
 return b
def audit(prior,rawdir):
 z=zipfile.ZipFile(prior);assert H(prior.read_bytes())=='a1d89e3978f42e4bc427884f8a75bb6eb5f593deedcc8741462fd18cf424f265'
 master=get('/git/ref/heads/master');assert master['object']['sha']==SRC
 c=get('/git/commits/'+SRC);assert c['tree']['sha']==SRC_TREE
 rb=get('/git/commits/'+ROLLBACK);assert rb['tree']['sha']==ROLLBACK_TREE
 ref=get('/git/ref/heads/uz801-dist');sha=ref['object']['sha'];assert sha!=ROLLBACK
 d=get('/git/commits/'+sha);assert d['sha']==sha and d['message']=='Build '+SRC and [p['sha']for p in d['parents']]==[ROLLBACK]
 assert d['committer']['email']=='41898282+github-actions[bot]@users.noreply.github.com'
 nt=get('/git/trees/'+d['tree']['sha']+'?recursive=1');ot=get('/git/trees/'+ROLLBACK_TREE+'?recursive=1');nf,of=files(nt),files(ot)
 prior_files={n.removeprefix('dist/'):z.read(n)for n in z.namelist()if n.startswith('dist/')}
 assert len(prior_files)==55
 rawdir.mkdir();actual={};shared=[];fetched=[]
 for path,x in sorted(nf.items()):
  if path in prior_files and J(prior_files[path])==x['sha']:
   b=prior_files[path];assert len(b)==x['size'];shared.append(path)
  else:
   b=gitblob(x['sha']);assert len(b)==x['size']
   p=rawdir/path;p.parent.mkdir(parents=True,exist_ok=True);p.write_bytes(b);fetched.append(path)
  actual[path]=R(b)
 assert actual[WASM]==dict(bytes=208104,sha256='87c818e03d87c709eb87b3eeb3b474c7579de770cd76b3e88d8b4858f950744d',git='89c4c5bcc1b9f747bb4c7332e4bb537816e070f1')
 # Directly fetch actual new Git WASM as well even if exact preflight ID.
 w=gitblob(nf[WASM]['sha']);assert R(w)==actual[WASM] and w==prior_files[WASM];(rawdir/WASM).write_bytes(w)
 marker=(rawdir/'build-commit.txt').read_bytes()if 'build-commit.txt'in fetched else prior_files['build-commit.txt']
 assert marker==SRC.encode()+b'\n'
 index=(rawdir/'index.html').read_bytes();assert SRC.encode()in index and b'v0.1.333'in index
 css=re.search(rb'/styles\.[0-9a-f]{16}\.css',index);assert css and actual[css.group().decode()[1:]]==actual['styles.css']
 refs=re.findall(rb'(?:src|href)=["\'](/[^"\']+?\.(?:js|css))["\']',index)
 assert refs and all(x[1:].decode()in nf and re.search(rb'\.[0-9a-f]{16,}\.\w+$',x)for x in refs)
 return dict(scope='Actual #333 original locked publisher Git branch and all 55 file raw identities verified; not actual network public 55 raw GET',actualMaster=master,actualSourceCommit=c,actualRollbackCommit=rb,actualRollingDistRef=ref,actualPublishedCommit=d,actualPublishedTree=nt,actualRollbackTree=ot,actualAll55GitFileIdentities=actual,actualRawChangedFetchedDirectly=fetched,actualPriorPreflightExactSharedPaths=shared,actualDirectlyFetchedOfficialWasm=R(w),actualPublicRaw55NotClaimed=True,actualDefaultWasmByteExactPrior=True,actualBuildMarker=marker.decode().strip(),actualVersion='v0.1.333',actualDistPreviousOnlyPaths=sorted(set(of)-set(nf)),actualDistNewOnlyPaths=sorted(set(nf)-set(of)),actualSameNamedDistChanged=sorted(n for n in set(of)&set(nf)if of[n]!=nf[n]))
if __name__=='__main__':
 print(json.dumps(audit(Path(sys.argv[1]),Path(sys.argv[2])),indent=2))
