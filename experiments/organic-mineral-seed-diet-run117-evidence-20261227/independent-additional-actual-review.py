#!/usr/bin/env python3
"""Additional real native event/context and earlier candidate field ledger review."""
import pathlib,json,collections,hashlib,sys
D=pathlib.Path(sys.argv[1]);P=pathlib.Path(sys.argv[2])
rows=[x for l in open(D/'actual-f0-seed-meal-opportunities.ndjson')for x in json.loads(l)['receipts']]
assert len(rows)==262
cc=collections.Counter();delta=collections.Counter();ev=collections.Counter()
for r in rows:
 a=[v for v in r['actualEligibleAdjacentAlternatives']if v['class']=='partial-plant']
 ev['mealEvents']+=1;ev['anyOtherFood']+=bool(r['actualEligibleAdjacentAlternatives']);ev['noOtherFood']+=not r['actualEligibleAdjacentAlternatives'];ev['hidden']+=r['selectedHiddenSeed']
 if not a:continue
 z=r['actualEaterPostResources'];p=[v['modeledOrdinaryMealPostResources'] for v in a]
 cc['events']+=1;cc['equalOrBetterEnergy']+=any(v[0]>=z[0]for v in p);cc['equalOrBetterWater']+=any(v[1]>=z[1]for v in p);cc['equalOrBetterMineral']+=any(v[2]>=z[2]for v in p)
 cc['noWorseWn']+=any(v[1]>=z[1]and v[2]>=z[2]for v in p)
 cc['altBroodEnergyAndPositiveWn']+=any(v[0]>=72 and v[1]>0 and v[2]>0 for v in p)
 cc['realSeedPostBroodEnergyAndPositiveWn']+=z[0]>=72 and z[1]>0 and z[2]>0
 cc['allAltWaterLower']+=all(v[1]<z[1]for v in p);cc['allAltMineralLower']+=all(v[2]<z[2]for v in p)
 for v in p:delta[tuple(v[k]-z[k]for k in range(3))]+=1
assert ev['anyOtherFood']==163 and ev['noOtherFood']==99 and ev['hidden']==12 and cc['events']==137 and sum(delta.values())==242
assert cc['allAltMineralLower']==135 and cc['allAltWaterLower']==104 and cc['noWorseWn']==0
W=P/'archive/independent-actual-review.json';w=json.load(open(W))['fields']['wet-300']
a=w['originalActualMiteBirths']['calendarDayLatest'];b=w['candidateActualMiteBirths']['calendarDayLatest']
windows={f'{lo}-{hi}':[sum(v[0]for k,v in x.items()if lo<=int(k)<=hi)for x in(a,b)]for lo,hi in [(6,20),(21,29),(1,42)]}
assert windows=={'6-20':[0,184],'21-29':[470,267],'1-42':[471,451]}
seeds=w['D6to20']['newActualDirectF0SeedIds'];parents=set(r[1]for r in seeds);miners=set(w['D6to20']['actualPaidF0Owners'])
overlap=dict(newTrueSeedCount=len(seeds),actualSeedMothers=len(parents),actualMineralRecipientMothers=len(miners),matchingMotherIds=sorted(parents&miners),trueSeedIdsFromOverlap=[[i,p,t]for i,p,t in seeds if p in miners])
assert (len(seeds),len(parents),len(miners),len(parents&miners),len(overlap['trueSeedIdsFromOverlap']))==(25,15,11,4,9)
t=P/'grass-300/actual-field/actual-terminal-trial.json';rec=json.load(open(t))['records']
ids={i for i,x in enumerate(rec)if x['species']=='Seed'and x['parent']is not None and x['parent']<100}
g=[(i,x,rec[x['parent']])for i,x in enumerate(rec)if x['species']=='Plant'and x['parent'] in ids]
det=[(i,x,s)for i,x,s in g if x['finish'][1]=='Detached']
surv=[]
for i,x,s in det:
 duration=x['finish'][0]-x['birth'];site_at_germ=s['endpoint'][0];site_end=x['endpoint'][0]
 surv.append(dict(g1Id=i,seedId=x['parent'],parentF0=s['parent'],germinationTick=x['birth'],detachedTick=x['finish'][0],durationTicks=duration,
  seedGerminationEndpoint=s['endpoint'],actualG1DetachedEndpoint=x['endpoint'],endpointDifference=site_end-site_at_germ))
assert len(g)==24 and len(det)==21 and all(x['durationTicks']<=9600 for x in surv)
assert sum(x['durationTicks']<=136 for x in surv)==16 and sum(x['durationTicks']==8 for x in surv)==8
assert sum(x['endpointDifference']==0 for x in surv)==17 and sum(x['endpointDifference']==-1 for x in surv)==4
assert max(x['birth']for i,x,s in g)==175536 and max(x['finish'][0]for i,x,s in g)==175616
print(json.dumps(dict(scope='real actual meal context resource tradeoffs, prior true Wet and Grass native outcomes; no alternate meal or biological improvement inferred',
 actualMealEvents=dict(ev),actualPartialLeafOpportunityEvents=dict(cc),actual242AlternativeDeltaRows=[dict(deltaEnergyWaterMineral=list(k),count=v)for k,v in sorted(delta.items())],
 wetActualCalendarMiteBirthWindows=windows,wetD6to20ActualOverlap=overlap,
 grassActualG1EarlyDetach=dict(allTrueG1=len(g),allDetached=len(det),allWithinOneDay=True,within136ticks=16,exactly8ticks=8,actualSameEndpointSite=17,oneAboveEndpoint=4,
     latestGerminationTick=175536,latestActualFinishTick=175616,allDetachmentDetails=surv,
     interpretation='Endpoint position does not prove support material or actual parcel movement/hidden projection; require separate native event observations.')),indent=2))
