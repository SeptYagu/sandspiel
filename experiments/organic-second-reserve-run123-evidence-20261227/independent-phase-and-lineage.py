#!/usr/bin/env python3
"""Only real #122/#123 terminal Trial and paid receipts; later IDs not paired."""
from pathlib import Path
import collections,json,sys,hashlib
oldroot,newroot=map(Path,sys.argv[1:3]); rows=lambda p:[json.loads(l)for l in p.read_text().splitlines()]
phase=[(1,3),(4,5),(6,20),(21,29),(30,35),(36,42)]
def g1(r,i):
 x=r[i];return x['species']=='Plant'and x['parent'] is not None and r[x['parent']]['species']=='Seed'and r[x['parent']]['parent'] is not None and r[x['parent']]['parent']<100
def summarize(p,new):
 t=(p/'actual-field/actual-terminal-trial.json').read_bytes();r=json.loads(t)['records']
 assert all(x['birth']==1199 and x['species']=='Plant' and x['parent']is None and not x['arrival']for x in r[:100])
 seed=[(i,x)for i,x in enumerate(r) if x['species']=='Seed'and x['parent']is not None]
 f0=[(i,x)for i,x in seed if x['parent']<100];f0id={i for i,x in f0}
 g1s=[(i,x)for i,x in enumerate(r) if g1(r,i)]
 assert {x['parent']for i,x in g1s}=={i for i,x in f0 if x['finish']and x['finish'][1]=='Germinated'}
 payments=[x for day in rows(p/'actual-field/actual-organic-payment-days.ndjson')for x in day['actualPayments']]
 for x in payments:
  assert (x['rootMineralBefore'],x['rootMineralAfter']) in ((0,1),(1,2))and x['donorMineralBefore']==x['donorMineralAfter']+1
  assert x['rootWater']>0 and x['donorWater']>0 and x['donorTemperature']>0 and r[x['owner']]['species']=='Plant'
  assert r[x['owner']]['birth']<=x['tick'] and (r[x['owner']]['finish']is None or x['tick']<=r[x['owner']]['finish'][0])
 extra=[x for x in payments if x['rootMineralBefore']==1];assert new or not extra
 gp=collections.defaultdict(list)
 for x in extra:gp[x['owner']].append(x)
 actual_mites=[(i,x)for i,x in enumerate(r)if x['species']=='Mite'and x['parent'] is not None]
 for i,x in actual_mites:assert r[x['parent']]['species']=='Mite'and r[x['parent']]['birth']<=x['birth']
 phases=[]
 for a,b in phase:
  lo=1199+(a-1)*9600;hi=1199+b*9600
  f=[(i,x)for i,x in f0 if lo<x['birth']<=hi];s=[(i,x)for i,x in seed if lo<x['birth']<=hi]
  g=[(i,x)for i,x in g1s if lo<x['birth']<=hi];m=[(i,x)for i,x in actual_mites if lo<x['birth']<=hi]
  p0=[x for x in payments if lo<x['tick']<=hi and x['owner']<100]
  p1=[x for x in extra if lo<x['tick']<=hi]
  phases.append(dict(dayFirst=a,dayLast=b,loExclusive=lo,hiInclusive=hi,trueDirectF0Seeds=len(f),allParentSeeds=len(s),trueG1Births=len(g),trueMiteBirths=len(m),
    trueF0OrganicMineralPays=len(p0),trueSecondMineralF0Pays=sum(x['owner']<100 for x in p1),trueSecondMineralG1Pays=sum(g1(r,x['owner'])for x in p1),
    trueSecondMineralOtherPays=sum(x['owner']>=100 and not g1(r,x['owner'])for x in p1),
    trueF0SeedIds=[i for i,x in f],trueG1PlantIds=[i for i,x in g]))
 for k,n in [('trueDirectF0Seeds',len(f0)),('allParentSeeds',len(seed)),('trueG1Births',len(g1s)),('trueMiteBirths',len(actual_mites))]:assert sum(x[k]for x in phases)==n
 owners=[]
 for i,v in sorted(gp.items()):
  x=r[i];first=min(p['tick']for p in v);last=max(p['tick']for p in v)
  actual=[(j,y)for j,y in seed if y['parent']==i and y['birth']>=first]
  owners.append(dict(owner=i,group='F0' if i<100 else'G1'if g1(r,i)else'OtherPlant',actualBirth=x['birth'],actualParent=x['parent'],actualFinish=x['finish'],
   actualFirstPay=first,actualLastPay=last,payments=v,actualObservedTicksAfterLast=(x['finish'][0]if x['finish']else 404399)-last,
   actualDirectSeedsAfterFirstPay=[dict(seedId=j,birth=y['birth'],finish=y['finish'])for j,y in actual],
   actualDirectSeedsAfterLastPay=[j for j,y in actual if y['birth']>=last]))
 return dict(terminalTrialSHA256=hashlib.sha256(t).hexdigest(),F0SeedCauses=dict(collections.Counter(x['finish'][1]if x['finish']else'Alive'for i,x in f0)),
    G1PlantCauses=dict(collections.Counter(x['finish'][1]if x['finish']else'Alive'for i,x in g1s)),
    trueG1F0SeedsWhoseMothersReceivedSecondN=sum(r[x['parent']]['parent']in gp for i,x in g1s),actualG1SecondNRecipients=sum(x['group']=='G1'for x in owners),
    actualF0SeedDirectBeforeExtraOwnerBirths=[i for i,x in f0 if x['parent'] in gp and x['birth']<min(p['tick']for p in gp[x['parent']])],
    actualSecondNRecipients=owners,actualSecondN=len(extra),F0SeedTotal=len(f0),trueAllParentSeeds=len(seed),trueMiteBirths=len(actual_mites),
    actualF0TrueGerminations=len(g1s),actualG1Alive=sum(x['finish'] is None for i,x in g1s),phases=phases)
data={}
for scene in ('grass-300','wet-300'):
 old=summarize(oldroot/scene,False);new=summarize(newroot/scene,True)
 data[scene]=dict(old=old,new=new)
print(json.dumps(dict(scope='actual native original Trial/payments only; post-payment same-owner births are association, not a causal or counterfactual claim',fields=data),indent=2))
