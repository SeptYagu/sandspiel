"""Actual equal finite water on old exact two-basin geometry; original raw native evidence, no release."""
from pathlib import Path
from hashlib import sha256
from collections import defaultdict
import json,os,re,sys
root,out,oldroot,prior279=map(Path,sys.argv[1:]);parent='823754cd5ba6b3e8a19c540dee8305d1aacd6559';oldparent='a2f1013b222618cce3249e27efb6b7dc5371b93b';oldhead='530599c5f1f8c5e317934fd921fcbd3fbe411a9e'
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
def geometry(p,r,m,v1):
 assert p['arm']=='pair'and r['arm']=='remote'and m['arm']=='balanced'
 assert m['stock']['water']==r['stock']['water']and m['stock']['mineral']==r['stock']['mineral']==p['stock']['mineral']and m['stock']['grass']==p['stock']['grass']
 assert all(m[k]==p[k]for k in ('caseNumber','size','seed','season','start','fresh','rngSeed','temperature'))
 assert m['stock']['liquid']>=p['stock']['liquid']
 a=m['allocation'];alias=a['alias']
 if alias:
  assert alias=='remote' and all(m[k]==r[k]for k in ('cells','stock','list','basins','frozenBasins','frozenBasin','lakeColumns','initialDepth','initialConnected'))
  if a['oldRisk']:assert a['newRisk']['numerator']*a['oldRisk']['denominator']==a['oldRisk']['numerator']*a['newRisk']['denominator']
 else:
  assert len(m['basins'])==2 and not p['allocation']['fallback'] and m['basins']!=p['basins']and m['cells']!=r['cells']
  assert a['newRisk']['numerator']*a['oldRisk']['denominator']<a['oldRisk']['numerator']*a['newRisk']['denominator']
  assert a['raw']+a['dose']==m['stock']['water'];paid=a['paid'];assert len({x[0]for x in paid})==len(paid)and sum(y-x for i,x,y in paid)==a['dose']
  assert all(0<=i<m['size']**2 and i//m['size']not in m['lakeColumns']and 0<=x<y<=6 for i,x,y in paid)
  assert a['oldRisk']['pores']==[[q['dose'],q['area'],len(q['first']),len(q['outer']),len(q['waterFace'])]for q in r['allocation']['shore']]
  assert [v['area']for v in m['basins']]==[x[1]for x in a['newRisk']['pores']]
  orig={x['x']for x in v1['list']};new={x['x']for x in m['list']};moves=a['seedMoves'];assert {x[0]for x in moves}==orig-new and {x[1]for x in moves}==new-orig and len(moves)==len({x[0]for x in moves})==len({x[1]for x in moves})
 return not alias
def trajectory(z,f,start):
 endpoints=defaultdict(int)
 for q in f:
  if q['born']<=start+4*9600:
   k=q['finish'][1]if q['finish']and q['finish'][0]<=start+12*9600 else 'Alive';endpoints[k]+=1
 return {'D4Germs':z[4]['openingDay4CohortTotal'],'D12Fates':dict(endpoints),'D12Root':z[12]['day4CohortActuallyRooted'],'D12Edible':z[12]['day4CohortRootedEdible'],'D35TrueSeed':z[35]['actualOpeningGrassDaughterSeeds'],'G2Rooted7':z[42]['trueGrassG2RootedAge7'],'G2Edible7':z[42]['trueGrassG2Age7'],'lateFood':sumr(z,15,35,lambda v:v['rootedFood'][1]),'lateMiteMeals':meals(z,14,35,range(5)),'actualTypedLateMeals':[z[35]['meals'][i]-z[14]['meals'][i]for i in range(6)],'waterDays1to14':sumr(z,1,14,water),'waterDays15to35':sumr(z,15,35,water),'dailyWater':[[v['day'],v['physicalBasin'],v['physicalEachBasin'],v['globalJoinedBasinWaterComponents']]for v in z],'wholeOpeningFates':f}
g=root/'r280-structure';seal(g);oldg=oldroot/'r275-structure';seal(oldg,oldhead,oldparent);pg=prior279/'r279-structure';seal(pg,'99f134ffe219d497dbefa4c72d085c162ec378ec',parent)
for p,k in [(oldg/'openings.json','oldOpeningsSha'),(oldg/'structural.json','oldStructuralSha'),(pg/'openings.json','priorOpeningsSha'),(pg/'structural.json','priorStructuralSha')]:assert dg(p.read_bytes())==lock[k]
struct=read(g/'structural.json');olds=read(oldg/'structural.json');ps=read(pg/'structural.json');assert len(struct)==144 and len(olds)==192 and len(ps)==144
s={(m['caseNumber'],m['arm']):m for m in struct};pp={(m['caseNumber'],m['arm']):m for m in ps};oo={(m['caseNumber'],m['arm']):m for m in olds};assert len(s)==144 and len(pp)==144 and len(oo)==192
bins={}
for n in (300,450):
 rows=[m for m in olds if m['arm']=='pair'and m['size']==n];assert len(rows)==24;ct={'allTwo':0,'holdoutTwo':0,'actualStrictRiskAll':0,'actualStrictRiskHoldout':0,'aliases':0}
 for p in rows:
  c=p['caseNumber'];assert s[c,'pair']==p and s[c,'remote']==pp[c,'remote']
  changed=geometry(p,pp[c,'remote'],s[c,'balanced'],oo[c,'v1']);ct['actualStrictRiskAll']+=changed;ct['actualStrictRiskHoldout']+=changed and 'holdout'in c;ct['aliases']+=not changed;ct['allTwo']+=len(s[c,'balanced']['basins'])==2;ct['holdoutTwo']+=len(s[c,'balanced']['basins'])==2 and 'holdout'in c
 assert ct['allTwo']==23 and ct['holdoutTwo']==7;bins[str(n)]=ct
m=read(g/'openings.json');old=read(oldg/'openings.json');pm=read(pg/'openings.json');op={(v['caseNumber'],v['arm']):v for v in m};po={(v['caseNumber'],v['arm']):v for v in old};priorop={(v['caseNumber'],v['arm']):v for v in pm};assert len(op)==24
prev=oldroot/'r275-summary'/'summary.json';ps=prior279/'r279-summary'/'summary.json';assert dg(prev.read_bytes())==lock['oldSummarySha']and dg(ps.read_bytes())==lock['priorSummarySha']
pa=read(prev);pr=read(ps);assert pa['source']==oldhead and pr['source']=='99f134ffe219d497dbefa4c72d085c162ec378ec'
b=root/'r280-build';seal(b);bd=(b/'binary.sha256').read_text();assert re.fullmatch('[0-9a-f]{64}\n',bd)and dg((b/'sandtable-native').read_bytes())==bd.strip()
assert (b/'observer-source').read_text().splitlines()==[oldhead,'2b0fff5d1dc7b5c5b86cb10d45d666495ac6c8b1'];assert re.search(r'test result: ok\. [1-9][0-9]* passed; 0 failed',(b/'guard.log').read_text())
results=[];calibration=False;actualNew=0
for c in cases:
 p=po[c,'pair'];remote=priorop[c,'remote'];rim=priorop[c,'rim'];m=op[c,'balanced'];assert p==op[c,'pair']and remote==op[c,'remote'];changed=geometry(p,remote,m,po[c,'v1'])
 q=oldroot/('r275-'+c);seal(q,oldhead,oldparent);past=prior279/('r279-'+c);seal(past,'99f134ffe219d497dbefa4c72d085c162ec378ec',parent)
 z={};tra={};parsed={}
 for a,v,f in [('pair',p,q/'pair.log'),('remote',remote,past/'remote.log'),('rim',rim,past/'rim.log')]:
  by=f.read_bytes();l=lock['cases'][c][a];assert dg(by)==l['fileSha'];parsed[a]=parse(by.decode(),c,a,v);o,dd,ff,e,res=parsed[a];assert o['initialState']==l['initial'] and canon(dd)==l['daysDigest']and canon({'openingPlants':ff})==l['fatesDigest']and canon(e)==l['endDigest']and canon(res)==l['residualDigest'];z[a]=dd;tra[a]=trajectory(dd,ff,o['start'])
 if changed:
  d=root/('r280-'+c);seal(d);assert (d/'binary.sha256').read_text()==bd;tx=(d/'balanced.log').read_text();o,dd,ff,e,res=parse(tx,c,'balanced',m);assert o['fundedSeeds']==parsed['remote'][0]['fundedSeeds']and o['start']==parsed['remote'][0]['start'];z['balanced']=dd;tra['balanced']=trajectory(dd,ff,o['start']);actualNew+=1
  if c=='300-s1':
   tx=(d/'remote.log').read_text();cr=parse(tx,c,'remote',remote);assert cr==parsed['remote'] and raw(tx,'WET_BANK_NATIVE_DAY')==raw((past/'remote.log').read_text(),'WET_BANK_NATIVE_DAY');calibration=True
 else:
  assert c=='450-t1' and m['allocation']['alias']=='remote';z['balanced']=z['remote'];tra['balanced']=tra['remote']
 new=z['balanced'];oldr=next(v for v in pa['cases']if v['case']==c);prr=next(v for v in pr['cases']if v['case']==c)
 assert oldr['arms']['pair']['dailyLiteralWater']==tra['pair']['dailyWater']
 for a in ('remote','rim'):assert prr['arms'][a]['dailyWater']==tra[a]['dailyWater']
 mins=[]
 for k,v in enumerate(m['basins']):
  pe=[i for i in range(1,15)if new[i]['physicalEachBasin'][k][0]*10<v['area']];pl=[i for i in (21,28,35)if new[i]['physicalEachBasin'][k][0]*20<v['area']]
  mins.append({'initial':v['area'],'D1':new[1]['physicalEachBasin'][k][0],'D35':new[35]['physicalEachBasin'][k][0],'days1to14':sum(v['physicalEachBasin'][k][0]for v in new[1:15]),'days15to35':sum(v['physicalEachBasin'][k][0]for v in new[15:36]),'lowEarly':pe,'lowLate':pl})
 joined=[v['day']for v in new if v['globalJoinedBasinWaterComponents']>0];ownpass=not joined and not any(q['lowEarly']or q['lowLate'] for q in mins);safe=ownpass
 for field in ('waterDays1to14','waterDays15to35'):
  safe=safe and all(tra['balanced'][field]*10>=tra[a][field]*9 for a in ('pair','remote','rim'))and all(tra['balanced'][field]*10>=oldr[field][a]*9 for a in ('equal','bed'))
 regs={a:safety(z[a],new)for a in ('pair','remote','rim')}
 for a in regs:
  oldf,nowf=tra[a]['D12Fates'],tra['balanced']['D12Fates'];x,y=oldf.get('Alive',0),nowf.get('Alive',0);u,v=oldf.get('Detached',0),nowf.get('Detached',0)
  if loss(x,y,3,20):regs[a].append(['D12 actual whole original alive',x,y])
  if v-u>=3 and(u==0 or (v-u)*100>u*20):regs[a].append(['D12 actual whole original Detached excess',u,v])
 small=min(range(2),key=lambda j:p['basins'][j]['area']);fo=oldr['individualPoolRetention'][small]
 # Different basin shapes and sometimes locations; this is a same-terrain dual-water success, not recovery of the same literal basin.
 newDual=changed and bool(fo['lowEarly']or fo['lowLate']) and ownpass
 producer=changed and(tra['balanced']['D12Root']>=max(tra[a]['D12Root']for a in ('pair','rim','remote'))+2 or tra['balanced']['G2Edible7']>max(tra[a]['G2Edible7']for a in ('pair','rim','remote')))
 results.append({'case':c,'size':p['size'],'actualChangedGeometry':changed,'alias':m['allocation']['alias'],'actualOldRisk':m['allocation']['oldRisk'],'newRisk':m['allocation']['newRisk'],'initialLiquid':{a:v['stock']['liquid']for a,v in [('pair',p),('remote',remote),('rim',rim),('balanced',m)]},'actualOldSmallerFailed':bool(fo['lowEarly']or fo['lowLate']),'newOwnTwoPoolFloorsPass':ownpass,'newSameTerrainPersistentDual':newDual,'totalHydrologyPass':safe,'newActualBasins':m['basins'],'actualGlobalJoinDays':joined,'newPoolFloors':mins,'relatedRegressions':regs,'producerGainVsAll':producer,'arms':tra})
assert calibration and actualNew==7 and len(results)==8
positive=[r['case']for r in results if r['newSameTerrainPersistentDual']];scope={str(n):any(r['size']==n and r['producerGainVsAll']for r in results)for n in (300,450)}
admit=all(r['totalHydrologyPass']and all(not x for x in r['relatedRegressions'].values())for r in results)and len(positive)>=3 and all(scope.values())
report={'source':os.environ['GITHUB_SHA'],'priorActualR275':51585879955,'priorActualR279':51602884011,'exactActualRemoteFull42Calibration':True,'newActualWorlds':actualNew,'archivedActualAliasCases':['450-t1'],'allOldComparatorsReused':True,'structural':bins,'newPersistentDualOldFailedTerrainCases':positive,'producerTargets':scope,'candidateScopeAdmission':admit,'releaseCandidate':False,'cases':results}
(out/'summary.json').write_text(json.dumps(report,indent=2,sort_keys=True)+'\n');print('Actual balanced new persistent dual terrains',positive,'strict candidate admission',admit,'real new worlds',actualNew)
