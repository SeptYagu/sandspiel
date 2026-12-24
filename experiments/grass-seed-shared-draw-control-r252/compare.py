"""Do not confuse an extra global random draw with paid ecological improvement."""
from pathlib import Path
import json,sys,os,hashlib,tempfile,shutil,subprocess
case,pp,oo=sys.argv[1:];p=Path(pp);o=Path(oo)
cases=['lake-s-default','lake-s-holdout','grass-u-default','grass-u-holdout'];modes=['two','own','shadow','local']
def read(p):return json.loads(p.read_bytes())
def write(p,v):p.write_text(json.dumps(v,sort_keys=True,indent=2)+'\n')
def sha(p):return hashlib.sha256(p.read_bytes()).hexdigest()
def seal(p):
 out={}
 for line in (p/'evidence.sha256').read_text().splitlines():
  h,n=line.split('  ./',1);assert n not in out and (p/n).resolve().is_relative_to(p.resolve()) and sha(p/n)==h;out[n]=h
 return out
if case=='summary':
 rs=[]
 for c in cases:
  d=p/('r252-'+c);mf=seal(d);assert all(k in mf for k in [m+'.json' for m in modes]+['result.json','r252_shared_shadow_and_local_draw_have_exactly_different_physical_effects.log'])
  r=read(d/'result.json');assert r['case']==c and r['source']==os.environ['GITHUB_SHA'];rs.append(r)
 write(o/'summary.json',{'source':os.environ['GITHUB_SHA'],'cases':rs,'positive':[r['case'] for r in rs if r['positive']],'allFourSeedTarget':all(r['arms']['local']['metric']['target'] for r in rs),'noProductionOrHardware':True});sys.exit()
assert case in cases;seal(p);hist=read(p/'result.json');assert hist['case']==case and (p/'source').read_text().splitlines()[:2]==['4e61b3303e464df837b4442231c027e678c144fa','6bf723383707af8a0e852a41a1a56bb5db5fc71d']
path=Path('.prior251/experiments/grass-hydrated-grain-dry-soil-r251/compare.py');assert sha(path)=='d333f012605e7733c635ee3a074c3b221931324f4ab567bafd4e9178d41646b5'
arms={};obs={};days={};reg=[]
for m in modes:
 v=read(o/(m+'.json'));meta=v.pop('r252');assert meta['mode']==m;f=meta['facts'];z=v['r251'];q=z['facts'];n=f['attempts'];win=f['acceptedDraws'];first=f['first'];assert 0<=win<=n
 assert z['mode']==('two' if m=='two' else 'own') and (bool(n)==(first is not None))
 if m in ('two','own'):assert v==read(p/(m+'.json'))
 if m=='two':assert n==win==0
 else:
  assert n>=len(q['firstReady']) and ((not q['paid']) if m=='shadow' else win==len(q['paid']))
  if n:
   t,k,par,i,mode,ch,roll,pre,post=first;assert mode=={'own':1,'shadow':2,'local':3}[m] and ch in (2,4) and 0<=roll<ch
   assert min(x[0] for x in q['firstReady'])==t and any(x[:4]==[t,k,par,i] for x in q['firstReady']) and ((pre==post)==(m=='local'))
 obs[m]=f;days[m]=[r['state'] for r in v['days']];assert len(days[m])==57
 if m=='two':arms[m]=hist['arms']['two'];continue
 with tempfile.TemporaryDirectory() as td:
  t=Path(td);shutil.copyfile(p/'two.json',t/'two.json');write(t/'own.json',v)
  subprocess.run([sys.executable,str(path),case,'.proof244',str(t)],check=True);r=read(t/'result.json')
  if m=='own':assert {k:w for k,w in hist.items() if k!='source'}=={k:w for k,w in r.items() if k!='source'}
  arms[m]=r['arms']['own']
  if m=='local':reg=list(r['regressions'])
for m in ('shadow','local'):
 a=obs['own']['first'];b=obs[m]['first'];assert (a is None)==(b is None)
 if a is not None:
  assert a[:4]==b[:4] and a[5]==b[5] and a[7]==b[7]
  if m=='shadow':assert a[6:9]==b[6:9]
def prefix(a,b):
 n=0
 for x,y in zip(a,b):
  if x!=y:break
  n+=1
 return n
a=arms['local'];b=arms['own'];A=a['metric'];B=b['metric']
for k in ('complete','direct','germs','rooted7','edible7','lateDirect','lifetimeTicks'):
 if A[k]<B[k]:reg.append(['r251-shared',k,B[k],A[k]])
for w,ref in B['windows'].items():
 for k in ('leafMeals','fullSeedEquivalentQ','miteBirths','foliage','fungi','wetFertileSurface'):
  x=ref[k];y=A['windows'][w][k]
  if (k in ('leafMeals','fullSeedEquivalentQ','miteBirths') and y<x) or (k in ('foliage','fungi','wetFertileSurface') and y*5<x*4 and x-y>32):reg.append(['r251-shared',w,k,x,y])
for w,x in b['inclusiveFood'].items():
 if int(w.split('-')[0])<15:continue
 if a['inclusiveFood'][w]<x:reg.append(['r251-shared',w,'wholeDelivered',x,a['inclusiveFood'][w]])
 for k in ('leafEnergyActuallyDelivered','miteFoodEnergyExceptPhysicalTiny'):
  x,y=b['transactions'][w][k],a['transactions'][w][k]
  if y<x:reg.append(['r251-shared',w,k,x,y])
assert not arms['shadow']['qualifying'].get('actuallyPaidAll',0)
positive=A['target'] and not reg and a['qualifying'].get('paidOwn7Edible',0)>0 and A['edible7']>arms['two']['metric']['edible7']
write(o/'result.json',{'source':os.environ['GITHUB_SHA'],'case':case,'arms':arms,'nativeDraws':obs,'originalWholeStatePrefixSamples':{m:prefix(days[m],days['two']) for m in modes},'regressions':reg,'positive':positive,'noProductionOrHardware':True})
