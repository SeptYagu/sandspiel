from pathlib import Path
from hashlib import sha256
from collections import defaultdict
import json,os,re,sys
root,out,priorroot,originalroot=map(Path,sys.argv[1:]);parent='c0a9989bf46a017ad2b7622f29aab4996f78e347';engine='f4988b72eff444076e6930b6861575f9dd451ba1';geometryHead='326df29b7d928cf8f56c1f295dcae7b946d0d026';oldparent='823754cd5ba6b3e8a19c540dee8305d1aacd6559';oldhead='bf8bb85691834446a3b2901170b8584fb32e9248';aliashead='99f134ffe219d497dbefa4c72d085c162ec378ec'
dg=lambda b:sha256(b).hexdigest();read=lambda p:json.loads(p.read_bytes());canon=lambda v:dg(json.dumps(v,sort_keys=True,separators=(',',':')).encode())
lock=read(Path(__file__).with_name('old-lock.json'));cases=('300-s1','300-s2','450-s1','450-s2','300-t1','300-t2','450-t1','450-t2');assert set(lock['priorNativeFiles'])==set(cases)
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
def trajectory(z,f,start):
 endpoints=defaultdict(int)
 for q in f:
  if q['born']<=start+4*9600:
   k=q['finish'][1]if q['finish']and q['finish'][0]<=start+12*9600 else 'Alive';endpoints[k]+=1
 return {'D4Germs':z[4]['openingDay4CohortTotal'],'D12Fates':dict(endpoints),'D12Root':z[12]['day4CohortActuallyRooted'],'D12Edible':z[12]['day4CohortRootedEdible'],'D35TrueSeed':z[35]['actualOpeningGrassDaughterSeeds'],'G2Rooted7':z[42]['trueGrassG2RootedAge7'],'G2Edible7':z[42]['trueGrassG2Age7'],'lateFood':sumr(z,15,35,lambda v:v['rootedFood'][1]),'lateMiteMeals':meals(z,14,35,range(5)),'actualTypedLateMeals':[z[35]['meals'][i]-z[14]['meals'][i]for i in range(6)],'waterDays1to14':sumr(z,1,14,water),'waterDays15to35':sumr(z,15,35,water),'dailyWater':[[v['day'],v['physicalBasin'],v['physicalEachBasin'],v['globalJoinedBasinWaterComponents']]for v in z],'wholeOpeningFates':f,'lateWaterPhaseDays':[sumr(z,15,35,lambda q:q['waterPhases'][i])for i in range(8)],'lateMiteCountDays':sumr(z,15,35,lambda q:q['liveGuild'][3]),'actualNaturalArrivalsD35':z[35]['natural'],'earlyPredatorMeals':z[14]['meals'][5]}
g=root/'r284-structure';seal(g);og=originalroot/'r283-structure';seal(og,geometryHead,engine)
for f in ('openings.json','structural.json'):
 assert dg((og/f).read_bytes())==lock['originalGeometryFiles'][f] and dg((g/f).read_bytes())==lock['expectedCandidateFiles'][f]
priorhead=lock['priorNativeHead'];assert priorhead=='ab7257bbeb7827b23153b238960a250276217b50'
ps=priorroot/'r283b-summary'/'summary.json';assert dg(ps.read_bytes())==lock['priorSummarySha'];hist=read(ps);assert hist['source']==priorhead and hist['repeatedActualBalancedCalibration']
op={(m['caseNumber'],m['arm']):m for m in read(g/'openings.json')};oldop={(m['caseNumber'],m['arm']):m for m in read(og/'openings.json')};assert len(op)==16 and len(oldop)==16
allrows=[m for f in ('structural.json','openings.json')for m in read(g/f)if m['arm']=='seedbed4'];assert len(allrows)==56
for m in allrows:assert m['allocation']['targetWater']==4
b=root/'r284-build';seal(b);bd=(b/'binary.sha256').read_text();assert re.fullmatch('[0-9a-f]{64}\n',bd)and dg((b/'sandtable-native').read_bytes())==bd.strip()
assert (b/'observer-source').read_text().splitlines()==['530599c5f1f8c5e317934fd921fcbd3fbe411a9e','2b0fff5d1dc7b5c5b86cb10d45d666495ac6c8b1',engine];assert re.search(r'test result: ok\. [1-9][0-9]* passed; 0 failed',(b/'guard.log').read_text());assert (b/'rustc.txt').read_text().strip()=='rustc 1.100.1 (20ddd0171 2026-11-25)' and dg((b/'Cargo.lock').read_bytes())=='d9da96469540b2ca4a8849c567ef226e497addfd6c091976cdddef195b525dff'
def deltas(x,y):
 d={k:y[k]-x[k] for k in ('D4Germs','D12Root','D12Edible','D35TrueSeed','G2Rooted7','G2Edible7','lateFood','lateMiteMeals','waterDays1to14','waterDays15to35')}
 d['D12Fates']={k:y['D12Fates'].get(k,0)-x['D12Fates'].get(k,0)for k in set(x['D12Fates'])|set(y['D12Fates'])};d['actualTypedLateMeals']=[b-a for a,b in zip(x['actualTypedLateMeals'],y['actualTypedLateMeals'])];return d
def floors(z,meta):
 rows=[]
 for k,v in enumerate(meta['basins']):
  pe=[i for i in range(1,15)if z[i]['physicalEachBasin'][k][0]*10<v['area']];pl=[i for i in (21,28,35)if z[i]['physicalEachBasin'][k][0]*20<v['area']]
  rows.append({'initial':v['area'],'D1':z[1]['physicalEachBasin'][k][0],'D35':z[35]['physicalEachBasin'][k][0],'days1to14':sum(v['physicalEachBasin'][k][0]for v in z[1:15]),'days15to35':sum(v['physicalEachBasin'][k][0]for v in z[15:36]),'lowEarly':pe,'lowLate':pl})
 joined=[v['day']for v in z if v['globalJoinedBasinWaterComponents']>0];return {'pools':rows,'joined':joined,'bothStrictOwnFloors':not joined and not any(q['lowEarly']or q['lowLate']for q in rows)}
results=[];calibration=False
for c in cases:
 original=oldop[c,'balanced'];prior=oldop[c,'seedbed'];m=op[c,'seedbed4'];assert prior==op[c,'seedbed'] and m['stock']==prior['stock']==original['stock'];assert all(m[k]==original[k]for k in ('caseNumber','size','seed','season','start','fresh','rngSeed','temperature','basins','frozenBasins','frozenBasin','lakeColumns','initialConnected','initialDepth'))
 a=m['allocation'];assert a['sourceBalanced']==original['cells'] and a['priorSeedbed']==prior['cells'] and a['targetWater']==4 and m['cells']!=original['cells'] and m['cells']!=prior['cells'];dosing=a['waterTransferred'];assert dosing==original['stock']['grass'] and prior['allocation']['waterTransferred']==2*dosing and len(a['seedbedReceipts'])==dosing
 assert sum(q[1]-q[2]for q in a['donorReceipts'])==sum(q[2]-q[1]for q in a['seedbedReceipts'])==dosing and len({q[0]for q in a['donorReceipts']+a['seedbedReceipts']})==len(a['donorReceipts']+a['seedbedReceipts']);assert all(q[3]<=q[2]<q[1]<=6 for q in a['donorReceipts']) and all(q[1:]==[3,4]for q in a['seedbedReceipts'])
 assert [{k:v for k,v in q.items()if k!='water'}for q in m['list']]==[{k:v for k,v in q.items()if k!='water'}for q in original['list']]
 q=priorroot/('r283b-'+c);seal(q,priorhead,parent);rawOld=(q/'seedbed.log').read_bytes();assert dg(rawOld)==lock['priorNativeFiles'][c]['seedbed'];o,od,of,oe,orr=parse(rawOld.decode(),c,'seedbed',prior)
 h=next(v for v in hist['cases']if v['case']==c);base=h['priorExactBalanced'];old5=trajectory(od,of,o['start']);assert all(old5[k]==v for k,v in h['candidate'].items())
 d=root/('r284-'+c);seal(d);assert(d/'binary.sha256').read_text()==bd;tx=(d/'seedbed4.log').read_text();n,nd,nf,ne,nrr=parse(tx,c,'seedbed4',m);assert n['fundedSeeds']==o['fundedSeeds']and n['nativeBudget']==o['nativeBudget']and n['start']==o['start']
 if c=='300-s1':
  ctrl=(d/'seedbed.log').read_text();assert parse(ctrl,c,'seedbed',prior)==(o,od,of,oe,orr) and raw(ctrl,'WET_BANK_NATIVE_DAY')==raw(rawOld.decode(),'WET_BANK_NATIVE_DAY');calibration=True
 cand=trajectory(nd,nf,n['start']);pdelta=[b-a for a,b in zip(old5['lateWaterPhaseDays'],cand['lateWaterPhaseDays'])];assert sum(pdelta)==0
 results.append({'case':c,'actualSameGeometryAndBudget':True,'dose':a,'originalBalanced':base,'previousW5':old5,'candidateW4':cand,'deltaFromBalanced':deltas(base,cand),'deltaFromW5':deltas(old5,cand),'actualLateWaterPhaseDeltaFromW5':pdelta,'actualPriorW5WaterFloors':floors(od,prior),'actualCandidateWaterFloors':floors(nd,m),'actualPriorBalancedWaterFloors':h['actualPriorWaterFloors'],'actualRelatedComparisonsForReview':safety(od,nd)})
assert calibration and len(results)==8 and sum(r['dose']['waterTransferred']for r in results)==275
report={'source':os.environ['GITHUB_SHA'],'realEngineSource':engine,'originalGeometryHead':geometryHead,'priorW5NativeHead':priorhead,'priorW5Run':51642863103,'newActualWorlds':8,'actualW5ControlCalibration':calibration,'target4ActualDose':275,'target5PreviousDose':550,'defaultGameNotAltered':True,'releaseCandidate':False,'cases':results}
(out/'summary.json').write_text(json.dumps(report,indent=2,sort_keys=True)+'\n');print('Actual W4 compared with exact previous W5 and balanced',[(r['case'],r['dose']['waterTransferred'],r['originalBalanced']['D12Root'],r['previousW5']['D12Root'],r['candidateW4']['D12Root'],r['previousW5']['lateFood'],r['candidateW4']['lateFood'],r['previousW5']['lateMiteMeals'],r['candidateW4']['lateMiteMeals'])for r in results])
