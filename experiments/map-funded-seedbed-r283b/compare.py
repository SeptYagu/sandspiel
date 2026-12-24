"""Actual finite seedbed water on exact prior physical balanced terrain; independent of the root source-only check."""
from pathlib import Path
from hashlib import sha256
from collections import defaultdict
import json,os,re,sys
root,out,oldroot,aliasroot,originalroot=map(Path,sys.argv[1:]);parent='c0a9989bf46a017ad2b7622f29aab4996f78e347';engine='f4988b72eff444076e6930b6861575f9dd451ba1';geometryHead='326df29b7d928cf8f56c1f295dcae7b946d0d026';oldparent='823754cd5ba6b3e8a19c540dee8305d1aacd6559';oldhead='bf8bb85691834446a3b2901170b8584fb32e9248';aliashead='99f134ffe219d497dbefa4c72d085c162ec378ec'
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
def trajectory(z,f,start):
 endpoints=defaultdict(int)
 for q in f:
  if q['born']<=start+4*9600:
   k=q['finish'][1]if q['finish']and q['finish'][0]<=start+12*9600 else 'Alive';endpoints[k]+=1
 return {'D4Germs':z[4]['openingDay4CohortTotal'],'D12Fates':dict(endpoints),'D12Root':z[12]['day4CohortActuallyRooted'],'D12Edible':z[12]['day4CohortRootedEdible'],'D35TrueSeed':z[35]['actualOpeningGrassDaughterSeeds'],'G2Rooted7':z[42]['trueGrassG2RootedAge7'],'G2Edible7':z[42]['trueGrassG2Age7'],'lateFood':sumr(z,15,35,lambda v:v['rootedFood'][1]),'lateMiteMeals':meals(z,14,35,range(5)),'actualTypedLateMeals':[z[35]['meals'][i]-z[14]['meals'][i]for i in range(6)],'waterDays1to14':sumr(z,1,14,water),'waterDays15to35':sumr(z,15,35,water),'dailyWater':[[v['day'],v['physicalBasin'],v['physicalEachBasin'],v['globalJoinedBasinWaterComponents']]for v in z],'wholeOpeningFates':f}
g=originalroot/'r283-structure';seal(g,geometryHead,engine);og=oldroot/'r280-structure';seal(og,oldhead,oldparent)
for f,k in [('openings.json','oldOpeningsSha'),('structural.json','oldStructuralSha')]:
 assert dg((og/f).read_bytes())==lock[k]and dg((g/f).read_bytes())==lock['expectedCandidateFiles'][f]
oldsum=oldroot/'r280-summary'/'summary.json';assert dg(oldsum.read_bytes())==lock['oldSummarySha'];historical=read(oldsum);assert historical['source']==oldhead
op={(v['caseNumber'],v['arm']):v for v in read(g/'openings.json')};oldop={(v['caseNumber'],v['arm']):v for v in read(og/'openings.json')};assert len(op)==16 and len(oldop)==24
allrows=[m for f in ('structural.json','openings.json')for m in read(g/f)if m['arm']=='seedbed'];assert len(allrows)==56
changed=[m for m in allrows if m['allocation']['waterTransferred']>0];assert len(changed)==54 and sum(m['allocation']['waterTransferred']for m in allrows)==3043
assert sum(all(q['water']>=5 for q in m['list'])for m in changed)==45
b=root/'r283b-build';seal(b);bd=(b/'binary.sha256').read_text();assert re.fullmatch('[0-9a-f]{64}\n',bd)and dg((b/'sandtable-native').read_bytes())==bd.strip()
assert (b/'observer-source').read_text().splitlines()==['530599c5f1f8c5e317934fd921fcbd3fbe411a9e','2b0fff5d1dc7b5c5b86cb10d45d666495ac6c8b1',engine];assert re.search(r'test result: ok\. [1-9][0-9]* passed; 0 failed',(b/'guard.log').read_text())
results=[];calibration=False
def deltas(x,y):
 d={k:y[k]-x[k] for k in ('D4Germs','D12Root','D12Edible','D35TrueSeed','G2Rooted7','G2Edible7','lateFood','lateMiteMeals','waterDays1to14','waterDays15to35')}
 d['D12Fates']={k:y['D12Fates'].get(k,0)-x['D12Fates'].get(k,0)for k in set(x['D12Fates'])|set(y['D12Fates'])};d['actualTypedLateMeals']=[b-a for a,b in zip(x['actualTypedLateMeals'],y['actualTypedLateMeals'])];return d
def floors(z,meta):
 rows=[]
 for k,v in enumerate(meta['basins']):
  pe=[i for i in range(1,15)if z[i]['physicalEachBasin'][k][0]*10<v['area']];pl=[i for i in (21,28,35)if z[i]['physicalEachBasin'][k][0]*20<v['area']]
  rows.append({'initial':v['area'],'D1':z[1]['physicalEachBasin'][k][0],'D35':z[35]['physicalEachBasin'][k][0],'days1to14':sum(v['physicalEachBasin'][k][0]for v in z[1:15]),'days15to35':sum(v['physicalEachBasin'][k][0]for v in z[15:36]),'lowEarly':pe,'lowLate':pl})
 joined=[v['day']for v in z if v['globalJoinedBasinWaterComponents']>0];return {'pools':rows,'joined':joined,'bothStrictOwnFloors':not joined and not any(q['lowEarly']or q['lowLate']for q in rows)}
for c in cases:
 original=oldop[c,'balanced'];oldrun=lock['cases'][c];priorarm=oldrun['arm'];refmeta=oldop[c,priorarm];m=op[c,'seedbed']
 assert original==op[c,'balanced'];assert m['stock']==original['stock'];assert all(m[k]==original[k]for k in ('caseNumber','size','seed','season','start','fresh','rngSeed','temperature','basins','frozenBasins','frozenBasin','lakeColumns','initialConnected','initialDepth'))
 assert m['cells']!=original['cells'] and m['allocation']['sourceBalanced']==original['cells'];alloc=m['allocation'];dosing=alloc['waterTransferred']
 assert dosing==2*original['stock']['grass'] and len(alloc['seedbedReceipts'])==original['stock']['grass']
 assert sum(q[1]-q[2]for q in alloc['donorReceipts'])==sum(q[2]-q[1]for q in alloc['seedbedReceipts'])==dosing
 assert len({q[0]for q in alloc['donorReceipts']+alloc['seedbedReceipts']})==len(alloc['donorReceipts'])+len(alloc['seedbedReceipts'])
 assert all(q[3]<=q[2]<q[1]<=6 for q in alloc['donorReceipts']) and all(q[1:]==[3,5]for q in alloc['seedbedReceipts'])
 assert [{k:v for k,v in x.items()if k!='water'}for x in m['list']]==[{k:v for k,v in x.items()if k!='water'}for x in original['list']]
 if oldrun['stage']=='r280':q=oldroot/('r280-'+c);seal(q,oldhead,oldparent)
 else:assert c=='450-t1'and priorarm=='remote';q=aliasroot/'r279-450-t1';seal(q,aliashead,oldparent)
 rawold=(q/(priorarm+'.log')).read_bytes();assert dg(rawold)==oldrun['fileSha']
 old= parse(rawold.decode(),c,priorarm,refmeta);o,od,of,oe,orr=old
 hist=next(x for x in historical['cases']if x['case']==c);base=trajectory(od,of,o['start']);assert base==hist['arms']['balanced']
 d=root/('r283b-'+c);seal(d);assert (d/'binary.sha256').read_text()==bd
 tx=(d/'seedbed.log').read_text();n,nd,nf,ne,nrr=parse(tx,c,'seedbed',m);assert n['fundedSeeds']==o['fundedSeeds']and n['nativeBudget']==o['nativeBudget']and n['start']==o['start']
 if c=='300-s1':
  ctrl=(d/'balanced.log').read_text();assert parse(ctrl,c,'balanced',original)==old and raw(ctrl,'WET_BANK_NATIVE_DAY')==raw(rawold.decode(),'WET_BANK_NATIVE_DAY');calibration=True
 current=trajectory(nd,nf,n['start']);oldfloor=floors(od,refmeta);curfloor=floors(nd,m)
 refs={a:deltas(x,current)for a,x in hist['arms'].items()};regs=safety(od,nd)
 if loss(base['D12Fates'].get('Alive',0),current['D12Fates'].get('Alive',0),3,20):regs.append(['D12 whole true Alive',base['D12Fates'].get('Alive',0),current['D12Fates'].get('Alive',0)])
 results.append({'case':c,'size':m['size'],'actualSameGeometry':True,'actualEqualTotalWaterMineralsAndSeedIdentities':True,'waterAllocation':alloc,'priorExactBalanced':base,'candidate':current,'originalR280AllComparatorArms':hist['arms'],'deltasFromAllOriginalComparators':refs,'actualPriorWaterFloors':oldfloor,'actualCandidateWaterFloors':curfloor,'explicitRelatedComparisonsForReview':regs})
assert calibration and len(results)==8 and sum(r['waterAllocation']['waterTransferred']for r in results)==550
report={'source':os.environ['GITHUB_SHA'],'realEngineSource':engine,'originalGeometrySource':geometryHead,'originalGeometryRun':51632705538,'originalGeometryArtifact':17786942095,'historicalCompiler':'rustc 1.100.1 (20ddd0171 2026-11-25)','priorR280Run':51606094667,'priorR279AliasRun':51602884011,'newActualWorlds':8,'repeatedActualBalancedCalibration':calibration,'sourceRetentionSeparate':True,'defaultGameNotAltered':True,'releaseCandidate':False,'cases':results}
(out/'summary.json').write_text(json.dumps(report,indent=2,sort_keys=True)+'\n')
print('Same terrain real seedbed water vs original living outcome',[(r['case'],r['waterAllocation']['waterTransferred'],r['priorExactBalanced']['D12Root'],r['candidate']['D12Root'],r['priorExactBalanced']['lateFood'],r['candidate']['lateFood'],r['priorExactBalanced']['lateMiteMeals'],r['candidate']['lateMiteMeals'],r['actualPriorWaterFloors']['bothStrictOwnFloors'],r['actualCandidateWaterFloors']['bothStrictOwnFloors'])for r in results])
