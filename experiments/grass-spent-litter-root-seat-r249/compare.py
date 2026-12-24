"""Audit physically paid transfers, separately report true survivors and original food web windows."""
from pathlib import Path
from collections import Counter
import json,hashlib,os,sys,tempfile,subprocess,shutil
case,pp,oo=sys.argv[1:];p=Path(pp);o=Path(oo);cases=['lake-s-default','lake-s-holdout','grass-u-default','grass-u-holdout'];D=9600
def read(p):return json.loads(p.read_bytes())
def digest(p):return hashlib.sha256(p.read_bytes()).hexdigest()
def seal(p):
 seen={}
 for l in (p/'evidence.sha256').read_text().splitlines():
  h,n=l.split('  ./',1);assert n not in seen and (p/n).resolve().is_relative_to(p.resolve()) and digest(p/n)==h;seen[n]=h
 return seen
def write(p,v):p.write_text(json.dumps(v,sort_keys=True,indent=2)+'\n')
if case=='summary':
 rows=[]
 for c in cases:
  d=p/('r249-'+c);h=seal(d);assert all(k in h for k in ['result.json','r249_only_spent_paid_singleton_seats_on_next_actual_substrate.log','control.json','seated.json']);v=read(d/'result.json');assert v['case']==c and v['source']==os.environ['GITHUB_SHA'];rows.append(v)
 write(o/'summary.json',{'source':os.environ['GITHUB_SHA'],'cases':rows,'allFourSeedTarget':all(z['arms']['seated']['metric']['target'] for z in rows),'positive':[z['case'] for z in rows if z['positive']],'noAutomaticProduction':True});sys.exit()
assert case in cases
orig=Path('.proof247');seal(orig);seal(p)
assert (p/'source').read_text().splitlines()[:2]==['93b7edf4f7578295263778ca979f2729464ee442','599c606280086eca882b78af29b6ff8fd4caea67']
assert (orig/'source').read_text().splitlines()[:2]==['b0f06d76f878d4a3ef13bc533be33b64fe5a3660','b73cf4b29c3c7d0f1070647e0de4d0bdd8b1044d']
assert read(orig/'result.json')['source']=='b0f06d76f878d4a3ef13bc533be33b64fe5a3660' and read(orig/'result.json')['case']==case
older=Path('.prior247/experiments/grass-settling-litter-seedbed-r247/compare.py')
assert digest(older)=='1b03f9a1616da24a931ffb3c8eea0b95e1828d57f3571f0b7d12d94952ad3759'
arms={};reg=[]
for m in ('control','seated'):
 v=read(o/(m+'.json'));obs=v.pop('r249');assert obs['mode']==m and v['r247']['mode']=='resting' and v['r246']['mode']=='litter'
 if m=='control':assert v==read(p/'resting.json') # complete R248 replay including all 57 budget edges, RNG, original stock outcomes and support-movement receipts
 v.pop('r248');G={r[0]:r for r in v['realGerminatedDirectChildren']};S={r[0]:r for r in v['newRealDirectSeeds']};M={r[0] for r in v['originalParents']};assert len(M)==100
 paid={r[2]:r for r in v['r246']['facts']['paid']};counts=Counter();ids=set(); sites=[]
 for t,seed,id,mom,i,j,under,decay,e,pack,born,ti,tj,moved,ci,cj,ai,aj,bstamp in obs['sites']:
  assert id not in ids and j==i+1 and under in [22,23] and moved==int(m=='seated') and bstamp==born and e==19
  ids.add(id);r=paid[id];assert r[:6]==[t,seed,id,mom,i,j] and r[6]==17 and r[7]==0 and r[8]==r[9]==decay and r[11]==(pack&15)
  assert (ci,cj,ai,aj)==((23,11,tj,ti) if moved else (11,23,ti,tj))
  counts['allEligible']+=1
  if mom not in M:continue
  assert G[id][:3]==[id,seed,t] and S[seed][1]==mom
  counts['F0paidEligible']+=1;own=G[id][4]
  if own:counts['own7root']+=int(bool(own[0]));counts['own7edible']+=int(bool(own[1]))
  end=G[id][3]
  if end and end[0]-t<=D:counts['d1'+end[1]]+=1
  sites.append([id,seed,mom,t,under,own,end])
 with tempfile.TemporaryDirectory() as tmp:
  tmp=Path(tmp);shutil.copyfile(orig/'litter.json',tmp/'litter.json');write(tmp/'resting.json',v)
  subprocess.run([sys.executable,str(older),case,'.proof239',str(tmp)],check=True);k=read(tmp/'result.json')
  if m=='control':
   reference=read(orig/'result.json');assert {kk:vv for kk,vv in k.items() if kk!='source'}=={kk:vv for kk,vv in reference.items() if kk!='source'}
  pr=k['metrics']['resting'];econ=k['actualCalories']['resting']
  if m=='seated':reg=list(k['regressions'])
 energy={}
 for lo,hi in [(1,7),(8,14),(15,28),(29,42),(43,56),(15,56),(1,56)]:
  A,B=(v['r244']['days'][i]['calories'] for i in (lo-1,hi));coarse=sum(B[:4])-sum(A[:4]);q=v['r239']['days'][hi]['actual']['actualEaten']-v['r239']['days'][lo-1]['actual']['actualEaten'];assert q>=0;energy[f'{lo}-{hi}']=coarse+7*q
 arms[m]={'metric':pr,'transactions':econ,'inclusiveFood':energy,'paid':dict(counts),'identities':sites}
a,b=(arms[m]['metric'] for m in ('seated','control'))
for k in ('complete','direct','germs','rooted7','edible7','lateDirect','lifetimeTicks'):
 if a[k]<b[k]:reg.append(['r248-resting',k,b[k],a[k]])
for w,B in b['windows'].items():
 A=a['windows'][w]
 for k in ('leafMeals','fullSeedEquivalentQ','miteBirths','foliage','fungi','wetFertileSurface'):
  x,y=B[k],A[k]
  if (k in ('leafMeals','fullSeedEquivalentQ','miteBirths') and y<x) or (k in ('foliage','fungi','wetFertileSurface') and y*5<x*4 and x-y>32):reg.append(['r248-resting',w,k,x,y])
for w,x in arms['control']['inclusiveFood'].items():
 y=arms['seated']['inclusiveFood'][w]
 if int(w.split('-')[0])>=15 and y<x:reg.append(['r248-resting',w,'wholeFoodActuallyDelivered',x,y])
for w,row in arms['control']['transactions'].items():
 if int(w.split('-')[0])>=15:
  for k in ['leafEnergyActuallyDelivered','miteFoodEnergyExceptPhysicalTiny']:
   y=arms['seated']['transactions'][w][k]
   if y<row[k]:reg.append(['r248-resting',w,k,row[k],y])
C=arms['control']['paid'];A=arms['seated']['paid']
positive=a['target'] and A.get('own7edible',0)>C.get('own7edible',0) and not reg
write(o/'result.json',{'source':os.environ['GITHUB_SHA'],'case':case,'arms':arms,'regressions':reg,'positive':positive,'noProductionOrHardware':True})
