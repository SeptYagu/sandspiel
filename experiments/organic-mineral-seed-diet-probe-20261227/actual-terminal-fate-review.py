#!/usr/bin/env python3
"""Re-read exact actual prior terminal records, not a new simulation."""
from pathlib import Path
import collections,json,base64,zipfile,io,hashlib,sys
def sha(b):return hashlib.sha256(b).hexdigest()
def git(b):return hashlib.sha1(b'blob '+str(len(b)).encode()+bytes([0])+b).hexdigest()
old,new=map(Path,sys.argv[1:3]);out={}
for label,D,msha in [('stock',old,'cfa9f30350eea4d79e4ca9f621113b5370d5ee16'),('organic',new,'0e104425a6bc6f0006ba917ae7c12ece65b7282c')]:
 m=(D/'manifest.json').read_bytes();assert git(m)==msha
 j=json.loads(m)
 for map in ('grass-300','wet-300'):
  a=next(x for x in j['actualOriginalZIPs']if x['name'].endswith(map)and ('stock' in x['name'] if label=='stock'else 'field' in x['name']))
  raw=base64.decodebytes((D/a['encodedPath']).read_bytes());assert len(raw)==a['raw']['bytes']and sha(raw)==a['raw']['sha256']and git(raw)==a['raw']['git']
  with zipfile.ZipFile(io.BytesIO(raw))as z:
   file='actual-field/actual-terminal-trial.json';r=z.read(file);s=a['entries'][file]
   assert len(r)==s['bytes']and sha(r)==s['sha256']and git(r)==s['git']
  rows=json.loads(r)['records']
  seeds=[(i,x)for i,x in enumerate(rows)if x['species']=='Seed'and x['parent']is not None and x['parent']<100]
  ids={i for i,x in seeds};g1=[(i,x)for i,x in enumerate(rows)if x['species']=='Plant'and x['parent'] in ids]
  fate=lambda r:r['finish'][1]if r['finish']is not None else 'Alive'
  def census(v):return dict(collections.Counter(fate(x)for i,x in v))
  out[map+'-'+label]=dict(artifact=a['artifactId'],actualTrialSHA256=sha(r),trueDirectSeedCount=len(seeds),trueDirectSeedTerminalFates=census(seeds),
   actualG1Individuals=len(g1),actualG1TerminalFates=census(g1),
   allTrueDirectSeeds=[dict(id=i,parent=x['parent'],birth=x['birth'],finish=x['finish'])for i,x in seeds],
   allTrueG1Individuals=[dict(id=i,seedId=x['parent'],birth=x['birth'],finish=x['finish'])for i,x in g1])
assert out['grass-300-stock']['trueDirectSeedTerminalFates']=={'Eaten':230,'Germinated':30}
assert out['grass-300-organic']['trueDirectSeedTerminalFates']=={'Eaten':262,'Germinated':24}
print(json.dumps(dict(scope='actual archived native terminal F0 seed/G1 outcomes, no causal alternatives or new run',fields=out),indent=2))
