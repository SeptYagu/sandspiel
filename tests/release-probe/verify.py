#!/usr/bin/env python3
"""Read-only comparison against ONE exact Git distribution, not a build or deploy."""
import argparse, hashlib, json, os, pathlib, re, subprocess, urllib.request, urllib.parse
p=argparse.ArgumentParser()
for k in ('repo','source','dist','base','out'): p.add_argument('--'+k,required=True)
p.add_argument('--previous-dist')
a=p.parse_args()
assert re.fullmatch('[0-9a-f]{40}',a.source) and re.fullmatch('[0-9a-f]{40}',a.dist)
base=a.base.rstrip('/')
live=base=='https://sandspiel.yagu1.us.ci'
assert live or re.fullmatch(r'http://127\.0\.0\.1:[0-9]+',base),base
ua=os.environ.get('SAND_APPROVED_SMOKE_UA') if live else 'offline-synthetic-smoke'
if not ua: raise SystemExit('No verified stats-excluded UA provided; do not attempt public checks.')
def git(*args): return subprocess.check_output(['git','-C',a.repo,*args])
assert git('show','-s','--format=%s',a.dist).decode().strip()=='Build '+a.source
if a.previous_dist: assert git('show','-s','--format=%P',a.dist).decode().strip()==a.previous_dist
rows=git('ls-tree','-rz',a.dist).split(b'\0')[:-1]
blobs={}
for r in rows:
 meta,path=r.split(b'\t',1);mode,typ,oid=meta.split();path=path.decode()
 assert typ==b'blob' and mode in (b'100644',b'100755') and not {'..','.',''}.intersection(path.split('/')),path
 blobs[path]=git('cat-file','blob',oid)
assert blobs['build-commit.txt']==(a.source+'\n').encode()
assert a.source.encode() in blobs['index.html'] and 'LICENSE.txt' in blobs
assert any(k.endswith('.module.wasm') for k in blobs)
css=re.search(rb'/((?:styles\.)[0-9a-f]{16}\.css)',blobs['index.html']).group(1).decode()
assert blobs[css]==blobs['styles.css']
class NoRedirect(urllib.request.HTTPRedirectHandler):
 def redirect_request(self,*args): return None
op=urllib.request.build_opener(NoRedirect)
manifest={}
proof=[]
def check(path,url,mode):
 req=urllib.request.Request(base+url,headers={'User-Agent':ua,'Accept-Encoding':'identity',**({'Cache-Control':'no-cache'} if mode=='bust' else {})})
 with op.open(req,timeout=20) as resp:
  assert resp.status==200 and resp.geturl()==base+url
  data=resp.read(len(blobs[path])+1); assert data==blobs[path],(url,'wrong bytes')
  if path in ('index.html','build-commit.txt') or url=='/': proof.append([url,resp.headers.get('Cache-Control'),resp.headers.get('Age')])
for path in sorted(blobs):
 check(path,'/'+urllib.parse.quote(path),'canonical')
 manifest['/'+path]=hashlib.sha256(blobs[path]).hexdigest()
for path,url in [('index.html','/'),('build-commit.txt','/build-commit.txt'),('index.html','/index.html')]:
 check(path,url+('?verify='+a.source if url!='/' else ''),'bust' if url!='/' else 'canonical')
check('index.html','/?verify='+a.source,'bust')
out=pathlib.Path(a.out);out.mkdir(parents=True,exist_ok=True)
(out/'manifest.json').write_text(json.dumps(manifest,sort_keys=True))
print(json.dumps(dict(source=a.source,dist=a.dist,file_count=len(blobs),bytes=sum(map(len,blobs.values())),root=base,entry_cache=proof,manifest_sha256=hashlib.sha256((out/'manifest.json').read_bytes()).hexdigest())))
