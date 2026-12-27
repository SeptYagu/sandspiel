#!/usr/bin/env python3
"""Independent real terminal/native daily identity and physical comparison.
Only reads actual archived GitHub native evidence and previous actual WASM.
No reconstruction of missing births, no mutation/CI/deployment.
"""
import json,hashlib,pathlib,collections,statistics,re
D=pathlib.Path('sand-shared-bed-native-lineage-run-52114088007')
sha=lambda b:hashlib.sha256(b).hexdigest()
start=1199;deadline=331200;end=404399;DAY=9600
full=['tick','cellsSha','birthSha','temperatureSha','windSha','burnSha','rng','weather','stats','water','minerals','seed','germ','birth','death','arrivals','shared']
reference_fields=[('tick','tick'),('cellsSha','cellsSha'),('birthSha','birthSha'),('water','water'),('minerals','minerals'),('seed','seedBirthObserver'),('germ','germinationObserver'),('birth','animalBirthObserver'),('death','animalDeathObserver'),('arrivals','naturalArrivals')]
def assert_equal(a,b,keys):
 for x,y in keys:assert a[x]==b[y],(x,y)
def counters(vals):return dict(sorted(collections.Counter(vals).items()))
def finish_at(r,t):return r['finish'] if r['finish'] is not None and r['finish'][0]<=t else None
def rows(p):return [json.loads(l)for l in p.read_text().splitlines()]
def overall(arm,m):
 p=D/f'native-real-100-mother-{arm}-{m}';fielddir=p/'actual-field'
 x=rows(fielddir/'actual-native-lineage.ndjson');term=json.loads((fielddir/'actual-terminal-trial.json').read_bytes())
 rr=term['records'];pos=term['positions']
 assert term['no_expiry']==False and not term['moving'] and len(pos)==90000
 assert x[-1]=={'arm':arm,'deadline':deadline,'individualF0':100,'kind':'actual-complete','lastTick':end,'noExpiry':False,'physicalParityAllActualDailyRows':True}
 daily=[a for a in x if a['kind'] in ['actual-native-D0','actual-native-day']]
 assert len(daily)==40 and daily[0]['physical']['tick']==start and daily[-1]['physical']['tick']==end
 assert len(x)==42
 w=pathlib.Path('sand-mite-100mother-continuous-stock-'+m+'-actual-20261227.ndjson') if arm=='stock' else pathlib.Path('sand-shared-bed-priority-normal-cycle-52111215189')/(m+'-actual.ndjson')
 wr=rows(w);wr=[r for r in wr if r.get('kind')=='actual-day'];assert len(wr)==40
 d1=json.loads(pathlib.Path(f'sand-shared-bed-priority-native-d1-20261227/{arm}-{m}-state.json').read_bytes())
 observeroff=[a['physical'] for a in x if a['kind']=='actual-native-D1-observer-off'];assert len(observeroff)==1
 assert_equal(observeroff[0],d1,[(k,k)for k in full])
 assert_equal(daily[1]['physical'],d1,[(k,k)for k in full])
 physical_count=0
 for a,b in zip(daily,wr):
  ph=a['physical'];assert_equal(ph,b,reference_fields)
  for i,k in [(11,'grass'),(15,'mites'),(18,'fungus'),(24,'predators')]:assert ph['stats'][i]==b[k]
  physical_count+=1
 m0=rr[:100]
 assert len(m0)==100 and all(r['species']=='Plant' and r['parent'] is None and not r['arrival'] and r['birth']==start and r['finish'] is not None for r in m0)
 assert all(r['finish'][0]<=deadline for r in m0)
 # Independently check terminal identity and source-parent timeline. Test
 # runtime audited every actual slot and recorded root samples separately.
 for i,r in enumerate(rr):
  assert (r['finish'] is None)==(r['endpoint'] is None)
  if r['finish'] is not None:assert r['birth']<=r['finish'][0]<=end
  assert r['birth']<=end
  if r['parent'] is not None:
   par=r['parent'];assert 0<=par<i
   assert rr[par]['birth']<=r['birth']
   assert rr[par]['finish'] is None or rr[par]['finish'][0]>=r['birth']
 seen=collections.Counter(i for i in pos if i is not None)
 hidden_seed_ids=[]
 for i,r in enumerate(rr):
  visible=seen[i]
  if r['parts'][0]!=visible:
   assert r['species']=='Seed' and r['finish'] is None and visible==0 and r['parts'][0]==1,(i,r,visible)
   hidden_seed_ids.append(i)
  if r['species'] in ['Seed','TreeSeed','Mite','Predator']:assert r['parts'][0]<=1
  if r['finish'] is not None:assert r['parts'][0]==0
 last= daily[-1]['physical']['shared'];assert len(last)%3==0
 assert sum((last[i+1]&255)==19 for i in range(0,len(last),3))==len(hidden_seed_ids)
 direct=[i for i,r in enumerate(rr) if r['species']=='Seed' and r['parent'] is not None and r['parent']<100]
 all_parent=[i for i,r in enumerate(rr) if r['species']=='Seed' and r['parent'] is not None]
 assert all(rr[rr[i]['parent']]['species']=='Plant' and not rr[i]['arrival'] for i in all_parent)
 rooted_ever=set();first_rooted={}
 true_daily=[]
 for a in daily:
  t=a['physical']['tick'];k=a['lineage']
  F=[0]*100;A=[0]*100;G=[0]*100
  ids=[]
  for i in direct:
   r=rr[i];p0=r['parent']
   if r['birth']>t:continue
   A[p0]+=1
   if r['birth']<=deadline:F[p0]+=1
   fin=finish_at(r,t)
   if fin and fin[1]=='Germinated':G[p0]+=1
   ids.append(dict(seedId=i,parentF0=p0,birthTick=r['birth'],finish=fin))
  assert k['directF0SeedIds']==ids
  assert k['directF0SeedByMother']==F and k['allDirectF0SeedByMother']==A and k['directF0SeedGerminatedByMother']==G
  assert k['directF0SeedCountByNormalDeadline']==sum(F)
  mother_finish=[finish_at(r,t) for r in m0]
  assert k['motherFinish']==mother_finish and k['maternalLiveIndividualCount']==sum(v is None for v in mother_finish)
  assert k['allParentTrueSeedIds']==sum(rr[i]['birth']<=t for i in all_parent)
  for mId,dead in enumerate(mother_finish):
   if dead is not None:assert k['motherTissue'][mId]==0 and k['motherDirectRootContactCells'][mId]==0
  for i in k['rootedSampledG1Ids']:
   record=rr[i];assert record['species']=='Plant' and record['parent'] in direct and record['birth']<=t and finish_at(record,t) is None
   rooted_ever.add(i);first_rooted.setdefault(i,t)
  true_daily.append(dict(tick=t,day=(t-start)/DAY,directSeeds=sum(F),directGerminated=sum(G),allParentSeeds=k['allParentTrueSeedIds'],
    liveMothers=k['maternalLiveIndividualCount'],motherRootContactCells=sum(k['motherDirectRootContactCells']),
    motherTissue=sum(k['motherTissue']),directG1RootedIndividuals=len(k['rootedSampledG1Ids'])))
 f0_mother_counts=collections.Counter(rr[i]['parent'] for i in direct if rr[i]['birth']<=deadline)
 lf=[(r['finish'][0]-start)/DAY for r in m0]
 df=counters(r['finish'][1] for r in m0)
 death_by_seed=counters(rr[i]['finish'][1] if rr[i]['finish'] else 'Living' for i in direct)
 direct_before_deadline=[i for i in direct if rr[i]['birth']<=deadline]
 germ_ids=[i for i in direct if rr[i]['finish'] and rr[i]['finish'][1]=='Germinated']
 g1=[i for i,r in enumerate(rr) if r['species']=='Plant' and r['parent'] in direct]
 assert set(rooted_ever).issubset(g1)
 # Each actual Seed germination has a real separately tracked Plant child.
 assert len(g1)==len(germ_ids)
 assert {rr[i]['parent'] for i in g1}==set(germ_ids)
 per_mother=[]
 for i,r in enumerate(m0):
  ids=[j for j in direct_before_deadline if rr[j]['parent']==i]
  per_mother.append(dict(id=i,birth=r['birth'],finish=r['finish'],actualLifetimeDays=lf[i],trueDirectSeeds=len(ids),seedIds=ids,
                         actualDirectSeedsGerminated=sum(j in germ_ids for j in ids)))
 resource=(p/'native-field.time').read_text()
 rx=lambda q:re.search(q,resource).group(1)
 resources={'commandUserSeconds':float(rx(r'User time \(seconds\): (\d+.\d+)')),'commandSystemSeconds':float(rx(r'System time \(seconds\): (\d+.\d+)')),
            'commandMaxRssKB':int(rx(r'Maximum resident set size \(kbytes\): (\d+)')),'commandCpuPercent':int(rx(r'Percent of CPU this job got: (\d+)%')),
            'commandWall':rx(r'Elapsed \(wall clock\).*: ([0-9:.]+)\n')}
 normal=next(q for q in true_daily if q['tick']==deadline)
 return dict(arm=arm,map=m,actualRows=physical_count,fullD1NativeObserverOnOffMatchesWasm=True,rawNativeLineageSHA256=sha((fielddir/'actual-native-lineage.ndjson').read_bytes()),
   rawNativeTerminalSHA256=sha((fielddir/'actual-terminal-trial.json').read_bytes()),actualWasmReferenceSHA256=sha(w.read_bytes()),
   terminalRecordCount=len(rr),allActualTrueSeedIds=len(all_parent),hiddenLiveSeedIdentityCount=len(hidden_seed_ids),
   actualDirectF0SeedsByDeadline=len(direct_before_deadline),normalDay=normal,day42=true_daily[-1],actualMotherLifetimeMeanDays=statistics.mean(lf),
   actualMotherLifetimeMedianDays=statistics.median(lf),actualMotherDeathCause=df,actualMothersWithZeroDirectSeeds=100-len(f0_mother_counts),
   actualMothersAtLeastTenDirectSeeds=sum(v>=10 for v in f0_mother_counts.values()),actualLargestMotherDirectSeedCount=max(f0_mother_counts.values()),
   actualDirectSeedTerminalFates=death_by_seed,actualDirectSeedGermIds=germ_ids,actualG1FirstSampledRoot=[dict(id=i,tick=t)for i,t in sorted(first_rooted.items())],
   actualDistinctG1EverSampledRooted=len(rooted_ever),actualG1PlantIdentities=len(g1),actualF0FoundersByMother=per_mother,
   actualDaily=true_daily,resource=resources)
a=[overall(arm,m) for m in ['grass-300','wet-300'] for arm in ['stock','priority']]
print(json.dumps(dict(scope='independent real native identity, 100 normal-life F0 mothers per exact field, all 160 daily physical rows and four complete D1 observer-off/on controls checked; no release',runs=a),indent=2))
