"""Exact, complete actual raw data; original R270 failure remains documented.
No historical successful world rerun, no result imputation or synthetic physics."""
from hashlib import sha256
from pathlib import Path
from collections import defaultdict
import json,os,re,sys
root,out,old267,old270=map(Path,sys.argv[1:]); parent='b8aa15a7b5a40d67770dd7a12ae2c9c56e985974'
cases=('300-q1','300-q2','450-q1','450-q2','300-r1','300-r2','450-r1','450-r2','300-s1','300-s2','450-s1','450-s2')
arms=('v1','bed','near','nearwet','remotewet')
read=lambda p:json.loads(p.read_bytes()); dg=lambda b:sha256(b).hexdigest()
def seal(d,head=None,base=parent):
 m={}
 for l in (d/'evidence.sha256').read_text().splitlines():
  h,n=l.split('  ./',1);assert re.fullmatch('[0-9a-f]{64}',h)and '/'not in n and n not in m;assert dg((d/n).read_bytes())==h;m[n]=h
 assert set(m)=={x.name for x in d.iterdir()if x.is_file()}-{'evidence.sha256'}
 assert (d/'source').read_text().splitlines()[:2]==[head or os.environ['GITHUB_SHA'],base]
def rows(txt,tag):return [json.loads(l[len(tag)+1:])for l in txt.splitlines()if l.startswith(tag+' ')]
def loss(old,new,a,p):return old-new>=a and old>0 and (old-new)*100>old*p
def sumrange(z,lo,hi,fn):return sum(fn(v)for v in z[lo:hi+1])
def meals(z,lo,hi,cols):return sum(z[hi]['meals'][i]-z[lo]['meals'][i]for i in cols)
g=root/'r274-structure';seal(g);struct=read(g/'structural.json');assert len(struct)==240 and len({(v['caseNumber'],v['arm'])for v in struct})==240
meta=read(g/'openings.json');op={(m['caseNumber'],m['arm']):m for m in meta};assert len(meta)==60 and set(op)=={(c,a)for c in cases for a in arms}
historical=read(Path(__file__).with_name('old-lock.json'));assert set(historical)==set(cases[:8]) and all(set(v)=={'v1','bed','near'}for v in historical.values())
results=[]
for c in cases:
 d=root/('r274-'+c);seal(d)
 assert (d/'residual-identity-source').read_text().splitlines()==['2b0fff5d1dc7b5c5b86cb10d45d666495ac6c8b1','361297253d4f84ad3a357f67e83bb9c2f5370219']
 z={};orig={};residual={}
 for a in arms:
  m=op[c,a];locked=historical.get(c,{}).get(a)
  if locked:
   src=(old267 if locked['run']==51561093269 else old270)/locked['path'];seal(src,locked['head'],locked['parent']);raw=(src/(a+'.log')).read_bytes();assert dg(raw)==locked['fileSha']
   assert all(m[k]==locked[k]for k in ('cells','temperature','rngSeed','start'))
  else:raw=(d/(a+'.log')).read_bytes()
  txt=raw.decode();o,=rows(txt,'WET_BANK_NATIVE_OPEN');e,=rows(txt,'WET_BANK_NATIVE_CLOSED');f,=rows(txt,'WET_BANK_NATIVE_FATES')
  dd=rows(txt,'WET_BANK_NATIVE_DAY');assert len(dd)==43 and [r['day']for r in dd]==list(range(43));assert o['caseNumber']==e['caseNumber']==c and o['arm']==e['arm']==a
  if locked:
   assert o['initialState']==locked['initial'] and all(o['meta'][k]==locked[k]for k in ('cells','temperature','rngSeed','start'))
   assert o['meta']['stock']==m['stock'] and o['meta']['list']==m['list'];residual[a]=None # no claim this observer existed in old artifact
  else:
   assert o['meta']==m
   rr,=rows(txt,'WET_BANK_NATIVE_RESIDUAL');assert isinstance(rr,list) and len({p['id']for p in rr})==len(rr)
   for p in rr:
    seed,whole,x=p['seed'],p['whole'],p['origin'];assert seed['species']=='TreeSeed' and seed['parent'] is None and not seed['arrival'] and seed['residual_tree_origin']==x
    assert x['owner']<p['id'] and x['source_cell']['species']=='TreeLeaf' and whole['species']=='TreeStem' and x['whole_finish']==whole['finish'] and whole['finish'][0]<seed['birth']
    assert x['source_owner_parts'][0]>0 and (not x['source_owner_parts'][1] or not x['source_owner_parts'][2]);assert (x['source_cell']['rb']&15)>=2 and x['source_cell']['rb']>>4>=2
    for q in p['children']:assert q['id']>p['id'] and q['species']=='TreeStem' and q['birth']>=seed['birth']
   residual[a]=rr
  b=o['nativeBudget'];assert b==[m['stock']['water'],m['stock']['mineral']]
  for i,v in enumerate(dd):
   assert v['caseNumber']==c and v['arm']==a and v['day']==i and v['time']==o['start']+9600*i and v['budget']==b and sum(v['waterPhases'])==b[0]
   assert v['day4CohortRootedEdible']<=v['day4CohortActuallyRooted']<=v['openingDay4CohortTotal']<=m['stock']['grass'] and v['trueGrassG2Age7']<=v['trueGrassG2RootedAge7'] and len(v['meals'])==6
   if i:assert all(y>=x for x,y in zip(dd[i-1]['meals'],v['meals']))
  assert (e['end'],dd[0]['physicalBasin'][0],dd[0]['physicalBasin'][3])==(o['start']+42*9600,m['stock']['liquid'],m['initialDepth'])
  assert len(f['openingPlants'])==dd[-1]['openingGrassGerminated'] and len({v['id']for v in f['openingPlants']})==len(f['openingPlants'])
  z[a]=dd;orig[a]=m
 b,n,v0,w,r=(orig[a]for a in ('bed','near','v1','nearwet','remotewet'))
 for q in (n,v0,w,r):
  assert all(q[k]==b[k]for k in ('temperature','rngSeed','lakeColumns','frozenBasin','initialDepth')) and q['stock']['liquid']==b['stock']['liquid']
  assert [{k:v for k,v in x.items()if k not in ('water','mineral')}for x in q['list']]==[{k:v for k,v in x.items()if k not in ('water','mineral')}for x in b['list']]
 assert n['stock']['water']==b['stock']['water']==v0['stock']['water']+b['allocation']['bedAddedW']
 assert n['stock']['mineral']==w['stock']['mineral']==r['stock']['mineral']==b['stock']['mineral']+n['allocation']['addedN']
 assert w['stock']['water']==r['stock']['water']==n['stock']['water']+w['allocation']['addedPocketWater']
 coords=[x['x']for x in n['list']if x['kind']=='grass'];cols=set(n['allocation']['seedPocketColumns']);size=n['size'];sets=[];N={p[0]for p in n['allocation']['paidCells']}
 for a,m in [('nearwet',w),('remotewet',r)]:
  assert m['allocation']['paidCells']==n['allocation']['paidCells'] and m['allocation']['addedN']==n['allocation']['addedN']
  P=m['allocation']['waterPaid'];assert len({p[0]for p in P})==len(P);assert sum(p[2]-p[1]for p in P)==m['allocation']['addedPocketWater']==m['allocation']['requiredPocketWater']==w['allocation']['addedPocketWater']
  for i,old,new in P:
   assert 0<=i<size*size and 0<old<new<=6 and ((i//size in cols)==(a=='nearwet')) and ((min(abs(i//size-x)for x in coords)<=1)==(a=='nearwet'))
   assert ((i in N)==(a=='nearwet'))
  sets.append({p[0]for p in P})
 assert not(sets[0]&sets[1])
 if not b['stock']['liquid']:
  assert not w['allocation']['addedPocketWater'] and not n['allocation']['addedN'] and not b['allocation']['bedAddedW'] and len({v['cells']for v in orig.values()})==1
  for i in range(43):assert all({a:v for a,v in z[x][i].items()if a!='arm'}=={a:v for a,v in z['v1'][i].items()if a!='arm'}for x in arms)
 safety=defaultdict(list);new=z['nearwet']
 for label in ('v1','bed','near','remotewet'):
  base=z[label]
  def guard(field,old,v,n,p):
   if loss(old,v,n,p):safety[label].append([field,old,v])
  for day in (12,21,28,35):
   for field in ('day4CohortActuallyRooted','day4CohortRootedEdible'):guard(field+str(day),base[day][field],new[day][field],3,20)
  for field in ('trueGrassG2Age7','trueGrassG2RootedAge7'):guard(field,base[42][field],new[42][field],2,20)
  field='actualOpeningGrassDaughterSeeds';guard(field,base[35][field],new[35][field],6,20)
  for wk,lo,hi in [('w3',14,21),('w4',21,28),('w5',28,35)]:
   guard(wk+'-late-exposed-food',sumrange(base,lo+1,hi,lambda v:v['rootedFood'][1]),sumrange(new,lo+1,hi,lambda v:v['rootedFood'][1]),8,25)
   for field,cc,mi,pc in [('mite-meals',range(5),8,25),('mite-leaf-meals',[0,2],6,25),('fungus-meals',[4],3,33),('predator-meals',[5],3,33)]:guard(wk+'-'+field,meals(base,lo,hi,cc),meals(new,lo,hi,cc),mi,pc)
   for field,func,mi,pc in [('mite-days',lambda v:v['liveGuild'][3]>0,2,33),('natural-fungi',lambda v:v['liveIndependentNaturalFungi'],3,30),('predator-days',lambda v:v['liveGuild'][4]>0,2,33)]:guard(wk+'-'+field,sumrange(base,lo+1,hi,func),sumrange(new,lo+1,hi,func),mi,pc)
 pool0=b['stock']['liquid'];water1={a:sumrange(z[a],1,14,lambda v:v['physicalBasin'][0])for a in arms};water2={a:sumrange(z[a],15,35,lambda v:v['physicalBasin'][0])for a in arms}
 lowearly=[d for d in range(1,15)if 10*new[d]['physicalBasin'][0]<pool0];lowlate=[d for d in (21,28,35)if 20*new[d]['physicalBasin'][0]<pool0]
 retained=pool0==0 or (not(lowearly or lowlate)and 10*water1['nearwet']>=9*water1['bed'] and 10*water2['nearwet']>=9*water2['bed'])
 d12={a:z[a][12]['day4CohortActuallyRooted']for a in arms};g2={a:z[a][42]['trueGrassG2Age7']for a in arms}
 results.append({'case':c,'size':b['size'],'fresh':c not in historical,'waterInitially':pool0,'bedAddedW':b['allocation']['bedAddedW'],'addedFiniteMineralN':n['allocation']['addedN'],'equalAddedFiniteWater':w['allocation']['addedPocketWater'],'actualPaidNearWaterCells':len(w['allocation']['waterPaid']),'actualPaidRemoteWaterCells':len(r['allocation']['waterPaid']),'waterDays1to14':water1,'waterDays15to35':water2,'lowEarly':lowearly,'lowLate':lowlate,'hydrologyRetained':retained,'ecologyLosses':dict(safety),'additionalRootsOnD12':d12['nearwet']>=max(d12['bed'],d12['v1'])+2,'g2Gain':g2['nearwet']>max(g2['bed'],g2['v1']),'betterThanEqualWaterRemote':d12['nearwet']>d12['remotewet']or g2['nearwet']>g2['remotewet'],'arms':{a:{'literalWater':[[v['day'],*v['physicalBasin']]for v in z[a]],'waterPhases':[[v['day'],*v['waterPhases']]for v in z[a]],'day4F0Germs':z[a][4]['openingDay4CohortTotal'],'day12Root':d12[a],'day12Edible':z[a][12]['day4CohortRootedEdible'],'G1SeedBirths35':z[a][35]['actualOpeningGrassDaughterSeeds'],'G2Edible7':g2[a],'lateActualMiteMeals':meals(z[a],14,35,range(5)),'residualTreeOrigins':residual[a]}for a in arms}})
fresh=[r for r in results if r['fresh']]
scope={str(n):len([r for r in fresh if r['size']==n and r['waterInitially']>0])>=2 and any(r['size']==n and r['g2Gain']for r in fresh)and any(r['size']==n and r['betterThanEqualWaterRemote']for r in fresh)for n in (300,450)}
allwater=all(r['hydrologyRetained']for r in results);recovered=next(r['hydrologyRetained']for r in results if r['case']=='300-r2')
report={'source':os.environ['GITHUB_SHA'],'cases':results,'structural':48,'newNativeArmCount':36,'archivedV1BedNearReferenceCount':24,'allHistoricalOpeningsExact':True,'originalR270WorkflowConclusion':'failure (unrelated remote identity; used 24 complete independently sealed v1/bed/near logs only)','waterRetainedAll':allwater,'priorFailed300r2Recovered':recovered,'freshPositiveD12':sum(r['additionalRootsOnD12']for r in fresh),'producerTargetBothSizes':scope,'completeNativeCandidateAdmission':allwater and recovered and sum(r['additionalRootsOnD12']for r in fresh)>=3 and all(scope.values())and not any(r['ecologyLosses']for r in results),'noProductionOrHardware':True}
(out/'summary.json').write_text(json.dumps(report,indent=2,sort_keys=True)+'\n');print('R274 water retention all',allwater,'existing 300r2',recovered,'fresh producer target',scope,'admission',report['completeNativeCandidateAdmission'])
