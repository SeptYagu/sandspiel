"""Read actual native receipts. Scientific negatives are results, not workflow failures."""
import json,sys,os
from hashlib import sha256
from pathlib import Path
site,indir,outdir=sys.argv[1:];p=Path(indir);out=Path(outdir);D=9600
def load(p):return json.loads(p.read_bytes())
def save(p,x):p.write_text(json.dumps(x,ensure_ascii=False,sort_keys=True,indent=2)+'\n')
def digest(p):return sha256(p.read_bytes()).hexdigest()
def manifest(p):
 table={}
 for line in (p/'evidence.sha256').read_text().splitlines():
  h,name=line.split('  ./',1); path=p/name
  assert name not in table and path.resolve().is_relative_to(p.resolve()) and path.is_file()
  assert h==digest(path); table[name]=h
 return table
if site=='summary':
 rows=[]
 for name in ['spring-a','spring-b','spring-c']:
  root=p/('r218b-'+name);table=manifest(root);assert 'result.json' in table and 'base.json' in table and 'paid.json' in table
  r=load(root/'result.json');assert r['case']==name and r['source']==os.environ['GITHUB_SHA']
  rows.append(r)
 active=sum(bool(r['ext']) for r in rows);charged=sum(bool(r['laterBoth']) for r in rows)
 qualified=sum(r['eligible'] for r in rows)
 status='NO_NATURAL_TRIGGER' if not active else ('NO_FOLLOWING_BIDIRECTIONAL_RESOURCE_PAYMENT' if not charged else ('ADVANCE_TO_100_NORMAL_FOUNDERS_AND_INDEPENDENT_300_HOLDOUT_ONLY' if qualified>=2 and not any(r['regressions'] for r in rows) else 'PAID_ROOT_NOT_ADMITTED'))
 save(out/'summary.json',dict(source=os.environ['GITHUB_SHA'],status=status,positiveArms=qualified,physicalTriggerArms=active,laterWaterAndMineralArms=charged,rows=rows,notREPRO10=True,notLIFE120=True,noDeployment=True))
 print(status);sys.exit(0)
assert site in ('spring-a','spring-b','spring-c')
oldtable=manifest(p)
oldfile=f'worlds/{site}/litter/native.json';assert oldfile in oldtable and 'source' in oldtable
assert (p/'source').read_text().splitlines()[0]=='9f52f40f22ddd4de4f810f03835d624a745bdc7d'
ref=load(p/oldfile);base=load(out/'base.json');candidate=load(out/'paid.json')
assert base.pop('paidRootTickets')==[] and base.pop('paidRootLedger')==[] and base==ref, 'actual 43 stock snapshots AND all independent R219 fields must be identical'
assert ref['nativeStock'] and not candidate['nativeStock']
assert candidate['case']==ref['case']==site and ref['arm']==candidate['arm']=='litter'
assert candidate['opening']==ref['opening'] and candidate['budget']==ref['budget']
assert candidate['normalAge'] and candidate['days'][0]==ref['days'][0]
def assess(x):
 budget=x['budget'];assert len(x['days'])==43
 for i,v in enumerate(x['days']):
  assert v['tick']==i*D and v['day']==i and v['budget']==budget and [sum(v['water']),sum(v['minerals'])]==budget
 amb=set(x['rawAmbientSeedIds']);f=x['actualOriginalPioneerPlants'];z=x['actualDirectParentedSeeds'];c=x['trueDirectGerminatedChildren']
 fm={r[0]:r for r in f};se={r[0]:r for r in z};ch={r[0]:r for r in c}
 assert len(fm)==len(f) and len(se)==len(z) and len(ch)==len(c)
 assert not (fm.keys()&se.keys() or fm.keys()&ch.keys() or se.keys()&ch.keys() or amb&se.keys())
 assert all(r[1] in amb for r in f)
 assert all(r[1] in fm and fm[r[1]][2]<=r[2]<=35*D and (fm[r[1]][3] is None or fm[r[1]][3][0]>=r[2]) for r in z)
 assert all(r[1] in se and se[r[1]][3]==[r[2],'Germinated'] for r in c)
 for r in f+c:
  if r[4] is not None:
   root,ed,t=r[4];assert (not ed or root) and 7*D<=t-r[2]<8*D
 def win(cut,days,lo,hi):
  grain={r[0] for r in z if r[2]<=cut*D}
  a,b=x['days'][lo-1],x['days'][hi];v=x['days'][lo:hi+1]
  ready=lambda r:r[4] is not None and r[4][1] and r[4][2]<=days*D
  return dict(direct=len(grain),firstEdible=sum(ready(r) for r in f),childEdible=sum(ready(r) and r[1] in grain for r in c),grassMeals=sum(b['realMeals'][:2])-sum(a['realMeals'][:2]),miteBorn=b['trueMiteBirths']-a['trueMiteBirths'],coexistDays=sum(d['foliage']>0 and d['mites']>0 for d in v))
 return dict(original=win(21,28,15,28),extended=win(35,42,29,42))
old,new=assess(ref),assess(candidate)
tickets=candidate['paidRootTickets'];assert all(len(t)==5 and 0<t[0]<=42*D and 0<=t[1]<450*450 and t[2]>=0 and all(w==0 or t[0]<w<=42*D for w in t[3:]) for t in tickets)
assert len({tuple(t[:3]) for t in tickets})==len(tickets)
actual=candidate['paidRootLedger'];assert len(actual)==len(tickets)
for t,e in zip(tickets,actual):
 assert t[:3]==[e['clock'],e['root'],e['owner']] and e['deeper']==e['root']+1 and e['shoot']==e['root']-1
 assert e['energy'][0]-e['energy'][1]==18 and e['reserve'][0]-e['reserve'][1]==1
 assert e['oldSoil']['ra']==0 and e['rootWater']==e['oldSoil']['rb'] and 1<=e['rootWater']<=5
 assert e['oldDeep']['ra']>=2 and e['oldDeep']['rb']>0 and all(s==0 or s==t[0]+8 for s in t[3:])
if not tickets:
 assert candidate['days']==ref['days'] and old==new,'a non-trigger must have identical physical, RNG, lineage and observed state'
 assert all(candidate[k]==v for k,v in ref.items() if k!='nativeStock')
warn=[]
for met,lo,hi in [('literalWater',1,7),('literalWater',15,28),('literalWater',29,42),('warmFertileSurface',15,28),('warmFertileSurface',29,42)]:
 a=sum(t[met] for t in ref['days'][lo:hi+1]);b=sum(t[met] for t in candidate['days'][lo:hi+1])
 if 5*b<4*a and a-b>32:warn.append([met,lo,hi,a,b])
for k in old:
 for field in old[k]:
  if new[k][field]<old[k][field]:warn.append([k,field,old[k][field],new[k][field]])
paid=sum(t[3]>0 and t[4]>0 for t in tickets)
gains=all(new[w]['direct']>old[w]['direct'] and new[w]['childEdible']>old[w]['childEdible'] for w in old) and new['extended']['grassMeals']>=2 and new['extended']['coexistDays']>=4 and new['extended']['miteBorn']>=1
r=dict(case=site,source=os.environ['GITHUB_SHA'],r219BaselineNativeSha=oldtable[oldfile],base=old,paid=new,ext=len(tickets),laterW=sum(t[3]>0 for t in tickets),laterN=sum(t[4]>0 for t in tickets),laterBoth=paid,regressions=warn,eligible=bool(paid and gains and not warn))
save(out/'result.json',r);print(r)
