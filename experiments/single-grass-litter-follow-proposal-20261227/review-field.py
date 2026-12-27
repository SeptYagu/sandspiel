#!/usr/bin/env python3
"""Compare the exact previously archived actual native OFF field to the actual new ON field."""
from pathlib import Path
import sys,json,hashlib,collections,statistics
from review_controls import verify_receipt
p=Path(sys.argv[1]);ref=Path(sys.argv[2])
rows=lambda q:[json.loads(l)for l in q.read_text().splitlines()]
all_new=rows(p/'actual-native-lineage.ndjson');all_old=rows(ref/'native-reference.ndjson')
new=[r for r in all_new if r['kind']in('actual-native-D0','actual-native-day')]
old=[r for r in all_old if r['kind']in('actual-native-D0','actual-native-day')]
assert len(new)==len(old)==40 and new[0]==old[0]
final=all_new[-1];assert final['kind']=='actual-complete' and final['arm']=='organic-mineral+single-grass-follow' and final['oldOrganicNativeD0Exact'] and final['observerOffOnD1Exact'] and not final['noExpiry'] and final['lastTick']==404399
d1=[r for r in all_new if r['kind']=='actual-native-D1-observer-off'];assert len(d1)==1 and d1[0]['physical']==new[1]['physical']
for a,b in zip(new,old):
 x=a['physical'];y=b['physical'];assert x['tick']==y['tick'] and x['stats'][25:27]==y['stats'][25:27] and sum(x['water'])==sum(y['water']) and sum(x['minerals'])==sum(y['minerals'])
term=json.loads((p/'actual-terminal-trial.json').read_text());oterm=json.loads((ref/'terminal-trial.json').read_text())
records=term['records'];orecords=oterm['records']
assert all(r['species']=='Plant' and r['parent'] is None and not r['arrival'] and r['birth']==1199 for r in records[:100])
assert [r['finish']for r in records[:100]]==new[-1]['lineage']['motherFinish']
move_days=rows(p/'actual-litter-follow-days.ndjson');mineral_days=rows(p/'actual-organic-payment-days.ndjson')
assert len(move_days)==len(mineral_days)==39
owners=collections.Counter();paid=collections.Counter()
daily=[]
def metric(a):
 x=a['physical'];l=a['lineage'];return dict(tick=x['tick'],F0Seeds=l['directF0SeedCountByNormalDeadline'],actualSeedsAllParents=l['allParentTrueSeedIds'],actualF0Alive=l['maternalLiveIndividualCount'],F0Germinated=sum(l['directF0SeedGerminatedByMother']),
  rootedG1=len(l['rootedSampledG1Ids']),grass=x['stats'][11],mites=x['stats'][15],fungus=x['stats'][18],predator=x['stats'][24],animalBirth=x['birth'])
for a,b,c,d in zip(new[1:],old[1:],move_days,mineral_days):
 assert c['endTick']==d['endTick']==a['physical']['tick'] and c['startTick']==d['startTick'] and c['moves']==len(c['actualMoves']) and d['paid']==len(d['actualPayments'])
 for r in c['actualMoves']:
  owner=verify_receipt(r);record=records[owner];assert c['startTick']<=r['tick']<=c['endTick']
  rr=r['individualBefore']
  for k in ('species','birth','parent','arrival'):assert rr[k]==record[k]
  assert record['species']=='Plant' and record['birth']<=r['tick'] and (record['finish'] is None or record['finish'][0]>=r['tick'])
  owners[owner]+=1
 for r in d['actualPayments']:
  assert d['startTick']<r['tick']<=d['endTick'] and r['rootMineralBefore']==0 and r['rootMineralAfter']==1
  assert r['donorMineralBefore']==r['donorMineralAfter']+1 and r['donorWater']>0 and r['rootWater']>0 and r['donorTemperature']>0
  paid[r['owner']]+=1
 daily.append(dict(actualOld=metric(b),actualNew=metric(a),actualFollow=c['moves'],actualOrganicPaid=d['paid']))
assert sum(owners.values())==final['actualOrganicFollowingMoves'] and sum(paid.values())==final['actualPaidOrganicMinerals']
def g1(r,id):
 x=r[id];return x['species']=='Plant' and x['parent'] is not None and r[x['parent']]['species']=='Seed' and r[x['parent']]['parent'] is not None and r[x['parent']]['parent']<100
def summarize(a,r):
 l=a[-1]['lineage'];actual_ids=[(i,x['parent'],x['birth'],x['finish'])for i,x in enumerate(r)if x['species']=='Seed' and x['parent'] is not None and x['parent']<100]
 assert actual_ids==[(x['seedId'],x['parentF0'],x['birthTick'],x['finish'])for x in l['directF0SeedIds']]
 assert all(x['finish']is not None for x in r[:100])
 lifespan=[(x['finish'][0]-1199)/9600 for x in r[:100]]
 descendants=[x for i,x in enumerate(r)if g1(r,i)]
 terminal=a[-1]['physical']['tick']
 life_g1=[((x['finish'][0]if x['finish'] else terminal)-x['birth'])/9600 for x in descendants]
 return dict(terminal=metric(a[-1]),perMotherSeed=l['directF0SeedByMother'],F0LifeMean=statistics.mean(lifespan),F0LifeMedian=statistics.median(lifespan),
  F0Causes=dict(collections.Counter(x['finish'][1]for x in r[:100])),G1UniqueActual=len(descendants),
  G1AllCause=dict(collections.Counter(x['finish'][1]if x['finish']else'Alive' for x in descendants)),
  G1TimeObservedMean=statistics.mean(life_g1)if life_g1 else None,G1TerminalWithin8Detached=sum(x['finish']is not None and x['finish'][1]=='Detached' and x['finish'][0]-x['birth']<=8 for x in descendants),
  G1RootedUniqueSampled=len(set().union(*(set(x['lineage']['rootedSampledG1Ids'])for x in a))),
  finalWater=a[-1]['physical']['water'],finalMinerals=a[-1]['physical']['minerals'])
s=summarize(old,orecords);n=summarize(new,records)
classification=lambda i:'F0'if i<100 else('G1'if g1(records,i)else'OtherPlant')
print(json.dumps(dict(scope='actual candidate native only, exact prior #116 actual OFF reference; no new WASM/release/hardware qualification',
 oldNativeSHA256=hashlib.sha256((ref/'native-reference.ndjson').read_bytes()).hexdigest(),
 actualFullD0=True,actualTrackedUntrackedD1=True,actualEqualDailyMaterialTotals=40,actualDailyComparisons=40,actualFollowMoves=sum(owners.values()),
 actualFollowMovesByDescendantGroup=dict(collections.Counter({name:sum(v for k,v in owners.items()if classification(k)==name)for name in('F0','G1','OtherPlant')})),
 actualDistinctOwnersByGroup={name:sum(classification(k)==name for k in owners)for name in('F0','G1','OtherPlant')},
 actualOwnerMoves={k:dict(moves=v,group=classification(k),birth=records[k]['birth'],parent=records[k]['parent'],finish=records[k]['finish'])for k,v in sorted(owners.items())},
 actualOrganicMineralPays=sum(paid.values()),old=s,new=n,daily=daily,
 pairedF0SeedGain=sum(y>x for x,y in zip(s['perMotherSeed'],n['perMotherSeed'])),pairedF0SeedLoss=sum(y<x for x,y in zip(s['perMotherSeed'],n['perMotherSeed'])),
 pairedF0SeedUnchanged=sum(x==y for x,y in zip(s['perMotherSeed'],n['perMotherSeed']))),indent=2))
