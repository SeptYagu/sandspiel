#!/usr/bin/env python3
"""Compare the exact previously archived actual #122 native OFF field to the actual new ON field."""
from pathlib import Path
import sys,json,hashlib,collections,statistics
from review_controls import verify_receipt as verify_soil
def verify_organic(r):
 i,j,k=(r[t]for t in ["bodyFrom","bedFrom","bedTo"]);assert j==i+1 and k==j+1 and r["bodyTo"]==j
 assert r["bodyBefore"]["cell"][0]==11 and r["bedBefore"]["cell"][0]==23 and r["destinationBefore"]["cell"][0]==0
 assert r["bodyAfter"]["cell"][:3]==r["bodyBefore"]["cell"][:3] and r["bedAfter"]["cell"][:3]==r["bedBefore"]["cell"][:3]
 for a,b in [("bodyAfter","bodyBefore"),("bedAfter","bedBefore")]:
  for key in ["temperature","birthStamp","owner"]:assert r[a][key]==r[b][key]
 assert r["vacatedBodyAfter"]["temperature"]==r["destinationBefore"]["temperature"] and r["vacatedBodyAfter"]["cell"][0]==0 and r["vacatedBodyAfter"]["birthStamp"]==0
 assert r["individualBefore"]==r["individualAfter"] and r["individualBefore"]["finish"] is None and r["rngBefore"]==r["rngAfter"] and r["sharedBefore"]==r["sharedAfter"]
 return r["owner"]
p=Path(sys.argv[1]);ref=Path(sys.argv[2])
rows=lambda q:[json.loads(l)for l in q.read_text().splitlines()]
all_new=rows(p/'actual-native-lineage.ndjson');all_old=rows(ref/'native-reference.ndjson')
new=[r for r in all_new if r['kind']in('actual-native-D0','actual-native-day')]
old=[r for r in all_old if r['kind']in('actual-native-D0','actual-native-day')]
assert len(new)==len(old)==40 and new[0]==old[0]
final=all_new[-1];assert final['kind']=='actual-complete' and final['arm']=='organic-mineral+single-grass-follow+soil-follow+second-reserve' and final['oldOrganicFollowNativeD0Exact'] and final['oldSoilFollowNativeD0Exact'] and final['observerOffOnD1Exact'] and not final['noExpiry'] and final['lastTick']==404399
d1=[r for r in all_new if r['kind']=='actual-native-D1-observer-off'];assert len(d1)==1 and d1[0]['physical']==new[1]['physical']
for a,b in zip(new,old):
 x=a['physical'];y=b['physical'];assert x['tick']==y['tick'] and x['stats'][25:27]==y['stats'][25:27] and sum(x['water'])==sum(y['water']) and sum(x['minerals'])==sum(y['minerals'])
term=json.loads((p/'actual-terminal-trial.json').read_text());oterm=json.loads((ref/'terminal-trial.json').read_text())
records=term['records'];orecords=oterm['records']
assert all(r['species']=='Plant' and r['parent'] is None and not r['arrival'] and r['birth']==1199 for r in records[:100])
assert [r['finish']for r in records[:100]]==new[-1]['lineage']['motherFinish']
move_days=rows(p/'actual-litter-follow-days.ndjson');soil_days=rows(p/'actual-soil-follow-days.ndjson');mineral_days=rows(p/'actual-organic-payment-days.ndjson')
assert len(move_days)==len(soil_days)==len(mineral_days)==39
owners=collections.Counter();soil_owners=collections.Counter();soil_directions=collections.Counter();paid=collections.Counter();second=collections.Counter();second_receipts=[]
daily=[]
def metric(a):
 x=a['physical'];l=a['lineage'];return dict(tick=x['tick'],F0Seeds=l['directF0SeedCountByNormalDeadline'],actualSeedsAllParents=l['allParentTrueSeedIds'],actualF0Alive=l['maternalLiveIndividualCount'],F0Germinated=sum(l['directF0SeedGerminatedByMother']),
  rootedG1=len(l['rootedSampledG1Ids']),grass=x['stats'][11],mites=x['stats'][15],fungus=x['stats'][18],predator=x['stats'][24],wood=x['stats'][7],treeSeeds=x['stats'][27],treeRoots=x['stats'][28],treeStems=x['stats'][29],treeLeaves=x['stats'][30],liquidWater=x['stats'][3],actualSoil=x['stats'][22],actualOrganic=x['stats'][23],animalBirth=x['birth'])
for a,b,c,f,d in zip(new[1:],old[1:],move_days,soil_days,mineral_days):
 assert c['endTick']==f['endTick']==d['endTick']==a['physical']['tick'] and c['startTick']==f['startTick']==d['startTick'] and c['moves']==len(c['actualMoves']) and f['moves']==len(f['actualMoves']) and d['paid']==len(d['actualPayments'])
 for r in c['actualMoves']:
  owner=verify_organic(r);record=records[owner];assert c['startTick']<=r['tick']<=c['endTick']
  rr=r['individualBefore']
  for k in ('species','birth','parent','arrival'):assert rr[k]==record[k]
  assert record['species']=='Plant' and record['birth']<=r['tick'] and (record['finish'] is None or record['finish'][0]>=r['tick'])
  owners[owner]+=1
 for r in f['actualMoves']:
  owner=verify_soil(r,300);record=records[owner];assert f['startTick']<=r['tick']<=f['endTick']
  rr=r['individualBefore']
  for k in ('species','birth','parent','arrival'):assert rr[k]==record[k]
  assert record['species']=='Plant' and record['birth']<=r['tick'] and (record['finish'] is None or record['finish'][0]>=r['tick'])
  soil_owners[owner]+=1;soil_directions[r['dx']]+=1
 for r in d['actualPayments']:
  assert d['startTick']<r['tick']<=d['endTick'] and r['rootMineralBefore'] in (0,1) and r['rootMineralAfter']==r['rootMineralBefore']+1
  assert r['donorMineralBefore']==r['donorMineralAfter']+1 and r['donorWater']>0 and r['rootWater']>0 and r['donorTemperature']>0
  owner=r['owner'];record=records[owner];assert record['species']=='Plant' and record['birth']<=r['tick'] and (record['finish'] is None or record['finish'][0]>=r['tick'])
  paid[owner]+=1
  if r['rootMineralBefore']==1:second[owner]+=1;second_receipts.append(r)
 assert d['secondReservePaid']==sum(r['rootMineralBefore']==1 for r in d['actualPayments'])
 daily.append(dict(actualOld=metric(b),actualNew=metric(a),actualOrganicFollow=c['moves'],actualSoilFollow=f['moves'],actualOrganicPaid=d['paid'],actualSecondReservePaid=d['secondReservePaid']))
assert sum(owners.values())==final['actualOrganicFollowingMoves'] and sum(soil_owners.values())==final['actualSoilFollowingMoves'] and sum(paid.values())==final['actualPaidOrganicMinerals'] and sum(second.values())==final['actualSecondReservePays']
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
 fixed={}
 for age in(8,136,1200,9600,28800,67200,134400):
  eligible=[x for x in descendants if x["birth"]+age<=terminal]
  fixed[str(age)]={"eligible":len(eligible),"observedAtLeast":sum(x["finish"]is None or x["finish"][0]>=x["birth"]+age for x in eligible)}
 mite={i:x for i,x in enumerate(r)if x["species"]=="Mite"}
 offspring=collections.Counter(x["parent"]for x in mite.values()if x["parent"]is not None)
 assert all(i in mite for i in offspring)
 return dict(terminal=metric(a[-1]),perMotherSeed=l['directF0SeedByMother'],F0LifeMean=statistics.mean(lifespan),F0LifeMedian=statistics.median(lifespan),
  F0Causes=dict(collections.Counter(x['finish'][1]for x in r[:100])),G1UniqueActual=len(descendants),
  G1AllCause=dict(collections.Counter(x['finish'][1]if x['finish']else'Alive' for x in descendants)),
  G1TimeObservedMean=statistics.mean(life_g1)if life_g1 else None,G1TerminalWithin8Detached=sum(x['finish']is not None and x['finish'][1]=='Detached' and x['finish'][0]-x['birth']<=8 for x in descendants),
  G1RootedUniqueSampled=len(set().union(*(set(x['lineage']['rootedSampledG1Ids'])for x in a))),
  G1FixedAge=fixed,trueMiteBirths=sum(offspring.values()),miteParentsAtLeast10=sum(v>=10 for v in offspring.values()),
  miteNaturalFounderAtLeast10=sum(x["parent"]is None and offspring[i]>=10 for i,x in mite.items()),
  finalWater=a[-1]['physical']['water'],finalMinerals=a[-1]['physical']['minerals'])
s=summarize(old,orecords);n=summarize(new,records)
first_second={}
for r in second_receipts:first_second.setdefault(r['owner'],r['tick'])
classification=lambda i:'F0'if i<100 else('G1'if g1(records,i)else'OtherPlant')
print(json.dumps(dict(scope='actual candidate native only, exact prior #122 actual OFF reference; no new WASM/release/hardware qualification',
 oldNativeSHA256=hashlib.sha256((ref/'native-reference.ndjson').read_bytes()).hexdigest(),
 actualFullD0=True,actualTrackedUntrackedD1=True,actualEqualDailyMaterialTotals=40,actualDailyComparisons=40,actualOriginalOrganicFollowMoves=all_old[-1]['actualOrganicFollowingMoves'],actualOrganicFollowMoves=sum(owners.values()),actualOriginalSoilFollowMoves=all_old[-1]['actualSoilFollowingMoves'],actualSoilFollowMoves=sum(soil_owners.values()),actualSoilDirections=dict(soil_directions),
 actualFollowMovesByDescendantGroup=dict(collections.Counter({name:sum(v for k,v in owners.items()if classification(k)==name)for name in('F0','G1','OtherPlant')})),
 actualDistinctOwnersByGroup={name:sum(classification(k)==name for k in owners)for name in('F0','G1','OtherPlant')},
 actualOwnerMoves={k:dict(moves=v,group=classification(k),birth=records[k]['birth'],parent=records[k]['parent'],finish=records[k]['finish'])for k,v in sorted(owners.items())},
 actualSoilFollowMovesByGroup={name:sum(v for k,v in soil_owners.items()if classification(k)==name)for name in('F0','G1','OtherPlant')},
 actualSoilFollowDistinctOwnersByGroup={name:sum(classification(k)==name for k in soil_owners)for name in('F0','G1','OtherPlant')},
 actualSoilOwnerMoves={k:dict(moves=v,group=classification(k),birth=records[k]['birth'],parent=records[k]['parent'],finish=records[k]['finish'])for k,v in sorted(soil_owners.items())},
 actualOriginalOrganicMineralPays=all_old[-1]['actualPaidOrganicMinerals'],actualOrganicMineralPays=sum(paid.values()),
 actualSecondReservePays=sum(second.values()),actualSecondReservePaysByGroup={name:sum(v for k,v in second.items()if classification(k)==name)for name in('F0','G1','OtherPlant')},
 actualSecondReserveOwners={k:dict(pays=v,group=classification(k),birth=records[k]['birth'],parent=records[k]['parent'],finish=records[k]['finish']) for k,v in sorted(second.items())},
 actualSecondReserveF0FollowupSeedCorrelation=[dict(owner=k,firstPay=first_second[k],actualParentDirectSeedsAfterFirstPay=sum(r['species']=='Seed' and r['parent']==k and r['birth']>=first_second[k] for r in records))for k in sorted(second)if k<100],
 old=s,new=n,daily=daily,
 pairedF0SeedGain=sum(y>x for x,y in zip(s['perMotherSeed'],n['perMotherSeed'])),pairedF0SeedLoss=sum(y<x for x,y in zip(s['perMotherSeed'],n['perMotherSeed'])),
 pairedF0SeedUnchanged=sum(x==y for x,y in zip(s['perMotherSeed'],n['perMotherSeed']))),indent=2))
