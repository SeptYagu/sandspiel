"""Recompute the actual field comparison from preserved candidate and original raw observations."""
import json,pathlib,hashlib,collections
base=pathlib.Path.cwd()
def read(p):return [json.loads(x) for x in p.read_text().splitlines()]
def digest(p):return hashlib.sha256(p.read_bytes()).hexdigest()
def dayledger(x):
    for name,k in [('birth',2),('death',10),('germination',2),('seed',2)]:
        v=x['fullActualDailyLedgers'][name];c=v['complete'];assert c and all(len(a)==k+1 for a in c)
        assert [a[0] for a in c]==list(range(c[0][0],c[-1][0]+1))
        assert [sum(a[i] for a in c) for i in range(1,k+1)]==v['totals']
    assert x['trueAnimalBirths']==x['fullActualDailyLedgers']['birth']['totals']
    assert x['deathByCause']==x['fullActualDailyLedgers']['death']['totals']
    assert x['germination']==sum(x['fullActualDailyLedgers']['germination']['totals'])
    assert x['totalTrueGrassSeedsAllParents']==sum(x['fullActualDailyLedgers']['seed']['totals'])
    assert x['popResidual']==[0,0]
    cb=x['trueAnimalBirths'];d=x['deathByCause'];a=x['naturalArrivals']
    assert x['mites']==a[5]+cb[0]-sum(d[:5]);assert x['predators']==a[6]+cb[1]-sum(d[5:])
report={'scope':'actual isolated 100-founder normal window and D42 only; true seed all-parent upper bound, not F0 individual proof; no formal release','conditionOrder':['Ready','NoBed','Dry','NoMinerals','Temperature','Cover','Hazard','Expired','ParkedSeparate'],'source':'b72407973f07b6cbf9f27c7c98d2657ae0729b01','nativeRepairRun':52100970064,'worlds':[],'pairedCheckpoints':0}
arms={}
for arm,oldarm in [('canopy','stock'),('both','mite')]:
 for scene in ['grass-300','wet-300']:
  p=base/f'sand-canopy-factor-normal-{arm}-{scene}-attempt2-20261227-actual.ndjson';q=base/f'sand-mite-100mother-continuous-{oldarm}-{scene}-actual-20261227.ndjson'
  rows=read(p);old=read(q)
  assert rows[0]['kind']==old[0]['kind']=='plan' and rows[-1]['kind']==old[-1]['kind']=='real-compute'
  for k in ['name','n','environment','seed','simulationSeed','start','normalExpiry','founderStamp','assignedNormalPhaseCount','normalLifeRemainingTicks','founders','initialAnimals','initialSeeds','originTerrainSHA','opening','birthOpening','retiredInitialNaturalSeeds','receipts','stock','candidateGroundColumns','stops']:
   assert rows[0][k]==old[0][k], k
  assert rows[0]['founders']==100 and rows[0]['initialSeeds']==rows[0]['initialAnimals']==0
  a=[x for x in rows if x['kind']=='actual-day'];b=[x for x in old if x['kind']=='actual-day'];assert len(a)==len(b)==40
  assert [x['tick'] for x in a]==[x['tick'] for x in b]==rows[0]['stops']
  info={'arm':arm,'comparator':oldarm,'scene':scene,'actualPath':p.name,'actualSHA256':digest(p),'priorActualPath':q.name,'priorActualSHA256':digest(q),'actualWasmSHA256':rows[0]['wasmSha256'],'matchedOpening':rows[0]['opening'],'exactFounderExpiryTick':rows[0]['normalExpiry'],'actualNormalLifeTicks':rows[0]['normalLifeRemainingTicks'],'resource':json.loads((base/f'sand-canopy-factor-normal-{arm}-{scene}-attempt2-20261227-resource.json').read_text()),'paired':[]}
  for x,y in zip(a,b):
   dayledger(x);dayledger(y)
   oldmatch={'factor':oldarm,'cellsSha':y['cellsSha'],'birthSha':y['birthSha'],'germination':y['germination'],'trueGrassSeedsAllParents':y['totalTrueGrassSeedsAllParents'],'trueAnimalBirths':y['trueAnimalBirths'],'naturalArrivals':y['naturalArrivals'],'grass':y['grass'],'mites':y['mites'],'F0CohortTissue':y['F0CohortTissue']}
   assert x['previousActualComparator']==oldmatch
   assert sum(x['water'])==sum(y['water'])==rows[0]['stock'][0]
   assert sum(x['minerals'])==sum(y['minerals'])==rows[0]['stock'][1]
   d=x['seedDiagnostic'];visible=d['visibleRows'];hidden=d['hiddenRows'];assert sum(d['nativeConditions'][:8])==len(visible)==x['visibleSeed'];assert d['nativeConditions'][8]==len(hidden)==x['parkedSeed']
   hist=collections.Counter(s['nativeCode'] for s in visible);assert [hist[i] for i in range(1,9)]==d['nativeConditions'][:8]
   blockers=collections.Counter(s['below'][0] if s['below'] else 'edge' for s in visible if s['nativeCode']==2)
   assert sum(blockers.values())==d['nativeConditions'][1] and blockers[11]==d['physical']['noBedOnPlant']
   assert d['readOnlyRngUnchanged']
   def m(z):return {k:z[k] for k in ['totalTrueGrassSeedsAllParents','germination','grass','visibleSeed','parkedSeed','mites','predators','fungus','trueAnimalBirths','naturalArrivals','F0CohortTissue','cellsSha','birthSha','water','minerals']}
   info['paired'].append({'tick':x['tick'],'elapsedDays':x['elapsedDays'],'old':m(y),'new':m(x),'seedCondition':d['nativeConditions'],'noBedBelow':dict(blockers),'physical':d['physical']})
  report['pairedCheckpoints']+=len(a)
  assert rows[-1]['previousActualComparatorCheckpoints']==len(a)
  assert info['resource']['status']==0 and info['resource']['wasmSha256']==rows[0]['wasmSha256']
  info['normalExpiry']=next(x for x in info['paired'] if x['tick']==rows[0]['normalExpiry'])
  info['day42']=info['paired'][-1];assert info['day42']['elapsedDays']==42
  report['worlds'].append(info);arms[arm,scene]=a
for scene in ('grass-300','wet-300'):
 a=arms['canopy',scene];b=arms['both',scene];same=[x['tick'] for x,y in zip(a,b) if x['cellsSha']==y['cellsSha'] and x['birthSha']==y['birthSha']]
 report.setdefault('factorOverlap',{})[scene]={'equalActualCheckpoints':len(same),'firstDifferentTick':next((x['tick'] for x,y in zip(a,b) if x['cellsSha']!=y['cellsSha'] or x['birthSha']!=y['birthSha']),None)}
assert report['pairedCheckpoints']==160
report['cpuResourceTotal']={k:sum(w['resource'][k] for w in report['worlds']) for k in ['wallSec','userSec','sysSec']}
report['concurrentMaxWallSec']=max(w['resource']['wallSec'] for w in report['worlds'])
print(json.dumps(report,ensure_ascii=False,indent=2))
