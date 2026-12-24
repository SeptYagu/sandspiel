"""Actual equal finite water on old exact two-basin geometry; original raw native evidence, no release."""
from pathlib import Path
from hashlib import sha256
from collections import defaultdict
import json,os,re,sys
root,out,oldroot=map(Path,sys.argv[1:]);parent='823754cd5ba6b3e8a19c540dee8305d1aacd6559';oldparent='a2f1013b222618cce3249e27efb6b7dc5371b93b';oldhead='530599c5f1f8c5e317934fd921fcbd3fbe411a9e'
dg=lambda b:sha256(b).hexdigest();read=lambda p:json.loads(p.read_bytes());canon=lambda v:dg(json.dumps(v,sort_keys=True,separators=(',',':')).encode())
lock=read(Path(__file__).with_name('old-lock.json'));cases=('300-s1','300-s2','450-s1','450-s2','300-t1','300-t2','450-t1','450-t2');assert set(lock['cases'])==set(cases)
def seal(d,head=None,base=parent):
 m={}
 for l in (d/'evidence.sha256').read_text().splitlines():
  h,n=l.split('  ./',1);assert re.fullmatch('[0-9a-f]{64}',h)and not Path(n).is_absolute()and '..'not in Path(n).parts and n not in m;assert dg((d/n).read_bytes())==h;m[n]=h
 assert set(m)=={p.relative_to(d).as_posix()for p in d.rglob('*')if p.is_file()}-{'evidence.sha256'}
 assert (d/'source').read_text().splitlines()[:2]==[head or os.environ['GITHUB_SHA'],base]
def raw(t,k):return [l[len(k)+1:]for l in t.splitlines()if l.startswith(k+' ')]
def one(t,k):s,=raw(t,k);return json.loads(s)
def parse(t,c,a,m):
 o=one(t,'WET_BANK_NATIVE_OPEN');e=one(t,'WET_BANK_NATIVE_CLOSED');f=one(t,'WET_BANK_NATIVE_FATES')['openingPlants'];res=one(t,'WET_BANK_NATIVE_RESIDUAL');dd=list(map(json.loads,raw(t,'WET_BANK_NATIVE_DAY')))
 assert len(dd)==43 and o['caseNumber']==e['caseNumber']==c and o['arm']==e['arm']==a and o['meta']==m
 assert o['nativeBudget']==[m['stock']['water'],m['stock']['mineral']]
 assert e['end']==o['start']+42*9600
 assert dd[0]['physicalEachBasin']==[[p['area'],p['area'],1,p['depth']]for p in m['basins']]
 assert sum(p[1]for p in dd[0]['physicalEachBasin'])==m['stock']['liquid']
 assert dd[0]['physicalBasin'][0]==m['initialConnected']['largest']and dd[0]['physicalBasin'][3]==m['initialDepth']
 for i,v in enumerate(dd):
  assert v['caseNumber']==c and v['arm']==a and v['day']==i and v['time']==o['start']+9600*i and v['budget']==o['nativeBudget']and sum(v['waterPhases'])==v['budget'][0]
  assert len(v['physicalEachBasin'])==len(m['basins'])==2 and v['globalJoinedBasinWaterComponents']>=0
  assert all(len(q)==4 and q[0]<=q[1] and min(q)>=0 for q in v['physicalEachBasin']);assert sum(q[1]for q in v['physicalEachBasin'])<=v['physicalBasin'][1]
  assert v['day4CohortRootedEdible']<=v['day4CohortActuallyRooted']<=v['openingDay4CohortTotal']<=m['stock']['grass']and v['trueGrassG2Age7']<=v['trueGrassG2RootedAge7']and len(v['meals'])==6
  if i:assert all(y>=x for x,y in zip(dd[i-1]['meals'],v['meals']))
 assert len(f)==dd[-1]['openingGrassGerminated']and len({v['id']for v in f})==len({v['openingSeed']for v in f})==len(f)
 assert all(p['alive']==(p['finish']is None)and p['openingSeed']in o['fundedSeeds'] and o['start']<=p['born']<=e['end']and (not p['finish']or p['born']<=p['finish'][0]<=e['end'])for p in f)
 for p in res:
  seed,whole,orig=p['seed'],p['whole'],p['origin'];assert seed['species']=='TreeSeed'and seed['parent']is None and not seed['arrival']and seed['residual_tree_origin']==orig
  assert orig['owner']<p['id']and orig['source_cell']['species']=='TreeLeaf'and whole['species']=='TreeStem'and orig['whole_finish']==whole['finish']and whole['finish'][0]<seed['birth']
  assert orig['source_owner_parts'][0]>0 and (not orig['source_owner_parts'][1]or not orig['source_owner_parts'][2]) and orig['source_cell']['rb']&15>=2 and orig['source_cell']['rb']>>4>=2
  for q in p['children']:assert q['id']>p['id']and q['species']=='TreeStem'and q['birth']>=seed['birth']
 return o,dd,f,e,res
def loss(a,b,n,p):return a-b>=n and a>0 and (a-b)*100>a*p
def sumr(z,lo,hi,f):return sum(f(v)for v in z[lo:hi+1])
def meals(z,lo,hi,cols):return sum(z[hi]['meals'][i]-z[lo]['meals'][i]for i in cols)
def water(v):return sum(x[0]for x in v['physicalEachBasin'])
def safety(base,new):
 g=[]
 def guard(field,x,v,n,p):
  if loss(x,v,n,p):g.append([field,x,v])
 guard('D4 true actual opening germination',base[4]['openingDay4CohortTotal'],new[4]['openingDay4CohortTotal'],3,20)
 guard('D42 true actual opening germination',base[42]['openingGrassGerminated'],new[42]['openingGrassGerminated'],3,20)
 for day in (12,21,28,35):
  for field in ('day4CohortActuallyRooted','day4CohortRootedEdible'):guard(field+str(day),base[day][field],new[day][field],3,20)
 for field in ('trueGrassG2Age7','trueGrassG2RootedAge7'):guard(field,base[42][field],new[42][field],2,20)
 guard('actualOpeningGrassDaughterSeeds',base[35]['actualOpeningGrassDaughterSeeds'],new[35]['actualOpeningGrassDaughterSeeds'],6,20)
 for wk,lo,hi in [('w3',14,21),('w4',21,28),('w5',28,35)]:
  guard(wk+'-late-exposed-food',sumr(base,lo+1,hi,lambda v:v['rootedFood'][1]),sumr(new,lo+1,hi,lambda v:v['rootedFood'][1]),8,25)
  for field,cols,mi,pc in [('mite-meals',range(5),8,25),('mite-leaf-meals',[0,2],6,25),('fungus-meals',[4],3,33),('predator-meals',[5],3,33)]:guard(wk+'-'+field,meals(base,lo,hi,cols),meals(new,lo,hi,cols),mi,pc)
  for field,fn,mi,pc in [('mite-days',lambda v:v['liveGuild'][3]>0,2,33),('natural-fungi',lambda v:v['liveIndependentNaturalFungi'],3,30),('predator-days',lambda v:v['liveGuild'][4]>0,2,33)]:guard(wk+'-'+field,sumr(base,lo+1,hi,fn),sumr(new,lo+1,hi,fn),mi,pc)
 return g
def geometry(p,r,m):
 assert len(p['basins']) in (1,2) and (r['allocation']['active']==(len(p['basins'])==2 and not p['allocation']['fallback'])) and r['allocation']['active']==m['allocation']['active']
 assert all(q['allocation']['base']==p['allocation']for q in (r,m))
 for q,a in [(r,'rim'),(m,'remote')]:
  assert q['arm']==a and all(q[k]==p[k]for k in ('caseNumber','size','seed','season','start','fresh','rngSeed','temperature','lakeColumns','frozenBasin','frozenBasins','basins','initialConnected','initialDepth'))
  assert all(q['stock'][k]==p['stock'][k]for k in p['stock']if k not in ('water','soilWater')) and q['stock']['water']==p['stock']['water']+q['allocation']['dose']and q['stock']['soilWater']==p['stock']['soilWater']+q['allocation']['dose']
  assert [{k:v for k,v in x.items() if k!='water'}for x in q['list']]==[{k:v for k,v in x.items() if k!='water'}for x in p['list']]
  paid=q['allocation']['paid'];assert len({v[0]for v in paid})==len(paid)and all(0<=i<q['size']**2 and i//q['size']not in q['lakeColumns']and 0<=x<y<=6 for i,x,y in paid)and sum(y-x for i,x,y in paid)==q['allocation']['dose']
 n=p['size'];shore=r['allocation']['shore'];assert shore==m['allocation']['shore'];assert r['stock']['water']==m['stock']['water'] and r['allocation']['dose']==m['allocation']['dose']
 assert len(shore)==(2 if r['allocation']['active']else 0);sets=[]
 for q in shore:
  f=set(q['first']);o=set(q['outer']);w=set(q['waterFace']);assert not(f&o)and w<=f and q['sideDeficit']<=len(f) and q['dose']>=0 and all(i//n not in p['lakeColumns']for i in f|o);sets.append(f|o)
 if sets:assert not(sets[0]&sets[1])
 target={i:5 for q in shore for i in q['first']};target.update({i:4 for q in shore for i in q['outer']})
 assert sum(q['dose']for q in shore)==r['allocation']['dose']
 assert all(i in target and y==target[i] for i,x,y in r['allocation']['paid'])and all(i not in target for i,x,y in m['allocation']['paid'])
 if not r['allocation']['active']:assert not target and not r['allocation']['dose'] and r['cells']==m['cells']==p['cells']
 else:assert not r['allocation']['dose'] or (r['cells']!=m['cells'] and r['cells']!=p['cells'])
def trajectory(z,f,start):
 endpoints=defaultdict(int)
 for q in f:
  if q['born']<=start+4*9600:
   k=q['finish'][1]if q['finish']and q['finish'][0]<=start+12*9600 else 'Alive';endpoints[k]+=1
 return {'D4Germs':z[4]['openingDay4CohortTotal'],'D12Fates':dict(endpoints),'D12Root':z[12]['day4CohortActuallyRooted'],'D12Edible':z[12]['day4CohortRootedEdible'],'D35TrueSeed':z[35]['actualOpeningGrassDaughterSeeds'],'G2Rooted7':z[42]['trueGrassG2RootedAge7'],'G2Edible7':z[42]['trueGrassG2Age7'],'lateFood':sumr(z,15,35,lambda v:v['rootedFood'][1]),'lateMiteMeals':meals(z,14,35,range(5)),'actualTypedLateMeals':[z[35]['meals'][i]-z[14]['meals'][i]for i in range(6)],'waterDays1to14':sumr(z,1,14,water),'waterDays15to35':sumr(z,15,35,water),'dailyWater':[[v['day'],v['physicalBasin'],v['physicalEachBasin'],v['globalJoinedBasinWaterComponents']]for v in z],'wholeOpeningFates':f}
g=root/'r279-structure';seal(g);oldg=oldroot/'r275-structure';seal(oldg,oldhead,oldparent);assert dg((oldg/'openings.json').read_bytes())==lock['oldOpeningsSha']and dg((oldg/'structural.json').read_bytes())==lock['oldStructuralSha']
struct=read(g/'structural.json');oldstruct=read(oldg/'structural.json');assert len(struct)==144 and len(oldstruct)==192
s={ (m['caseNumber'],m['arm']):m for m in struct};assert len(s)==144
bins={}
for n in (300,450):
 olds=[m for m in oldstruct if m['arm']=='pair'and m['size']==n];assert len(olds)==24;counts={'knownTwo':0,'holdoutTwo':0,'unchangedFallbacks':0}
 for p in olds:
  c=p['caseNumber'];assert s[c,'pair']==p;geometry(p,s[c,'rim'],s[c,'remote'])
  if s[c,'rim']['allocation']['active']:counts['knownTwo']+=1;counts['holdoutTwo']+=int('holdout'in c)
  else:counts['unchangedFallbacks']+=1
 assert counts=={'knownTwo':23,'holdoutTwo':7,'unchangedFallbacks':1};bins[str(n)]=counts
m=read(g/'openings.json');oldm=read(oldg/'openings.json');op={(v['caseNumber'],v['arm']):v for v in m};po={v['caseNumber']:v for v in oldm if v['arm']=='pair'};assert len(op)==24 and set(po)==set(cases)
prev=oldroot/'r275-summary'/'summary.json';assert dg(prev.read_bytes())==lock['oldSummarySha'];prior=read(prev);assert prior['source']==oldhead
b=root/'r279-build';seal(b);bd=(b/'binary.sha256').read_text();assert re.fullmatch('[0-9a-f]{64}\n',bd)and dg((b/'sandtable-native').read_bytes())==bd.strip()
assert (b/'observer-source').read_text().splitlines()==[oldhead,'2b0fff5d1dc7b5c5b86cb10d45d666495ac6c8b1'];assert re.search(r'test result: ok\. [1-9][0-9]* passed; 0 failed',(b/'guard.log').read_text())
results=[];calibration=False
for c in cases:
 d=root/('r279-'+c);q=oldroot/('r275-'+c);seal(d);seal(q,oldhead,oldparent);assert (d/'binary.sha256').read_text()==bd
 p=po[c];r=op[c,'rim'];m=op[c,'remote'];assert p==op[c,'pair'];geometry(p,r,m);assert r['allocation']['active']and r['allocation']['dose']>0
 oldb=(q/'pair.log').read_bytes();l=lock['cases'][c];assert dg(oldb)==l['fileSha'];old=oldb.decode();o,od,of,oe,orr=parse(old,c,'pair',p)
 assert o['initialState']==l['initial']and canon(od)==l['daysDigest']and canon({'openingPlants':of})==l['fatesDigest']and canon(oe)==l['endDigest']and canon(orr)==l['residualDigest']
 if c=='300-s1':
  ct=(d/'pair.log').read_text();co,cd,cf,ce,cr=parse(ct,c,'pair',p)
  assert co==o and raw(ct,'WET_BANK_NATIVE_DAY')==raw(old,'WET_BANK_NATIVE_DAY')and cf==of and ce==oe and cr==orr;calibration=True
 z={'pair':od};tra={'pair':trajectory(od,of,o['start'])}
 for a,v in [('rim',r),('remote',m)]:
  n,nd,nf,ne,nrr=parse((d/(a+'.log')).read_text(),c,a,v);assert n['fundedSeeds']==o['fundedSeeds']and n['start']==o['start']
  z[a]=nd;tra[a]=trajectory(nd,nf,n['start'])
 n=z['rim'];priorcase=next(x for x in prior['cases']if x['case']==c)
 assert priorcase['arms']['pair']['dailyLiteralWater']==tra['pair']['dailyWater']
 pools=[]
 for k,v in enumerate(p['basins']):
  vals={a:[j['physicalEachBasin'][k][0]for j in z[a]]for a in z};floors={a:{'lowEarly':[i for i in range(1,15)if vals[a][i]*10<v['area']],'lowLate':[i for i in (21,28,35)if vals[a][i]*20<v['area']]}for a in z}
  durations={a:sum(vals[a][15:36])for a in vals}
  pools.append({'initial':v['area'],'day1':{a:q[1]for a,q in vals.items()},'day35':{a:q[35]for a,q in vals.items()},'days1to14':{a:sum(q[1:15])for a,q in vals.items()},'days15to35':durations,'floors':floors,'rimImprovementVsBoth':durations['rim']>max(durations['pair'],durations['remote'])and not(floors['rim']['lowEarly']or floors['rim']['lowLate'])})
 joined=[v['day']for v in n if v['globalJoinedBasinWaterComponents']>0]
 retained=not joined and all(not(q['floors']['rim']['lowEarly']or q['floors']['rim']['lowLate'])for q in pools)
 for field,oldfield in [('waterDays1to14','waterDays1to14'),('waterDays15to35','waterDays15to35')]:
  retained=retained and all(tra['rim'][field]*10>=tra[a][field]*9 for a in ('pair','remote')) and all(tra['rim'][field]*10>=priorcase[oldfield][a]*9 for a in ('equal','bed'))
 oldfail=not priorcase['hydrologyRetained'];small=min(range(2),key=lambda k:p['basins'][k]['area'])
 positive=oldfail and pools[small]['rimImprovementVsBoth'] and not joined
 regs={a:safety(z[a],n)for a in ('pair','remote')}
 for a in regs:
  oldf,nowf=tra[a]['D12Fates'],tra['rim']['D12Fates'];x,y=oldf.get('Alive',0),nowf.get('Alive',0);u,v=oldf.get('Detached',0),nowf.get('Detached',0)
  if loss(x,y,3,20):regs[a].append(['D12 actual whole original alive',x,y])
  if v-u>=3 and (u==0 or (v-u)*100>u*20):regs[a].append(['D12 actual whole original Detached excess',u,v])
 producer=(tra['rim']['D12Root']>=max(tra['pair']['D12Root'],tra['remote']['D12Root'])+2 or tra['rim']['G2Edible7']>max(tra['pair']['G2Edible7'],tra['remote']['G2Edible7']))
 results.append({'case':c,'size':p['size'],'oldHydrologyRetained':priorcase['hydrologyRetained'],'dose':r['allocation']['dose'],'shore':r['allocation']['shore'],'individualPools':pools,'actualGlobalJoinDays':joined,'hydrologyRetained':retained,'smallBasinRealRecoveryVsBoth':positive,'producerGainVsBoth':producer,'relatedRegressions':regs,'arms':tra})
assert calibration and len(results)==8
recoveries=[r['case']for r in results if r['smallBasinRealRecoveryVsBoth']];scope={str(n):any(r['size']==n and r['producerGainVsBoth']for r in results)for n in (300,450)}
admission=all(r['hydrologyRetained']and all(not v for v in r['relatedRegressions'].values())for r in results) and len(recoveries)>=3 and all(scope.values())
report={'source':os.environ['GITHUB_SHA'],'priorActualRun':51585879955,'sameNativeObserver':True,'exactOriginalFull42Calibration':calibration,'binarySha256':bd.strip(),'structuralOldPairGeometryPreserved':bins,'actualNewWorlds':16,'actualArchivedPairReferences':8,'smallBasinRealRecoveriesVsBoth':recoveries,'producerTargets':scope,'candidateScopeAdmission':admission,'noProductionOrHardware':True,'cases':results}
(out/'summary.json').write_text(json.dumps(report,indent=2,sort_keys=True)+'\n')
print('R279 true finite rim small water recoveries',recoveries,'actual producer targets',scope,'full admission',admission,'old exact calibration',calibration)
