"""Re-run the original unit/identity checks on new geometry. Never pool unrelated layouts."""
from pathlib import Path
from collections import Counter
import os,json,hashlib,re,sys
case,pp,oo=sys.argv[1:];o=Path(oo);p=Path(pp);D=9600
cases=['grass-u-default','grass-u-holdout','lake-s-default','lake-s-holdout'];modes=['stock','diet']
def read(p):return json.loads(p.read_bytes())
def write(p,v):p.write_text(json.dumps(v,indent=2,sort_keys=True)+'\n')
def sha(p):return hashlib.sha256(p.read_bytes()).hexdigest()
def seal(d):
 for line in (d/'evidence.sha256').read_text().splitlines():
  h,n=line.split('  ./',1);assert (d/n).resolve().is_relative_to(d.resolve()) and sha(d/n)==h
if case=='summary':
 rows=[]
 for c in cases:
  z=p/('r262-'+c);seal(z);r=read(z/'result.json');assert r['source']==os.environ['GITHUB_SHA'] and r['case']==c;rows.append(r)
 assert len(set(r['terrain'] for r in rows))==4 and len(set(r['seed'] for r in rows))==4
 write(o/'summary.json',{'source':os.environ['GITHUB_SHA'],'cases':rows,'mapCount':4,'distinctTerrainShaCount':4,'targets':{m:[r['case'] for r in rows if r['arms'][m]['metric']['target']] for m in modes},'noProductionOrHardware':True});sys.exit()

assert case in cases;seal(p);hist=read(p/'result.json');old=read(p/'stock.json')
assert (p/'source').read_text().splitlines()[0]==hist['source']=='c3b520de05b51662b4a6b60e9843114d9cc4e216' and hist['case']==case
assert old['opening']==read(o/'opening.json') and old['opening']['geometryScreen']==read(o/'geometry-screen.json')
same=read(o/'stock.json');diagnostic=same.pop('r262');assert diagnostic['mode']=='stock' and same==old
f=Path('.prior239/experiments/grass-historical-packet-transfer-r239/compare.py').read_text()
exec('def audit(v,mode):'+f.split('def audit(v,mode):',1)[1].split('arms={',1)[0])
arms={}
for m in modes:
 v=read(o/(m+'.json'));assert v['normalAge'] and v['untreated'] and v['r239']['mode']=='base' and v['r244']['mode']=='two' and v['r251']['mode']==v['r252']['mode']=='two' and v['r256']['mode']=='normal' and v['r258']['mode']=='global'
 q=v['r262'];assert q['mode']==m;z=q['facts'];native=v['days'];ds=v['r244']['days']
 for name in ('r243',):
  assert not v[name]['paid'] and not v[name]['settled']
 assert not v['r256']['facts']['paid'] and not v['r258']['facts']['attempts']
 life={r[0]:r for r in q['mites']};assert len(life)==len(q['mites'])
 assert sum(r[2] for r in life.values())==native[-1]['arrivalsNotBirths'][5]
 assert sum(r[3] is not None for r in life.values())==native[-1]['miteBirths']
 assert all((r[2] and r[3] is None) or (not r[2] and r[3] in life and life[r[3]][1]<=r[1] and (life[r[3]][4] is None or r[1]<=life[r[3]][4][0])) for r in life.values())
 for d in native:
  t=d['tick'];assert sum(r[1]<=t and r[2] for r in life.values())==d['arrivalsNotBirths'][5]
  assert sum(r[1]<=t and r[3] is not None for r in life.values())==d['miteBirths']
  # An immediately following particle overwrite may carry the prior tick stamp. Bracket equal-tick deaths rather than pretending to know their intra-tick order.
  lower=sum(r[1]<=t and (r[4] is None or r[4][0]>t) for r in life.values());upper=sum(r[1]<=t and (r[4] is None or r[4][0]>=t) for r in life.values());assert lower<=d['mites']<=upper
  if d['day']==56:assert lower==d['mites']
 elig={(t,i,tuple(vv)) for t,i,vv in z['eligible']};assert len(elig)==len(z['eligible'])
 assert all(0<=a[0]<4 and 4<=sum(a)<=41 for _,_,a in elig)
 paid={row[3]:row for row in z['paid']};assert len(paid)==len(z['paid']) and (m=='diet' or not paid)
 actual={int(k):v for k,v in z['meals'].items()};assert set(paid)==set(actual)
 ids=set();first={};cost=[0,0,0];flows=Counter()
 for id,(t,i,j,k,food,a,b) in paid.items():
  assert (t,i,tuple(food)) in elig and id==k and i<=j<=i+1 and len(a)==len(b)==4
  assert a[0]==b[0] and a[0] in [11,22,23,27,28] and a[1]==b[1]+1 and a[2]==b[2]+1 and a[3]==b[3]+(12 if a[0] in [11,27,28] else 0)
  dr=life[id];assert dr[1]==t and dr[2] and dr[3] is None and (dr[4] is None or dr[4][0]>=t)
  assert all(t<=u<=(dr[4][0] if dr[4] else native[-1]['tick']) and f in [11,18,19,25,28] for u,f in actual[id])
  assert actual[id]==sorted(actual[id],key=lambda x:x[0]);ids.add(id);cost=[x+y-jj for x,y,jj in zip(cost,a[1:],b[1:])]
  for u,f in actual[id]:flows[f]+=1
  if actual[id]:first[id]=(actual[id][0][0]-t)/D
 assert cost[0]==cost[1]==len(paid)
 offspring=[r for r in life.values() if r[3] in ids]
 assert not ids.intersection(r[0] for r in offspring) and all(not r[2] for r in offspring)
 end=native[-1]['tick'];ages=[((life[id][4][0] if life[id][4] else end)-life[id][1])/D for id in ids]
 metric=audit(v,'base');G=v['realGerminatedDirectChildren'];assert len(ds)==57
 energy={};transactions={}
 for lo,hi in [(1,7),(8,14),(15,28),(29,42),(43,56),(15,56),(1,56)]:
  a,b=ds[lo-1],ds[hi];w=f'{lo}-{hi}';coarse=sum(b['calories'][:4])-sum(a['calories'][:4]);energy[w]=coarse
  transactions[w]={'coarseEnergy':coarse,'physicalTinyEaten':0,'leafMeals':b['meals'][0]-a['meals'][0],'actualMiteBirths':native[hi]['miteBirths']-native[lo-1]['miteBirths'],'miteArrivalsNotBirths':native[hi]['arrivalsNotBirths'][5]-native[lo-1]['arrivalsNotBirths'][5]}
 count={'additionalRouteProposals':len(elig),'eligibleGradual':sum(native[42]['tick']<t for t,i,p in elig),'newPaidArrivals':len(ids),'newArrivalPaidAfterDay42':sum(life[id][1]>native[42]['tick'] for id in ids),'paidCostWaterMineralEnergy':cost,'newArrivalsEverFed':len(first),'actuallyEatenKinds':dict(flows),'observedMiteDays':sum(ages),'newArrivalsSurvivedAtLeast7':sum(a>=7 for a in ages),'newArrivalsStillAliveAtEnd':sum(life[id][4] is None for id in ids),'actualDirectChildrenOfNewArrivals':len(offspring),'differentMigrantParents':len({r[3] for r in offspring})}
 arms[m]={'metric':metric,'inclusiveFood':energy,'realTransactions':transactions,'g1AliveEnd':sum(r[3] is None for r in G),'miteEnd':native[-1]['mites'],'arrivalSources':count}
 if m=='stock':
  for k in ['metric','inclusiveFood','realTransactions','g1AliveEnd','miteEnd']:assert hist['arms']['stock'][k]==arms[m][k]
meta=old['opening'];write(o/'result.json',{'source':os.environ['GITHUB_SHA'],'case':case,'terrain':meta['ShaCells'],'heat':meta['ShaHeat'],'evolution':meta['evolution'],'seed':meta['seed'],'arms':arms,'noProductionOrHardware':True})
