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
 return {'environment':a['environment'],'seed':a['seed'],'ordinary100F0':True,'actualDirect':a['direct'],'actualMeanLifetimeTicks':sum(x['end']-x['birth']for x in f)/100,'actualFoundersZeroDirect':sum(x['direct']==0 for x in f),'actualDeaths':dict(collections.Counter(str(x['death'])for x in f)),'actualEnteredWindows':len(r),'actualExitCounts':dict(ct),'actualMealResourceTypes':dict(meals),'overlappingActualMissingConditions':dict(missing),'trueTenX':a['direct']>=1000,'finalLedger':a['finalLedger']}
if sys.argv[1]=='summary':
 A,B=map(Path,sys.argv[2:]);rows=[]
 for env in ['grassland','wetland']:
  d=A/('r306b-founder-'+env);manifest={n:v for v,n in(l.split('  ./',1)for l in(d/'evidence.sha256').read_text().splitlines())}
  assert manifest=={p.relative_to(d).as_posix():hashlib.sha256(p.read_bytes()).hexdigest()for p in d.rglob('*')if p.is_file()and p.name!='evidence.sha256'}
  assert 'MITE_WINDOW_NEUTRAL' in(d/'neutral.log').read_text();r=one(d/'window.json');assert r==read(d/'summary.json');rows.append(r)
 (B/'summary.json').write_text(json.dumps({'currentDefaultActualF0Observed':rows,'noDeployment':True},indent=2,sort_keys=True)+'\n')
else:
 p=Path(sys.argv[1]);q=Path(sys.argv[2]);q.write_text(json.dumps(one(p),indent=2,sort_keys=True)+'\n')
