"""Read original native artifacts; all true per-basin, total-water and ecological outcomes retained."""
from pathlib import Path
from hashlib import sha256
from collections import defaultdict
import json,os,re,sys
root,out,oldroot=map(Path,sys.argv[1:]);parent='a2f1013b222618cce3249e27efb6b7dc5371b93b';cases=('300-s1','300-s2','450-s1','450-s2','300-t1','300-t2','450-t1','450-t2');arms=('v1','bed','equal','pair')
read=lambda p:json.loads(p.read_bytes());dg=lambda b:sha256(b).hexdigest()
def seal(d,head=None,base=parent):
 m={}
 for l in (d/'evidence.sha256').read_text().splitlines():
  h,n=l.split('  ./',1);assert re.fullmatch('[0-9a-f]{64}',h)and '/'not in n and n not in m;assert dg((d/n).read_bytes())==h;m[n]=h
 assert set(m)=={p.name for p in d.iterdir()if p.is_file()}-{'evidence.sha256'}
 assert (d/'source').read_text().splitlines()[:2]==[head or os.environ['GITHUB_SHA'],base]
def rows(t,k):return [json.loads(l[len(k)+1:])for l in t.splitlines()if l.startswith(k+' ')]
def loss(a,b,n,p):return a-b>=n and a>0 and (a-b)*100>a*p
def sumrange(z,lo,hi,f):return sum(f(v)for v in z[lo:hi+1])
def meals(z,lo,hi,cols):return sum(z[hi]['meals'][i]-z[lo]['meals'][i]for i in cols)
def water(v):return sum(x[0]for x in v['physicalEachBasin'])
g=root/'r275-structure';seal(g);structure=read(g/'structural.json');assert len(structure)==192 and len({(v['caseNumber'],v['arm'])for v in structure})==192
meta=read(g/'openings.json');op={(v['caseNumber'],v['arm']):v for v in meta};assert len(meta)==32 and set(op)=={(c,a)for c in cases for a in arms};plans={p['caseNumber']:p for p in read(g/'plans.json')};assert set(plans)==set(cases)
struct={}
for n in (300,450):
 vals=[v for v in structure if v['arm']=='pair'and v['size']==n];hold=[v for v in vals if 'holdout'in v['caseNumber']];assert len(vals)==24 and len(hold)==8
 ok=lambda v:len(v['basins'])==2 and not v['allocation']['fallback']
 struct[str(n)]={'all':sum(ok(v)for v in vals),'holdout':sum(ok(v)for v in hold),'failed':[v['caseNumber']for v in vals if not ok(v)]}
hist=read(Path(__file__).with_name('old-lock.json'));assert set(hist)==set(cases[:4]);actualNew=0;report=[]
for c in cases:
 p=plans[c];d=root/('r275-'+c);seal(d);assert read(d/'plan.json')==p;assert (d/'residual-identity-source').read_text().splitlines()==['2b0fff5d1dc7b5c5b86cb10d45d666495ac6c8b1','361297253d4f84ad3a357f67e83bb9c2f5370219'];z={};original={};residual={}
 for a in arms:
  m=op[c,a];alias=p['aliases'].get(a)
  if alias:
   assert alias in z and all(m[k]==op[c,alias][k]for k in ('cells','temperature','rngSeed','start','frozenBasins','stock','list'));z[a]=z[alias];original[a]=m;residual[a]=residual[alias];continue
  locked=hist.get(c,{}).get(a)
  if locked:
   src=oldroot/locked['path'];seal(src,locked['head'],locked['parent']);raw=(src/(a+'.log')).read_bytes();assert dg(raw)==locked['fileSha'];assert all(m[k]==locked[k]for k in ('cells','temperature','rngSeed','start'))
  else:
   assert a in p['run'];raw=(d/(a+'.log')).read_bytes();actualNew+=1
  txt=raw.decode();o,=rows(txt,'WET_BANK_NATIVE_OPEN');e,=rows(txt,'WET_BANK_NATIVE_CLOSED');f,=rows(txt,'WET_BANK_NATIVE_FATES');dd=rows(txt,'WET_BANK_NATIVE_DAY');assert len(dd)==43 and [v['day']for v in dd]==list(range(43));assert o['caseNumber']==e['caseNumber']==c and o['arm']==e['arm']==a
  if locked:
   assert o['initialState']==locked['initial'] and all(o['meta'][k]==locked[k]for k in ('cells','temperature','rngSeed','start')) and o['meta']['stock']==m['stock']and o['meta']['list']==m['list']and o['meta']['frozenBasin']==m['frozenBasin'];assert len(m['basins'])<=1
   for v in dd:v['physicalEachBasin']=[v['physicalBasin']]if m['basins']else [];v['globalJoinedBasinWaterComponents']=0
  else:assert o['meta']==m
  r,=rows(txt,'WET_BANK_NATIVE_RESIDUAL');assert isinstance(r,list)and len({v['id']for v in r})==len(r)
  for t in r:
   seed,whole,orig=t['seed'],t['whole'],t['origin'];assert seed['species']=='TreeSeed'and seed['parent']is None and not seed['arrival'] and seed['residual_tree_origin']==orig;assert orig['owner']<t['id']and orig['source_cell']['species']=='TreeLeaf'and whole['species']=='TreeStem'and orig['whole_finish']==whole['finish']and whole['finish'][0]<seed['birth'];assert orig['source_owner_parts'][0]>0 and (not orig['source_owner_parts'][1]or not orig['source_owner_parts'][2]);assert orig['source_cell']['rb']&15>=2 and orig['source_cell']['rb']>>4>=2
  residual[a]=r;b=o['nativeBudget'];assert b==[m['stock']['water'],m['stock']['mineral']]
  for i,v in enumerate(dd):
   assert v['caseNumber']==c and v['arm']==a and v['time']==o['start']+9600*i and v['budget']==b and sum(v['waterPhases'])==b[0];assert len(v['physicalEachBasin'])==len(m['basins']) and v['globalJoinedBasinWaterComponents']>=0 and (len(m['basins'])==2 or v['globalJoinedBasinWaterComponents']==0)
   assert all(len(q)==4 and q[0]<=q[1] and min(q)>=0 for q in v['physicalEachBasin']);assert sum(q[1]for q in v['physicalEachBasin'])<=v['physicalBasin'][1]
   assert v['day4CohortRootedEdible']<=v['day4CohortActuallyRooted']<=v['openingDay4CohortTotal']<=m['stock']['grass']and v['trueGrassG2Age7']<=v['trueGrassG2RootedAge7']and len(v['meals'])==6
   if i:assert all(y>=x for x,y in zip(dd[i-1]['meals'],v['meals']))
  assert e['end']==o['start']+42*9600 and dd[0]['physicalBasin'][0]==m['initialConnected']['largest'] and dd[0]['physicalBasin'][3]==m['initialDepth'];assert dd[0]['physicalEachBasin']==[[q['area'],q['area'],1,q['depth']]for q in m['basins']];assert sum(q[1]for q in dd[0]['physicalEachBasin'])==m['stock']['liquid']
  assert len(f['openingPlants'])==dd[-1]['openingGrassGerminated'] and len({v['id']for v in f['openingPlants']})==len(f['openingPlants']);z[a]=dd;original[a]=m
 v0,b,e,w=(original[a]for a in arms);assert e['stock']['water']==w['stock']['water'] and e['stock']['water']==b['stock']['water']+e['allocation']['dose'];assert all(v['stock']['mineral']==b['stock']['mineral'] and v['stock']['grass']==b['stock']['grass']and v['temperature']==b['temperature']and v['rngSeed']==b['rngSeed']for v in (v0,e,w));assert e['stock']['liquid']==b['stock']['liquid'] and e['basins']==b['basins']and e['list']==b['list']
 old={v['x']for v in b['list']};new={v['x']for v in w['list']};moves=w['allocation']['seedMoves'];assert len(moves)==len({x[0]for x in moves})==len({x[1]for x in moves});assert {x[0]for x in moves}==old-new and {x[1]for x in moves}==new-old
 for q in (e,w):
  P=q['allocation']['paid'];assert len({v[0]for v in P})==len(P) and sum(v[2]-v[1]for v in P)==q['allocation']['dose'];assert all(0<=i<q['size']**2 and 0<x<y<=6 and i//q['size']not in q['lakeColumns']for i,x,y in P)
 safety=defaultdict(list);new=z['pair']
 for label in ('v1','bed','equal'):
  base=z[label]
  def guard(field,old,v,n,p):
   if loss(old,v,n,p):safety[label].append([field,old,v])
  for day in (12,21,28,35):
   for field in ('day4CohortActuallyRooted','day4CohortRootedEdible'):guard(field+str(day),base[day][field],new[day][field],3,20)
  for field in ('trueGrassG2Age7','trueGrassG2RootedAge7'):guard(field,base[42][field],new[42][field],2,20)
  field='actualOpeningGrassDaughterSeeds';guard(field,base[35][field],new[35][field],6,20)
  for wk,lo,hi in [('w3',14,21),('w4',21,28),('w5',28,35)]:
   guard(wk+'-late-exposed-food',sumrange(base,lo+1,hi,lambda v:v['rootedFood'][1]),sumrange(new,lo+1,hi,lambda v:v['rootedFood'][1]),8,25)
   for field,cols,mi,pc in [('mite-meals',range(5),8,25),('mite-leaf-meals',[0,2],6,25),('fungus-meals',[4],3,33),('predator-meals',[5],3,33)]:guard(wk+'-'+field,meals(base,lo,hi,cols),meals(new,lo,hi,cols),mi,pc)
   for field,fn,mi,pc in [('mite-days',lambda v:v['liveGuild'][3]>0,2,33),('natural-fungi',lambda v:v['liveIndependentNaturalFungi'],3,30),('predator-days',lambda v:v['liveGuild'][4]>0,2,33)]:guard(wk+'-'+field,sumrange(base,lo+1,hi,fn),sumrange(new,lo+1,hi,fn),mi,pc)
 W1={a:sumrange(z[a],1,14,water)for a in arms};W2={a:sumrange(z[a],15,35,water)for a in arms};viol=[]
 for k,q in enumerate(w['basins']):
  low=[d for d in range(1,15)if new[d]['physicalEachBasin'][k][0]*10<q['area']];late=[d for d in (21,28,35)if new[d]['physicalEachBasin'][k][0]*20<q['area']]
  viol.append({'initial':q['area'],'lowEarly':low,'lowLate':late,'waterDays1to14':sum(v['physicalEachBasin'][k][0]for v in new[1:15]),'waterDays15to35':sum(v['physicalEachBasin'][k][0]for v in new[15:36])})
 joined=[v['day']for v in new if v['globalJoinedBasinWaterComponents']>0];pairInitial=len(w['basins'])==2 and not w['allocation']['fallback'];waterRetained=pairInitial and not joined and not any(v['lowEarly']or v['lowLate']for v in viol)and all(W1['pair']*10>=W1[a]*9 and W2['pair']*10>=W2[a]*9 for a in ('equal','bed'))
 d12={a:z[a][12]['day4CohortActuallyRooted']for a in arms};g2={a:z[a][42]['trueGrassG2Age7']for a in arms}
 report.append({'case':c,'size':b['size'],'fresh':c not in hist,'twoActualPoolsInitially':pairInitial,'fallback':w['allocation']['fallback'],'movedSeeds':moves,'initialWater':{a:original[a]['stock']['water']for a in arms},'initialLiquid':{a:original[a]['stock']['liquid']for a in arms},'waterDays1to14':W1,'waterDays15to35':W2,'individualPoolRetention':viol,'actualGlobalJoinDays':joined,'hydrologyRetained':waterRetained,'ecologyLosses':dict(safety),'positiveD12':d12['pair']>=max(d12['v1'],d12['bed'])+2,'g2Gain':g2['pair']>max(g2['v1'],g2['bed']),'betterThanEqualWater':d12['pair']>d12['equal']or g2['pair']>g2['equal'],'arms':{a:{'dailyLiteralWater':[[v['day'],v['physicalBasin'],v['physicalEachBasin'],v['globalJoinedBasinWaterComponents']]for v in z[a]],'day4F0Germs':z[a][4]['openingDay4CohortTotal'],'D12Root':d12[a],'D12Edible':z[a][12]['day4CohortRootedEdible'],'G1TrueSeed35':z[a][35]['actualOpeningGrassDaughterSeeds'],'G2Own7Edible':g2[a],'lateActualMiteMeals':meals(z[a],14,35,range(5)),'lateRootedEdibleFoodDays':sum(v['rootedFood'][1]for v in z[a][15:36]),'residualTreeOrigins':residual[a]}for a in arms}})
assert actualNew==sum(len(p['run'])for p in plans.values())==24
fresh=[r for r in report if r['fresh']];scope={str(n):any(r['size']==n and r['g2Gain']for r in fresh)and any(r['size']==n and r['betterThanEqualWater']for r in fresh)for n in (300,450)};allwater=all(r['hydrologyRetained']for r in report);structok=all(v['holdout']>=7 for v in struct.values());target=sum(r['positiveD12']for r in fresh)
res={'source':os.environ['GITHUB_SHA'],'structure':struct,'structuralHoldoutPassed':structok,'cases':report,'newNativeArmCount':actualNew,'archivedV1BedExactCount':8,'waterRetainedAll':allwater,'freshPositiveD12':target,'producerTargetBothSizes':scope,'completeNativeCandidateAdmission':structok and allwater and target>=3 and all(scope.values())and not any(r['ecologyLosses']for r in report),'noProductionOrHardware':True}
(out/'summary.json').write_text(json.dumps(res,indent=2,sort_keys=True)+'\n');print('R275 structures',struct,'water retained',allwater,'fresh root',target,'producer scope',scope,'admission',res['completeNativeCandidateAdmission'])
