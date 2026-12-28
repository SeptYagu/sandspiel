#!/usr/bin/env python3
"""Actual prior root-only versus root+second-reserve F0 offspring decomposition.
Counts real births in overlapping / nonoverlapping life windows of a given
paired D0 mother. A difference is descriptive, not credited to individual
payments. Do not compare raw descendant IDs across divergent trajectories.
"""
import json, hashlib, sys
from pathlib import Path
from collections import Counter
root=Path(sys.argv[1]) if len(sys.argv)>1 else Path('.')
hist=root/'sand-organic-root-mineral-run116-actual-20261227'
trial=root/'sand-organic-v331-standalone-field-run126-actual-20261227'
result={}
def load(p):
 L=[json.loads(x)for x in(p/'actual-native-lineage.ndjson').read_text().splitlines()]
 T=json.loads((p/'actual-terminal-trial.json').read_text())
 assert T['no_expiry'] is False and L[-1]['individualF0']==100
 R=T['records'];F=R[:100]
 assert all(f['species']=='Plant'and f['birth']==L[0]['physical']['tick'] and not f['arrival']and f['parent']is None for f in F)
 D=L[-1]['deadline']
 kids=[(i,r['birth'],r['parent'])for i,r in enumerate(R)if r['species']=='Seed' and r['parent']in range(100) and r['birth']<=D]
 ids=list(L[-2]['lineage']['directF0SeedIds'])
 assert len(kids)==L[-2]['lineage']['directF0SeedCountByNormalDeadline'] and len(kids)==len(set(i for i,t,m in kids))
 assert {(z['seedId'],z['birthTick'],z['parentF0']) for z in ids if z['birthTick']<=D}==set(kids)
 s=L[0]['physical']['tick']
 for _,t,m in kids: assert F[m]['birth']<t and (F[m]['finish']is None or t<=F[m]['finish'][0])
 ends=[min(D,r['finish'][0])if r['finish']else D for r in F]
 return (L[0],s,D,ends,kids)
for scene in ['grass-300','wet-300']:
 A,start,deadline,ends0,kids0=load(hist/scene/'actual-field')
 B,start2,d2,ends1,kids1=load(trial/scene/'actual-field')
 assert A==B and start2==start and deadline==d2
 shared=[min(x,y)for x,y in zip(ends0,ends1)]
 ends=[ends0,ends1]; births=[kids0,kids1]
 bounds=[('all',start,deadline),('D1-3',start,start+3*9600),('D4-5',start+3*9600,start+5*9600),('D6-20',start+5*9600,start+20*9600),('D21-29',start+20*9600,start+29*9600),('D30-deadline',start+29*9600,deadline)]
 report={}
 for label,lo,hi in bounds:
  arms=[]
  duration=lambda j:max(0,min(hi,j)-lo)
  for j,k in enumerate(births):
   within=Counter(m for _,t,m in k if lo<t<=hi and t<=shared[m])
   exclusive=Counter(m for _,t,m in k if lo<t<=hi and t>shared[m])
   sn=sum(within.values());ex=sum(exclusive.values());exposure=sum(map(duration,ends[j]));ss=sum(map(duration,shared))
   assert sn+ex==sum(lo<t<=hi for _,t,m in k)and ss<=exposure
   arms.append(dict(actualDirectSeeds=sn+ex,sharedLiveWindowSeeds=sn,extraOwnSurvivalWindowSeeds=ex,
      positiveMothersShared=len(within),positiveMothersExtra=len(exclusive),
      identicalMotherRiskTicks=ss,additionalOwnRiskTicks=exposure-ss,allMotherExposureTicks=exposure))
  a,b=arms;ds=b['sharedLiveWindowSeeds']-a['sharedLiveWindowSeeds'];de=b['extraOwnSurvivalWindowSeeds']-a['extraOwnSurvivalWindowSeeds']
  assert ds+de==b['actualDirectSeeds']-a['actualDirectSeeds']
  report[label]=dict(rootOnly=a,secondReserve=b,deltaBirthsWithinSharedLifetime=ds,deltaBirthsInExclusiveLifeTails=de)
 for j in ['rootOnly','secondReserve']:
  for key in ['actualDirectSeeds','sharedLiveWindowSeeds','extraOwnSurvivalWindowSeeds','identicalMotherRiskTicks','additionalOwnRiskTicks','allMotherExposureTicks']:
   assert report['all'][j][key]==sum(report[l][j][key]for l,_,_ in bounds[1:])
 result[scene]=report
print(json.dumps(dict(measure='actual F0 true seeds no later than fixed original deadline; same paired D0 mother, last alive endpoint tick inclusive; 9600 ticks/day; explicit historical root-only #116 versus #126. Extra-own survival tails exclude shared lifetime; not a causal calculation or new simulation.',result=result),indent=2))
