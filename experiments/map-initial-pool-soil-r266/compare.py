"""Exact raw official opening pairs; never recast previous failed admissions."""
from hashlib import sha256
from pathlib import Path
from collections import defaultdict
import json,os,re,sys
root,out=map(Path,sys.argv[1:])
cases=('300-h1','450-h1','300-n1','450-n1','300-p1','300-p2','450-p1','450-p2')
arms=('v1','bed','away')
def read(p):return json.loads(p.read_bytes())
def dg(b):return sha256(b).hexdigest()
def seal(d):
 m={}
 for l in (d/'evidence.sha256').read_text().splitlines():
  h,n=l.split('  ./',1);assert re.fullmatch('[0-9a-f]{64}',h) and '/' not in n and n not in m;assert dg((d/n).read_bytes())==h;m[n]=h
 assert set(m)=={x.name for x in d.iterdir() if x.is_file()}-{'evidence.sha256'}
 assert (d/'source').read_text().splitlines()[:2]==[os.environ['GITHUB_SHA'],'61683be02216b2d00d6deaad335c28002828450e']
def rows(txt,tag):return [l[len(tag)+1:] for l in txt.splitlines() if l.startswith(tag+' ')]
def loss(old,new,a,p):return old-new>=a and old>0 and (old-new)*100>old*p
def sumrange(z,lo,hi,func):return sum(func(v) for v in z[lo:hi+1])
def meals(z,lo,hi,cols):return sum(z[hi]['meals'][i]-z[lo]['meals'][i] for i in cols)
g=root/'r266-structure';seal(g)
struct=read(g/'structural.json');assert len(struct)==144 and len({(x['caseNumber'],x['arm'])for x in struct})==144
meta=read(g/'openings.json');assert len(meta)==24;op={(v['caseNumber'],v['arm']):v for v in meta}
assert set(op)=={(c,a)for c in cases for a in arms}
historical=read(Path(__file__).with_name('old-lock.json'));assert set(historical)==set(cases[:4])
results=[]
for c in cases:
 d=root/('r266-'+c);seal(d)
 z={};orig={}
 for a in arms:
  txt=(d/(a+'.log')).read_text()
  o,=map(json.loads,rows(txt,'WET_BANK_NATIVE_OPEN'));e,=map(json.loads,rows(txt,'WET_BANK_NATIVE_CLOSED'));f,=map(json.loads,rows(txt,'WET_BANK_NATIVE_FATES'))
  day=rows(txt,'WET_BANK_NATIVE_DAY');dd=list(map(json.loads,day));assert len(dd)==43 and [r['day']for r in dd]==list(range(43))
  assert o['caseNumber']==e['caseNumber']==c and o['arm']==e['arm']==a and o['meta']==op[c,a]
  b=o['nativeBudget'];m=o['meta'];assert b==[m['stock']['water'],m['stock']['mineral']]
  for i,v in enumerate(dd):
   assert v['caseNumber']==c and v['arm']==a and v['day']==i and v['time']==o['start']+9600*i and v['budget']==b and sum(v['waterPhases'])==b[0]
   assert v['day4CohortRootedEdible']<=v['day4CohortActuallyRooted']<=v['openingDay4CohortTotal']<=m['stock']['grass'] and v['trueGrassG2Age7']<=v['trueGrassG2RootedAge7'] and len(v['meals'])==6
   if i:assert all(y>=x for x,y in zip(dd[i-1]['meals'],v['meals']))
  assert (e['end'],dd[0]['physicalBasin'][0],dd[0]['physicalBasin'][3])==(o['start']+42*9600,m['stock']['liquid'],m['initialDepth'])
  assert len(f['openingPlants'])==dd[-1]['openingGrassGerminated'] and len({v['id']for v in f['openingPlants']})==len(f['openingPlants'])
  if c in historical and a=='v1':
   h=historical[c];assert all(m[k]==h[k]for k in ('cells','temperature','rngSeed','start')) and o['initialState']==h['initialState'] and [dg(l.encode())for l in day]==h['dayHashes']
  z[a]=dd;orig[a]=o
 b,w,k=(op[c,a]for a in arms)
 assert b['temperature']==w['temperature']==k['temperature'] and b['rngSeed']==w['rngSeed']==k['rngSeed']
 assert b['stock']['mineral']==w['stock']['mineral']==k['stock']['mineral'] and b['stock']['liquid']==w['stock']['liquid']==k['stock']['liquid']
 assert w['allocation']['addedW']==k['allocation']['addedW']==w['stock']['water']-b['stock']['water']==k['stock']['water']-b['stock']['water']
 assert w['lakeColumns']==k['lakeColumns']==b['lakeColumns'] and w['frozenBasin']==k['frozenBasin']==b['frozenBasin']
 if not b['stock']['liquid']:
  assert not w['allocation']['addedW'] and b['cells']==w['cells']==k['cells']
  for i in range(43):
   assert all({a:v for a,v in z[x][i].items()if a!='arm'}=={a:v for a,v in z['v1'][i].items()if a!='arm'}for x in ('bed','away'))
 safety=defaultdict(list)
 new=z['bed']
 for label in ('v1','away'):
  base=z[label]
  def guard(field,old,v,n,p):
   if loss(old,v,n,p):safety[label].append([field,old,v])
  for d0 in (12,21,28,35):
   for field in ('day4CohortActuallyRooted','day4CohortRootedEdible'):guard(field+str(d0),base[d0][field],new[d0][field],3,20)
  for field in ('trueGrassG2Age7','trueGrassG2RootedAge7'):guard(field,base[42][field],new[42][field],2,20)
  field='actualOpeningGrassDaughterSeeds';guard(field,base[35][field],new[35][field],6,20)
  for wk,a,end in [('w3',14,21),('w4',21,28),('w5',28,35)]:
   guard(wk+'-late-exposed-food',sumrange(base,a+1,end,lambda v:v['rootedFood'][1]),sumrange(new,a+1,end,lambda v:v['rootedFood'][1]),8,25)
   for field,cols,mi,pc in [('mite-meals',range(5),8,25),('mite-leaf-meals',[0,2],6,25),('fungus-meals',[4],3,33),('predator-meals',[5],3,33)]:guard(wk+'-'+field,meals(base,a,end,cols),meals(new,a,end,cols),mi,pc)
   for field,func,mi,pc in [('mite-days',lambda v:v['liveGuild'][3]>0,2,33),('natural-fungi',lambda v:v['liveIndependentNaturalFungi'],3,30),('predator-days',lambda v:v['liveGuild'][4]>0,2,33)]:guard(wk+'-'+field,sumrange(base,a+1,end,func),sumrange(new,a+1,end,func),mi,pc)
 pool0=b['stock']['liquid']
 water1={a:sumrange(z[a],1,14,lambda v:v['physicalBasin'][0])for a in arms};water2={a:sumrange(z[a],15,35,lambda v:v['physicalBasin'][0])for a in arms}
 lowearly=[d for d in range(1,15)if 10*new[d]['physicalBasin'][0]<pool0];lowlate=[d for d in (21,28,35)if 20*new[d]['physicalBasin'][0]<pool0]
 improve=pool0>0 and water1['bed']>max(water1['v1'],water1['away']) and 10*water1['bed']>=11*max(water1['v1'],water1['away']) and not( lowearly or lowlate)
 results.append({'case':c,'size':b['size'],'fresh':b['fresh'],'waterInitially':pool0,'trueAddedW':w['allocation']['addedW'],'waterDays1to14':water1,'waterDays15to35':water2,'lowEarly':lowearly,'lowLate':lowlate,'hydrologyPass':improve,'ecologyLosses':dict(safety),'arms':{a:{'literalWater':[[v['day'],*v['physicalBasin']]for v in z[a]],'day4F0Germs':z[a][4]['openingDay4CohortTotal'],'day12Root':z[a][12]['day4CohortActuallyRooted'],'day12Edible':z[a][12]['day4CohortRootedEdible'],'G1SeedBirths35':z[a][35]['actualOpeningGrassDaughterSeeds'],'G2Edible7':z[a][42]['trueGrassG2Age7'],'lateActualMiteMeals':meals(z[a],14,35,range(5))}for a in arms}})
fresh=[r for r in results if r['fresh']]
scope={str(n):len([r for r in fresh if r['size']==n and r['waterInitially']>0])>=2 and any(r['size']==n and r['hydrologyPass']for r in fresh)for n in (300,450)}
report={'source':os.environ['GITHUB_SHA'],'cases':results,'structural':48,'nativeArmCount':24,'allFourHistoricalControlsExact':True,'waterTargetBothSizes':scope,'completeNativeCandidateAdmission':all(scope.values()) and not any(r['ecologyLosses'] or r['lowEarly'] or r['lowLate'] for r in results if r['waterInitially']),'noProductionOrHardware':True}
(out/'summary.json').write_text(json.dumps(report,indent=2,sort_keys=True)+'\n')
print('complete raw native analysis; scope',scope,'optional candidate admission',report['completeNativeCandidateAdmission'])
