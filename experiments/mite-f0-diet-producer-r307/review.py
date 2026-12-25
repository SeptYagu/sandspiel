"""Actual F0 window diagnosis; no simulation, no assumed random result."""
from pathlib import Path
import json,hashlib,sys,collections
read=lambda p:json.loads(p.read_bytes())
def one(p):
 a=read(p);f=a['founders'];assert len(f)==100 and a['normalAge'];ids={x['id'] for x in f};assert len(ids)==100
 assert a['direct']==sum(x['direct']for x in f);assert all(x['birth']==a['openingTick'] and x['end']>=x['birth']for x in f)
 r=a['actualWindowRows'];seen=set();ct=collections.Counter();meals=collections.Counter();missing=collections.Counter();births=collections.Counter()
 for x in r:
  k=(x['parent'],x['tick']);assert x['parent']in ids and k not in seen;seen.add(k)
  assert x['tick']%1200==((x['birthStamp']-1)*37*8)%1200
  why=x['outcome'];assert why in ('normal-expiry','temperature','hazard','exhausted','winter-rest','evaded','meal-return','not-ready-or-not-scheduled','roll-declined','roll-passed-no-vacancy','actual-birth');ct[why]+=1
  if why=='meal-return':
   b=x['mealBefore'];d=x['mealAfter'];food=x['mealResource'];meals[str(food['species'])]+=1
   checks={'immature':not b['adultReady'],'thermal':not b['thermalReady'],'below-energy72':b['energy']<72,'no-water':b['water']==0,'no-mineral':b['mineral']==0,'no-supported-vacancy':b['supportedVacancies']==0}
   assert b['energy']<=79
   for n,v in checks.items():
    if v:missing['meal:'+n]+=1
   if not any(checks.values()):missing['meal:all-actual-funding-and-vacancy-before-meal']+=1
   # post-meal is merely observed reserve change; never claim a missed RNG win.
   if b['adultReady']and b['thermalReady']and d['energy']>=72 and d['water']>0 and d['mineral']>0:missing['meal:post-meal-resources-ready-vacancy-not-rechecked']+=1
  elif why in ('not-ready-or-not-scheduled','roll-declined','roll-passed-no-vacancy','actual-birth'):
   b=x['actualBroodState'];checks={'immature':not b['adultReady'],'thermal':not b['thermalReady'],'below-energy72':b['energy']<72,'no-water':b['water']==0,'no-mineral':b['mineral']==0}
   assert x['actualReady']==(not any(checks.values()))
   assert x['actualScheduled']==x['actualReady']
   for n,v in checks.items():
    if v:missing['brood:'+n]+=1
   if b['supportedVacancies']==0:missing['brood:no-supported-vacancy']+=1
   if why=='actual-birth':
    d=x['actualBirth'];p0=d['parentAfter'];ch=d['childAfter'];assert b['supportedVacancies']>0
    assert p0['energy']==b['energy']-36 and ch['energy']==35
    assert p0['mineral']==b['mineral']-1 and ch['mineral']==0
    assert ch['water']==int(b['water']>=2) and p0['water']+ch['water']==b['water'];births[x['parent']]+=1
   if why=='roll-passed-no-vacancy':assert b['supportedVacancies']==0
 assert ct['actual-birth']==a['direct'];assert all(births[x['id']]==x['direct']for x in f)
 base={'environment':a['environment'],'seed':a['seed'],'ordinary100F0':True,'actualDirect':a['direct'],'actualMeanLifetimeTicks':sum(x['end']-x['birth']for x in f)/100,'actualFoundersZeroDirect':sum(x['direct']==0 for x in f),'actualDeaths':dict(collections.Counter(str(x['death'])for x in f)),'actualEnteredWindows':len(r),'actualExitCounts':dict(ct),'actualMealResourceTypes':dict(meals),'overlappingActualMissingConditions':dict(missing),'trueTenX':a['direct']>=1000,'finalLedger':a['finalLedger']}

 arm=a['arm'];assert arm in ('control','crown','crown-wet')
 totals=[0]*3;initial=[0]*3;debit=[0]*3;endpoint=[0]*3;maintenance=drink=vent=0
 classes={}
 for x in f:
  q=x['actualLifeAccount'];a0=q['initial'];g=q['food_gain'];b=q['brood_debit'];v=x['actualEndpointReserves'];expected=[a0[0]+g[0]-q['maintenance']-b[0],a0[1]+g[1]+q['drinking']-q['vent']-b[1],a0[2]+g[2]-b[2]]
  assert expected==x['expectedFromRealTransactions']==v,(x['id'],expected,v)
  assert q['actual_births']==x['direct'] and b[0]==36*x['direct'] and b[2]==x['direct']
  assert [sum(z[k]for z in q['food_types'].values())for k in (2,3,4)]==g
  for k,z in q['food_types'].items():
   assert len(z)==7 and min(z)>=0 and z[0]>=z[1]
   classes[k]=[u+w for u,w in zip(classes.get(k,[0]*7),z)]
  for a1,b1 in ((totals,g),(initial,a0),(debit,b),(endpoint,v)):
   for i in range(3):a1[i]+=b1[i]
  maintenance+=q['maintenance'];drink+=q['drinking'];vent+=q['vent']
 assert [initial[0]+totals[0]-maintenance-debit[0],initial[1]+totals[1]+drink-vent-debit[1],initial[2]+totals[2]-debit[2]]==endpoint
 releases=a['actualCrownReleases'];assert len({x['actualNewSeed']for x in releases})==len(releases)
 for x in releases:assert x['old']!=x['actualNewSeed'] and x['actualNewSeed']!=x['parent'] and x['head']!=x['realOldSeedDestination']
 suppression=a['actualWetTargetsSuppressedNotMeals'];assert len(suppression)==2 and 0<=suppression[1]<=suppression[0]
 if arm=='control':assert not releases
 if arm!='crown-wet':assert suppression==[0,0]
 base.update({'arm':arm,'actualCrownReleases':len(releases),'actualWetTargetsSuppressedNotMeals':suppression,'actual100ClosedLifetimeReserveAccounts':True,'actualF0TotalInitialReserves':initial,'actualF0FoodGainEWN':totals,'actualF0BroodDebitsEWN':debit,'actualF0MaintenanceEnergy':maintenance,'actualF0Drinks':drink,'actualF0VaporWater':vent,'actualF0EndpointReserves':endpoint,'actualWholeLifeMealResourceTypes':classes,'actualFoundersNeverReceivedAnyFoodMineral':sum(x['actualLifeAccount']['food_gain'][2]==0 for x in f),'actualFoundersNeverActuallyAte':sum(not x['actualLifeAccount']['food_types'] for x in f),'actualFoodTypesLayout':['actualMealCount','actualPartialMealCount','actualEnergyGain','actualWaterGain','actualStoredMineralGain','actualPreyEnergyBefore','uncapturedPartialLeafEnergy']})
 return base
P=Path(__file__).resolve().parent;L=read(P/'prior-lock.json')
def digest(p):return hashlib.sha256(p.read_bytes()).hexdigest()
def seal(d):return {n.relative_to(d).as_posix():digest(n)for n in d.rglob('*')if n.is_file()}
def check_seal(d):
 m=seal(d);assert {n:v for n,v in m.items()if n!='evidence.sha256'}=={n:v for v,n in(l.split('  ./',1)for l in(d/'evidence.sha256').read_text().splitlines())};return m
def records(d,tag):return [l for l in(d/'native.log').read_text().splitlines()if l.startswith(tag+' ')]
def fields(l):return dict(x.split('=',1)for x in l.split()[1:])
def daytable(d):
 a=[fields(x)for x in records(d,'MITE_F0_DAY')];assert [int(x['d'])for x in a]==list(range(9));return a
def old_match(old,new,r):
 key=r['environment'];m=check_seal(old);assert m==L[key]['members']
 assert (old/'opening.json').read_bytes()==(new/'opening.json').read_bytes()
 assert records(old,'MITE_F0_START')==records(new,'MITE_F0_START') and records(old,'MITE_F0_PLACED')==records(new,'MITE_F0_PLACED')
 d0=daytable(old);d1=daytable(new);assert d0[0]==d1[0]
 a=read(old/'window.json');b=read(new/'window.json')
 if r['arm']=='control':
  assert a['actualWindowRows']==b['actualWindowRows']
  assert a['founders']==[{k:v for k,v in x.items()if k not in ('actualLifeAccount','actualEndpointReserves','expectedFromRealTransactions')}for x in b['founders']]
  assert d0==d1 and a['finalLedger']==b['finalLedger'];assert records(old,'MITE_F0_PARENT')==records(new,'MITE_F0_PARENT')
  r['actualPreviousOrdinaryControlExactlyMatched']=True
 r['actualOpeningStateAnd100InitialPlacementsMatchOriginal']=True
 r['actualDayTable']=d1
 r['actualLivingGrassStartEnd']=[int(d1[0]['grass']),int(d1[-1]['grass'])]
 r['actualDaySumEdibleGrass']=sum(int(x['edible'])for x in d1)
 r['actualDirectGrassSeedsAllParents']=int(d1[-1]['grass_seeds'])
 r['actualTrueGrassSeedGerminationAllParents']=int(d1[-1]['germinated'])
 return r
if sys.argv[1]=='summary':
 A,B=map(Path,sys.argv[2:]);rows=[]
 for env in ['grassland','wetland']:
  for arm in ['control','crown','crown-wet']:
   d=A/f'r307-f0-{env}-{arm}';check_seal(d);r=read(d/'summary.json');assert r['arm']==arm and r['environment']==env
   a=one(d/'window.json');assert all(r[k]==v for k,v in a.items())
   if arm=='control':assert 'MITE_WINDOW_NEUTRAL' in(d/'neutral.log').read_text()
   else:
    c=A/f'r307-f0-{env}-control';assert(d/'actual-neutral-reference.sha256').read_text().strip()==digest(c/'neutral.log');assert(d/'binary.sha256').read_bytes()==(c/'binary.sha256').read_bytes();assert(d/'source').read_bytes()==(c/'source').read_bytes()
   rows.append(r)
 for env in ['grassland','wetland']:
  vv=[r for r in rows if r['environment']==env];assert all(r['actualDayTable'][0]==vv[0]['actualDayTable'][0]for r in vv)
 (B/'summary.json').write_text(json.dumps({'actualMatchedNativeF0Fields':rows,'actualNoProduction':True,'actualSource':'5cb81060dec156b9c3192f00fdd579b1a1d6621c'},indent=2,sort_keys=True)+'\n')
else:
 old,new=map(Path,sys.argv[1:]);r=old_match(old,new,one(new/'window.json'));(new/'summary.json').write_text(json.dumps(r,indent=2,sort_keys=True)+'\n')
