"""Review true whole-seed pocket escapes, actual retained matter and paired ordinary worlds."""
from pathlib import Path
import hashlib,json,os,sys
read=lambda p:json.loads(p.read_bytes())
sha=lambda p:hashlib.sha256(p.read_bytes()).hexdigest()
def seal(d):
 m={}
 for row in (d/'evidence.sha256').read_text().splitlines():
  h,n=row.split('  ',1);n=n.removeprefix('./');assert not n.startswith('/') and '..' not in Path(n).parts
  assert n not in m and sha(d/n)==h;m[n]=h
 assert set(m)=={str(x.relative_to(d))for x in d.rglob('*')if x.is_file()and x.name!='evidence.sha256'}
 return m
def units(c):
 t=c['species'];a,b=c['ra'],c['rb']
 if t in ('Seed','Plant','Mite'):return (b&15,1+(b>>4))
 if t=='Soil':return b,a
 if t=='Organic':return a&15,a>>4
 if t=='Empty':return 0,0
 raise AssertionError(c)
def add(*vs):return tuple(map(sum,zip(*vs)))
def check_observer(v,packed):
 r=v['r316'];assert r['watch'] and r['packed']==packed
 ev=r['actualAdmissions'];fin=r['actualFinishes'];entered=[0]*4;counts={k:[0]*4 for k in ('Germinated','Eaten','Detached','OtherDeath')}
 n=v['opening']['n'];assert n==450
 for a in ev:
  lane=a['actualLane'];k=a['actualHost'];entered[lane]+=1;assert 0<=lane<4
  assert a['actualStoredCell']['species']=='Seed' and a['actualBirth']<=a['tick'] and a['actualBirthStamp']>0
  assert a['actualQuarter']==[2*(k//n)+(lane%2),2*(k%n)+int(lane<2)]
  assert 1<=a['actualPocketCount']<= (4 if packed else 1)
 ids=set();entries={a['actualSeed']for a in ev}
 for row in fin:
  seed=row['actualSeed'];kind=row['kind'];lane=row['actualLane'];counts[kind][lane]+=1
  assert seed not in ids and seed in entries;ids.add(seed)
  c=row['actualSeedCell'];assert c['species']=='Seed'
  if kind=='Germinated':
   assert row['actualChild']!=seed and row['actualChildCell']['species']=='Plant' and row['actualHostCell']['species']=='Plant'
   assert add(units(c),units(row['actualBedBefore']))==add(units(row['actualChildCell']),units(row['actualBedAfter']))
  elif kind=='Eaten':
   assert row['actualMiteBefore']['species']==row['actualMiteAfter']['species']=='Mite' and row['actualHostCell']['species']=='Plant'
   assert add(units(c),units(row['actualMiteBefore']))==add(units(row['actualRemainingMatter']),units(row['actualMiteAfter']))
  else:
   assert row['actualRemainingMatter']['species']=='Organic' and units(c)==units(row['actualRemainingMatter'])
   if kind=='OtherDeath':assert row['actualOutcome']in ('Expired','Hazard','Temperature')
 assert entered==r['actualAdmissionsByPhysicalPocket']
 for k,t in [('Germinated','actualPaidGerminationsByPhysicalPocket'),('Eaten','actualMealByPhysicalPocket'),
             ('Detached','actualDetachmentDeathsByPhysicalPocket'),('OtherDeath','actualHazardOrExpiryByPhysicalPocket')]:assert counts[k]==r[t]
 if not packed:assert not any(entered[1:]) and not any(sum(c[1:]) for c in counts.values())
 assert r['actualPreviouslyFullHostAttempts']<=r['actualQualifiedLowBedAttempts']
 assert sum(entered)+r['actualFullRejections']+r['actualExistingGlobalCapRejections']==r['actualQualifiedLowBedAttempts']
 assert r['distinctActualSeedCollisionIds']<=r['actualStockSeedOnSeedParticleTicks']
 assert r['actualSeedCollisionWithOpenCoarseSide']<=r['actualStockSeedOnSeedParticleTicks']
 return r
def metric(v):
 assert v['normalAge'] and len(v['initialSeeds'])==100 and len(v['days'])==57
 t=v['days'][-1]['tick'];day=v['days'][1]['tick']-v['days'][0]['tick']
 parents=v['originalParents'];pids={x[0] for x in parents};assert len(pids)==len(parents)
 seeds=v['newRealDirectSeeds'];sids={x[0] for x in seeds};assert len(sids)==len(seeds) and all(x[1]in pids for x in seeds)
 children=v['realGerminatedDirectChildren'];assert len({x[0] for x in children})==len(children) and all(x[1]in sids for x in children)
 life=[((p[3][0]if p[3]else t)-p[2])/day for p in parents]
 days=v['days'];assert all(d['budget']==v['budget'] for d in days)
 return {'actualInitialPaintedSeedFounders':len(v['initialSeeds']),'actualGerminatedOriginalGrassParents':len(parents),
  'actualDirectSeedBirths':len(seeds),'actualDirectSeedBirthsPerActualGrassParent':len(seeds)/max(1,len(parents)),
  'actualDirectGerminatedChildren':len(children),'actualDirectRootedAtOwnAge7':sum(bool(x[4] and x[4][0])for x in children),
  'actualDirectEdibleAtOwnAge7':sum(bool(x[4] and x[4][1])for x in children),
  'meanObservedOriginalGrassLifeDays':sum(life)/max(1,len(life)),'actualOriginalParentsStillAliveAtEnd':sum(p[3]is None for p in parents),
  'actualAllLeafMeals':days[-1]['typedMeals'][0],'actualAllSeedMeals':days[-1]['typedMeals'][1],
  'actualLateLeafMeals':days[-1]['typedMeals'][0]-days[42]['typedMeals'][0],
  'actualLateSeedMeals':days[-1]['typedMeals'][1]-days[42]['typedMeals'][1],
  'actualFoliageEnd':days[-1]['foliage'],'actualLateFoliageCellDays':sum(d['foliage']for d in days[43:]),
  'actualMiteBirths':days[-1]['miteBirths'],'actualMitesEnd':days[-1]['mites']}
def pair(A,B):
 a=read(A/'native.json');b=read(B/'native.json');oa=check_observer(a,False);ob=check_observer(b,True)
 for tag in ('opening','budget','identicalBrushPlacementSHA'):assert a[tag]==b[tag]
 assert a['days'][0]==b['days'][0]and [x[:2]for x in a['initialSeeds']]==[x[:2]for x in b['initialSeeds']]
 first=next((r for r in ob['actualAdmissions'] if r['actualLane']!=0),None)
 t=first['tick']if first else b['days'][-1]['tick']+1
 before=sum(d['tick']<t for d in a['days']);assert a['days'][:before]==b['days'][:before]
 if not first:
  def physical(v):return {k:x for k,x in v.items()if k not in ('r316','untreated')}
  assert physical(a)==physical(b)
 return {'case':a['case'],'replicate':a['arm'],'exactEqualPhysicalDayPrefix':before,'firstActualExtraPocket':first,
    'control':metric(a),'candidate':metric(b),'controlPhysical':oa,'candidatePhysical':ob,
    'ordinaryMaterialAndLineageAudited':True}
if __name__=='__main__':
 raw,out=map(Path,sys.argv[1:]);rows=[];binary=None;sources=None
 for label in ('lake-s','grass-u'):
  for arm in ('replicate-a','replicate-b'):
   ds=[raw/('r316-field-'+label+'-'+arm+'-'+mode)for mode in ('one','four')]
   for d in ds:
    seal(d); sig=(d/'binary.sha256').read_bytes();binary=sig if binary is None else binary;assert binary==sig
    ss=(d/'source').read_text().splitlines();sources=ss if sources is None else sources;assert ss==sources and ss[0]==os.environ['GITHUB_SHA']
   assert (ds[0]/'opening.json').read_bytes()==(ds[1]/'opening.json').read_bytes()
   rows.append(pair(*ds))
 out.mkdir(parents=True,exist_ok=True)
 (out/'summary.json').write_text(json.dumps({'source':sources,'actualNativeBinarySHA':binary.decode().strip(),
  'actualIndependentNewOrdinaryWorlds':8,'actualPairedOrdinaryTerrainAndEvolutionCases':4,
  'defaultBehaviorNotPublished':True,'normalAgeAndActualCompleteMaterial':True,'results':rows},indent=2,sort_keys=True)+'\n')
