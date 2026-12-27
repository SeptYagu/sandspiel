#!/usr/bin/env python3
"""Actual standalone second reserve vs sealed actual root-only historical reference.
Exact prefix required; do not make a synthetic comparison or favorable outcome gate.
"""
from pathlib import Path
import json,sys,hashlib,statistics,collections
START=1199;END=404399;DEADLINE=331200
AGES=(8,136,1200,9600,28800,67200,134400,201600)
PHASES=((1,3),(4,5),(6,20),(21,29),(30,35),(36,42))
def rows(p):return [json.loads(l)for l in p.read_text().splitlines()]
def sha(p):return hashlib.sha256(p.read_bytes()).hexdigest()
def is_g1(r,i):
 x=r[i];return x['species']=='Plant' and x['parent']is not None and r[x['parent']]['species']=='Seed' and r[x['parent']]['parent']is not None and r[x['parent']]['parent']<100
def group(r,i):return 'F0'if i<100 else'G1'if is_g1(r,i)else'OtherPlant'
def fate(r):return r['finish'][1] if r['finish'] is not None else 'Alive'
def seed_age(rr,ages=AGES):
 out={}
 for age in ages:
  elig=[(i,x)for i,x in rr if x['birth']+age<=END];f=collections.Counter()
  for _,x in elig:
   if x['finish']is not None and x['finish'][0]<=x['birth']+age:f[x['finish'][1]]+=1
   else:f['UnresolvedAtAge']+=1
  assert sum(f.values())==len(elig)
  out[str(age)]=dict(eligible=len(elig),lateBirthRightCensored=len(rr)-len(elig),actualFatesByAge=dict(f),
     germinatedByAge=f['Germinated'],eatenByAge=f['Eaten'])
 return out
def plant_age(rr,ages=AGES):
 out={}
 for age in ages:
  elig=[(i,x)for i,x in rr if x['birth']+age<=END]
  kept=sum(x['finish']is None or x['finish'][0]>=x['birth']+age for _,x in elig)
  before=collections.Counter(x['finish'][1]for _,x in elig if x['finish']is not None and x['finish'][0]<x['birth']+age)
  assert kept+sum(before.values())==len(elig)
  out[str(age)]=dict(eligible=len(elig),lateBirthRightCensored=len(rr)-len(elig),observedAtLeastAge=kept,deathBeforeAge=dict(before))
 return out
def metric(x):
 p=x['physical'];l=x['lineage'];return dict(tick=p['tick'],trueF0Seeds=l['directF0SeedCountByNormalDeadline'],trueAllParentSeeds=l['allParentTrueSeedIds'],actualInitialMothersAlive=l['maternalLiveIndividualCount'],
  trueF0Germinated=sum(l['directF0SeedGerminatedByMother']),actualG1DirectRootSampled=len(l['rootedSampledG1Ids']),grass=p['stats'][11],visibleSeeds=p['stats'][19],mites=p['stats'][15],fungus=p['stats'][18],predators=p['stats'][24],wood=p['stats'][7],treeSeeds=p['stats'][27],treeRoots=p['stats'][28],treeStems=p['stats'][29],treeLeaves=p['stats'][30],liquidWater=p['stats'][3],soil=p['stats'][22],organic=p['stats'][23],water=p['water'],minerals=p['minerals'])
def summarize(dd,r,pays,second_enabled):
 assert len(dd)==40 and len(pays)==39
 assert dd[-1]['physical']['tick']==END and all(x['species']=='Plant'and x['birth']==START and x['parent']is None and not x['arrival'] and x['finish']is not None for x in r[:100])
 assert [x['finish']for x in r[:100]]==dd[-1]['lineage']['motherFinish']
 seeds=[(i,x)for i,x in enumerate(r)if x['species']=='Seed'and x['parent']is not None]
 f0=[(i,x)for i,x in seeds if x['parent']<100];G=[(i,x)for i,x in enumerate(r)if is_g1(r,i)]
 assert [(i,x['parent'],x['birth'],x['finish'])for i,x in f0]==[(x['seedId'],x['parentF0'],x['birthTick'],x['finish'])for x in dd[-1]['lineage']['directF0SeedIds']]
 assert len(seeds)==dd[-1]['lineage']['allParentTrueSeedIds'] and sum(x['birth']<=DEADLINE for i,x in f0)==dd[-1]['lineage']['directF0SeedCountByNormalDeadline']
 assert {x['parent']for i,x in G}=={i for i,x in f0 if fate(x)=='Germinated'}
 assert len(G)==sum(dd[-1]['lineage']['directF0SeedGerminatedByMother'])
 payrows=[];second=collections.defaultdict(list);regular=collections.Counter()
 for j,p in enumerate(pays):
  assert p['startTick']==dd[j]['physical']['tick']and p['endTick']==dd[j+1]['physical']['tick']and p['paid']==len(p['actualPayments'])
  for x in p['actualPayments']:
   assert p['startTick']<x['tick']<=p['endTick'] and x['rootMineralBefore'] in (0,1)and x['rootMineralAfter']==x['rootMineralBefore']+1
   assert x['donorMineralBefore']==x['donorMineralAfter']+1 and x['donorWater']>0 and x['rootWater']>0 and x['donorTemperature']>0
   q=r[x['owner']];assert q['species']=='Plant'and q['birth']<=x['tick']and (q['finish']is None or q['finish'][0]>=x['tick'])
   payrows.append(x)
   if x['rootMineralBefore']==1:second[x['owner']].append(x)
   else:regular[x['owner']]+=1
  if second_enabled:assert p['secondReservePaid']==sum(x['rootMineralBefore']==1 for x in p['actualPayments'])
 assert second_enabled or not second
 sowners=[]
 for i,v in sorted(second.items()):
  first=min(x['tick']for x in v);last=max(x['tick']for x in v);q=r[i]
  sowners.append(dict(owner=i,group=group(r,i),actualOwnerBirth=q['birth'],actualOwnerParent=q['parent'],actualOwnerFinish=q['finish'],
     actualPayments=v,firstPay=first,lastPay=last,actualOwnerSeedBirthsAfterFirst=[dict(id=j,birth=x['birth'],finish=x['finish'])for j,x in seeds if x['parent']==i and x['birth']>=first],
     actualOwnerObservationTicksAfterLast=(q['finish'][0] if q['finish']else END)-last))
 mites={i:x for i,x in enumerate(r)if x['species']=='Mite'}
 offspring=collections.Counter(x['parent']for x in mites.values()if x['parent']is not None)
 assert all(i in mites for i in offspring)
 phases=[]
 for a,b in PHASES:
  lo=START+(a-1)*9600;hi=START+b*9600
  f=[(i,x)for i,x in f0 if lo<x['birth']<=hi];g=[(i,x)for i,x in G if lo<x['birth']<=hi];s=[(i,x)for i,x in seeds if lo<x['birth']<=hi]
  ps=[x for x in payrows if lo<x['tick']<=hi]
  phases.append(dict(dayFirst=a,dayLast=b,loExclusive=lo,hiInclusive=hi,F0TrueSeeds=len(f),allParentTrueSeeds=len(s),trueF0G1Births=len(g),
     trueMiteBirths=sum(lo<x['birth']<=hi and x['parent']is not None for x in mites.values()),trueF0OrganicPays=sum(x['owner']<100 for x in ps),
     actualSecondPaysByGroup={g0:sum(x['rootMineralBefore']==1 and group(r,x['owner'])==g0 for x in ps)for g0 in ('F0','G1','OtherPlant')},
     actualF0SeedAgeCohorts=seed_age(f,(9600,28800,67200)),actualG1AgeCohorts=plant_age(g,(9600,28800,67200))))
 assert sum(p['F0TrueSeeds']for p in phases)==len(f0)and sum(p['allParentTrueSeeds']for p in phases)==len(seeds)and sum(p['trueF0G1Births']for p in phases)==len(G)and sum(p['trueMiteBirths']for p in phases)==sum(offspring.values())
 life=[(x['finish'][0]-START)/9600 for x in r[:100]]
 g1time=[((x['finish'][0]if x['finish'] else END)-x['birth'])/9600 for _,x in G]
 return dict(terminal=metric(dd[-1]),perMotherTrueSeeds=dd[-1]['lineage']['directF0SeedByMother'],F0MeanLife=statistics.mean(life),F0MedianLife=statistics.median(life),F0Deaths=dict(collections.Counter(fate(x)for x in r[:100])),
     trueF0SeedFates=dict(collections.Counter(fate(x)for _,x in f0)),trueF0SeedAgeCohorts=seed_age(f0),trueG1PlantFates=dict(collections.Counter(fate(x)for _,x in G)),
     trueG1Births=len(G),actualG1Live=sum(x['finish'] is None for _,x in G),G1ObservedTimeMean=statistics.mean(g1time)if g1time else None,
     G1DetachedWithin8=sum(x['finish']is not None and x['finish'][1]=='Detached'and x['finish'][0]-x['birth']<=8 for _,x in G),actualG1AgeCohorts=plant_age(G),
     actualUniqueG1DirectRootEverSampled=len(set().union(*(set(x['lineage']['rootedSampledG1Ids'])for x in dd))),trueMiteBirths=sum(offspring.values()),
     actualMiteFounders=sum(x['parent'] is None for x in mites.values()),actualNaturalMiteFounders=sum(x['parent']is None and x['arrival'] for x in mites.values()),
     actualMiteMaxDirectOffspring=max(offspring.values(),default=0),actualMiteParentsAtLeast10=sum(n>=10 for n in offspring.values()),
     actualNaturalMiteFounderAtLeast10=sum(x['parent']is None and x['arrival'] and offspring[i]>=10 for i,x in mites.items()),
     trueMiteFates=dict(collections.Counter(fate(x)for x in mites.values())),actualTotalPaid=len(payrows),actualOrdinaryN0Paid=sum(regular.values()),
     actualSecondPaid=sum(len(v)for v in second.values()),actualSecondPaidByGroup={g0:sum(len(v)for i,v in second.items()if group(r,i)==g0)for g0 in ('F0','G1','OtherPlant')},
     actualSecondPaidOwners=sowners,actualDailyPhaseCounts=phases)

def main():
 P=Path(sys.argv[1]);R=Path(sys.argv[2]);prefix=json.loads(Path(sys.argv[3]).read_text())
 assert prefix['actualRootD0D3AndPaidReceiptsExact']and prefix['actualRootPrefixPaidF0Minerals']>0 and prefix['oldRootD42NotRerun']
 a=rows(P/'actual-native-lineage.ndjson');b=rows(R/'native-reference.ndjson')
 new=[x for x in a if x['kind']in ('actual-native-D0','actual-native-day')];old=[x for x in b if x['kind']in ('actual-native-D0','actual-native-day')]
 fin=a[-1];prior=b[-1]
 assert fin['kind']=='actual-complete' and fin['arm']=='standalone-organic-mineral+second-reserve' and fin['oldRootD0Exact']and fin['currentRootPrefixD0D3AndPaidReceiptsExact'] and fin['observerOffOnD1Exact'] and not fin['noExpiry']
 assert prior['kind']=='actual-complete' and prior['arm']=='organic-mineral'and not prior['noExpiry']and len(old)==len(new)==40 and old[0]==new[0]
 d1=[x for x in a if x['kind']=='actual-native-D1-observer-off'];assert len(d1)==1 and d1[0]['physical']==new[1]['physical']
 for x,y in zip(old,new):
  v=x['physical'];w=y['physical'];assert v['tick']==w['tick'] and v['stats'][25:27]==w['stats'][25:27] and sum(v['water'])==sum(w['water']) and sum(v['minerals'])==sum(w['minerals'])
 oldr=json.loads((R/'terminal-trial.json').read_text())['records'];newr=json.loads((P/'actual-terminal-trial.json').read_text())['records'];oldp=rows(R/'prior-organic-payments.ndjson');newp=rows(P/'actual-organic-payment-days.ndjson')
 s=summarize(old,oldr,oldp,False);n=summarize(new,newr,newp,True)
 assert s['actualTotalPaid']==prior['actualPaidOrganicMinerals'] and n['actualTotalPaid']==fin['actualPaidOrganicMinerals'] and n['actualSecondPaid']==fin['actualSecondReservePays']
 d=dict(scope='actual new current-v331 standalone second reserve vs actual historical #116 root-only D42, qualified cross-source D0-D3 recheck with actual paid receipts; not new current root-only full D42, not new WASM or formal eligibility',
 actualRootPrefix=prefix,actualD0FullExact=True,actualSecondObserverD1Exact=True,actualEqualDailyMaterialTotals=40,oldNativeSHA256=sha(R/'native-reference.ndjson'),oldTrialSHA256=sha(R/'terminal-trial.json'),newNativeSHA256=sha(P/'actual-native-lineage.ndjson'),newTrialSHA256=sha(P/'actual-terminal-trial.json'),
 old=s,new=n,pairedF0SeedGain=sum(y>x for x,y in zip(s['perMotherTrueSeeds'],n['perMotherTrueSeeds'])),pairedF0SeedLoss=sum(y<x for x,y in zip(s['perMotherTrueSeeds'],n['perMotherTrueSeeds'])),
 pairedF0SeedUnchanged=sum(y==x for x,y in zip(s['perMotherTrueSeeds'],n['perMotherTrueSeeds'])),actualDaily=[dict(old=metric(x),new=metric(y),actualOldPaid=z['paid'],actualNewPaid=u['paid'],actualNewSecondPaid=u['secondReservePaid'])for x,y,z,u in zip(old[1:],new[1:],oldp,newp)])
 print(json.dumps(d,indent=2))
if __name__=='__main__':main()
