"""Exact raw official opening pairs; never recast previous failed admissions."""
from hashlib import sha256
from pathlib import Path
from collections import defaultdict
import json,os,re,sys
root,out,oldroot=map(Path,sys.argv[1:])
cases=('300-q1','300-q2','450-q1','450-q2','300-r1','300-r2','450-r1','450-r2')
arms=('v1','bed','near','remote')
def read(p):return json.loads(p.read_bytes())
def dg(b):return sha256(b).hexdigest()
def seal(d,head=None,parent='6629b867044450bc7630dbc12277e7fe2697aec1'):
 m={}
 for l in (d/'evidence.sha256').read_text().splitlines():
  h,n=l.split('  ./',1);assert re.fullmatch('[0-9a-f]{64}',h) and '/' not in n and n not in m;assert dg((d/n).read_bytes())==h;m[n]=h
 assert set(m)=={x.name for x in d.iterdir() if x.is_file()}-{'evidence.sha256'}
 assert (d/'source').read_text().splitlines()[:2]==[head or os.environ['GITHUB_SHA'],parent]
def rows(txt,tag):return [l[len(tag)+1:] for l in txt.splitlines() if l.startswith(tag+' ')]
def loss(old,new,a,p):return old-new>=a and old>0 and (old-new)*100>old*p
def sumrange(z,lo,hi,func):return sum(func(v) for v in z[lo:hi+1])
def meals(z,lo,hi,cols):return sum(z[hi]['meals'][i]-z[lo]['meals'][i] for i in cols)
g=root/'r270-structure';seal(g)
struct=read(g/'structural.json');assert len(struct)==144 and len({(x['caseNumber'],x['arm'])for x in struct})==144
meta=read(g/'openings.json');assert len(meta)==28;op={(v['caseNumber'],v['arm']):v for v in meta}
expected={(c,a)for c in cases for a in arms if a!='v1' or c in cases[4:]}
assert set(op)==expected
historical=read(Path(__file__).with_name('old-lock.json'));assert set(historical)==set(cases[:4])
results=[]
for c in cases:
 d=root/('r270-'+c);seal(d)
 z={};orig={}
 for a in arms:
  old=c in historical
  if old and a=='v1':
   src=oldroot/('r267-'+c);seal(src,'2f1995e3af2b5ab3e3a39c236c00fae240f7c655','61683be02216b2d00d6deaad335c28002828450e')
   raw=(src/'v1.log').read_bytes();assert dg(raw)==historical[c]['v1']['fileSha']
  else:raw=(d/(a+'.log')).read_bytes()
  txt=raw.decode()
  o,=map(json.loads,rows(txt,'WET_BANK_NATIVE_OPEN'));e,=map(json.loads,rows(txt,'WET_BANK_NATIVE_CLOSED'));f,=map(json.loads,rows(txt,'WET_BANK_NATIVE_FATES'))
  day=rows(txt,'WET_BANK_NATIVE_DAY');dd=list(map(json.loads,day));assert len(dd)==43 and [r['day']for r in dd]==list(range(43))
  assert o['caseNumber']==e['caseNumber']==c and o['arm']==e['arm']==a
  if not(old and a=='v1'):assert o['meta']==op[c,a]
  b=o['nativeBudget'];m=o['meta'];assert b==[m['stock']['water'],m['stock']['mineral']]
  for i,v in enumerate(dd):
   assert v['caseNumber']==c and v['arm']==a and v['day']==i and v['time']==o['start']+9600*i and v['budget']==b and sum(v['waterPhases'])==b[0]
   assert v['day4CohortRootedEdible']<=v['day4CohortActuallyRooted']<=v['openingDay4CohortTotal']<=m['stock']['grass'] and v['trueGrassG2Age7']<=v['trueGrassG2RootedAge7'] and len(v['meals'])==6
   if i:assert all(y>=x for x,y in zip(dd[i-1]['meals'],v['meals']))
  assert (e['end'],dd[0]['physicalBasin'][0],dd[0]['physicalBasin'][3])==(o['start']+42*9600,m['stock']['liquid'],m['initialDepth'])
  assert len(f['openingPlants'])==dd[-1]['openingGrassGerminated'] and len({v['id']for v in f['openingPlants']})==len(f['openingPlants'])
  if old and a in ('v1','bed'):
   h=historical[c][a];assert all(m[k]==h[k]for k in ('cells','temperature','rngSeed','start')) and o['initialState']==h['initial'] and dg(''.join(dg(l.encode())for l in day).encode())==h['dayHashesDigest']
  z[a]=dd;orig[a]=o
 b,w,k,v0=(orig[a]['meta']for a in ('bed','near','remote','v1'))
 for v in (w,k,v0):
  assert v['temperature']==b['temperature'] and v['rngSeed']==b['rngSeed'] and v['stock']['liquid']==b['stock']['liquid'] and v['lakeColumns']==b['lakeColumns'] and v['frozenBasin']==b['frozenBasin']
 assert w['stock']['water']==k['stock']['water']==b['stock']['water']
 assert v0['stock']['mineral']==b['stock']['mineral'] and w['allocation']['addedN']==k['allocation']['addedN']==w['stock']['mineral']-b['stock']['mineral']==k['stock']['mineral']-b['stock']['mineral']
 assert w['allocation']['seedPocketColumns']==k['allocation']['seedPocketColumns']==b['allocation']['seedPocketColumns']
 assert all([{p:q for p,q in x.items()if p!='mineral'}for x in a['list']]==[{p:q for p,q in x.items()if p!='mineral'}for x in b['list']]for a in (w,k))
 coords=[r['x'] for r in b['list'] if r['kind']=='grass'];cols=set(b['allocation']['seedPocketColumns']);size=b['size'];paidsets=[]
 for a,m in [('near',w),('remote',k)]:
  P=m['allocation']['paidCells'];assert len({p[0]for p in P})==len(P);assert sum(p[2]-p[1]for p in P)==m['allocation']['addedN']==m['allocation']['requiredN']
  for i,old,new in P:assert 0<=i<size*size and 0<=old<new<=9 and ((i//size in cols)==(a=='near')) and ((min(abs(i//size-x)for x in coords)<=1)==(a=='near'))
  paidsets.append({p[0]for p in P})
 assert not(paidsets[0]&paidsets[1])
 assert b['stock']['water']==v0['stock']['water']+b['allocation']['bedAddedW']
 if not b['stock']['liquid']:
  assert not w['allocation']['addedN'] and not b['allocation']['bedAddedW'] and len({v['cells']for v in (b,w,k,v0)})==1
  for i in range(43):assert all({a:v for a,v in z[x][i].items()if a!='arm'}=={a:v for a,v in z['v1'][i].items()if a!='arm'}for x in ('bed','near','remote'))
 safety=defaultdict(list)
 new=z['near']
 for label in ('v1','bed','remote'):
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
 retained=pool0==0 or (not(lowearly or lowlate) and 10*water1['near']>=9*water1['bed'] and 10*water2['near']>=9*water2['bed'])
 d12={a:z[a][12]['day4CohortActuallyRooted']for a in arms};g2={a:z[a][42]['trueGrassG2Age7']for a in arms}
 results.append({'case':c,'size':b['size'],'fresh':c not in historical,'waterInitially':pool0,'bedAddedW':b['allocation']['bedAddedW'],'addedFiniteMineralN':w['allocation']['addedN'],'actualPaidNearCells':len(w['allocation']['paidCells']),'actualPaidRemoteCells':len(k['allocation']['paidCells']),'waterDays1to14':water1,'waterDays15to35':water2,'lowEarly':lowearly,'lowLate':lowlate,'hydrologyRetained':retained,'ecologyLosses':dict(safety),'additionalRootsOnD12':d12['near']>=max(d12['bed'],d12['v1'])+2,'g2Gain':g2['near']>max(g2['bed'],g2['v1']),'betterThanRemote':d12['near']>d12['remote'],'arms':{a:{'literalWater':[[v['day'],*v['physicalBasin']]for v in z[a]],'day4F0Germs':z[a][4]['openingDay4CohortTotal'],'day12Root':d12[a],'day12Edible':z[a][12]['day4CohortRootedEdible'],'G1SeedBirths35':z[a][35]['actualOpeningGrassDaughterSeeds'],'G2Edible7':g2[a],'lateActualMiteMeals':meals(z[a],14,35,range(5))}for a in arms}})
fresh=[r for r in results if r['fresh']]
scope={str(n):len([r for r in fresh if r['size']==n and r['waterInitially']>0])>=2 and any(r['size']==n and r['g2Gain']for r in fresh) and any(r['size']==n and r['betterThanRemote']for r in fresh)for n in (300,450)}
allwater=all(r['hydrologyRetained']for r in results)
report={'source':os.environ['GITHUB_SHA'],'cases':results,'structural':48,'newNativeArmCount':28,'archivedV1ReferenceCount':4,'allFourHistoricalV1AndBedExact':True,'waterRetainedAll':allwater,'freshPositiveD12':sum(r['additionalRootsOnD12']for r in fresh),'producerTargetBothSizes':scope,'completeNativeCandidateAdmission':allwater and sum(r['additionalRootsOnD12']for r in fresh)>=3 and all(scope.values()) and not any(r['ecologyLosses']for r in results),'noProductionOrHardware':True}
(out/'summary.json').write_text(json.dumps(report,indent=2,sort_keys=True)+'\n')
print('complete R270 analysis; water retained',allwater,'producer scope',scope,'admission',report['completeNativeCandidateAdmission'])
