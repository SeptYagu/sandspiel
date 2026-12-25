"""Independent actual capacity and seed-priority outcomes vs six immutable R300 controls."""
from pathlib import Path
import json,hashlib,sys,os,collections
D=9600;P=Path(__file__).resolve().parent;ORIG='c6d7e70904c6857d60147c0bc3341e5d424c88f1';BEFORE='b9deb65e30afc3c82445b08211e0d24ac56e698c';SOURCE=os.environ['GITHUB_SHA']
oldscript=P.parent/'paid-quarter-current-root-r300'/'compare.py';sys.path.insert(0,str(oldscript.parent));ctx={'__file__':str(oldscript)};s=oldscript.read_text();exec(compile(s[:s.index('case=sys.argv[1]')],str(oldscript),'exec'),ctx)
read=lambda p:json.loads(p.read_bytes());seal=ctx['seal'];L=read(P/'prior-lock.json')
def canon(q):return json.loads(json.dumps(q))
def metrics(v):return ctx['audit'](v,'hydration')
def quarter(v):return canon(ctx['pay'](v))
def appetite(v,mode):
 q=v['r301'];assert q['mode']==({'capacity':1,'priority':2}[mode])
 actual=q['actualCompletedOrdinaryMealEnergyWaterMineralByFood'];assert len(actual)==29
 # Verify ordinary actual completed meal counters against the independent original observer.
 assert [actual[i][0]for i in (11,19,18,28,25)]==v['days'][-1]['typedMeals'][:5]
 assert all(len(x)==6 and x[1]==x[2]+x[3] and min(x)>=0 for x in actual)
 deferrals=q['actualCapacityCandidateDeferralsByFood'];overflow=q['potentialOverflowNotSavedEnergyByFood'];samples=q['distinctFirstCapacityExamplesCapped1024'];p=q['actualPaidPriority'];assert len(deferrals)==len(overflow)==29 and len(samples)<=1024
 assert all(b>=a>=0 for a,b in zip(deferrals,overflow))
 assert (not p and q['priorityOpportunities']==0)if mode=='capacity'else(not any(deferrals)and not samples and not any(overflow))
 s0=v['days'][0]['tick'];s1=v['days'][-1]['tick'];keys=set()
 for r in samples:
  assert s0<=r['tick']<=s1;key=(r['mite'],r['target']);assert key not in keys;keys.add(key)
  a,b=r['beforeMite'],r['actualTarget'];assert a['species']=='Mite' and a['ra']<=79
  partial=b['species']in('Plant','TreeLeaf')and b['ra']>=46;nominal=24 if partial else 30
  assert r['partial']==partial and r['actualFullMealEnergy']==nominal and r['overflowIfEatenNow']==a['ra']+nominal-100>0
  assert r['needWater'] is False and r['needMineral']is False
  assert not(a['rb']&15<2 and b['rb']&15>0) and not(a['rb']>>4==0 and (not partial or b['rb']>>4>0))
 assert len(samples)<=sum(deferrals);assert not any(deferrals)or samples
 directmoms={r[0]:r for r in v['originalParents']};G={r[0]:r for r in v['realGerminatedDirectChildren']};I={r[0]:r for r in v['newRealDirectSeeds']};qraw=v['r300']['detail'];bites={x[1]:x for x in qraw['bites']};already=set();returned=collections.Counter();roots=set();firstdayprotected=set();root7=set();edible7=set()
 for r in p:
  t=r['tick'];a,b=r['beforeMite'],r['afterMite'];root=r['sameRoot'];seed=r['actualConsumedSeedRecord'];plant=r['actualProtectedRootRecord']
  assert s0<=t<=s1 and a['species']==b['species']=='Mite' and root['species']=='Plant' and plant['species']=='Plant' and plant['birth']<=t and (plant['finish']is None or plant['finish'][0]>=t)
  assert r['grain'] not in already;already.add(r['grain']);roots.add(r['plant']);assert seed['species']=='Seed' and seed['finish']==[t,'Eaten']
  assert r['source']!=r['root'] and r['sameAgeStamp']>0
  returned[r['kind']]+=1
  if r['kind']=='quarter':
   assert (r['grainCoarse']//450-r['source']//450)**2+(r['grainCoarse']%450-r['source']%450)**2==1
   assert 73<=a['ra']<=79 and b['ra']==a['ra']+7 and b['rb']>>4==a['rb']>>4
   got=r['actualWaterIntoMite'];assert b['rb']&15==(a['rb']&15)+got and 0<=got<=r['trueGrainWater']
   assert r['afterHuskQW']==[r['priorHuskQW'][0]+1,r['priorHuskQW'][1]+r['trueGrainWater']-got]
   e=bites[r['grain']];assert e[:5]==[t,r['grain'],seed['parent'],r['grainCoarse'],r['source']]and e[5:9]==[a['ra'],b['ra'],a['rb'],b['rb']]
  else:
   assert r['kind']in('parkedWhole','visibleWhole');assert r['grainCoarse']!=r['root']
   assert max(abs(r['grainCoarse']//450-r['source']//450),abs(r['grainCoarse']%450-r['source']%450))==1
   assert b['ra']==min(100,a['ra']+30)
   c=r['actualWholeSeedBefore'];assert c['species']=='Seed'
   assert r['actualWaterIntoMite']==min(c['rb']&15,6-(a['rb']&15)) and r['actualMineralIntoMite']==min((c['rb']>>4)+1,14-(a['rb']>>4))
   assert b['rb']==((a['rb']>>4)+r['actualMineralIntoMite'])*16+(a['rb']&15)+r['actualWaterIntoMite']
  if r['plant']in G:
   g=G[r['plant']];assert g[2]==plant['birth'] and g[3]==plant['finish']
   if t-g[2]<D:firstdayprotected.add(r['plant'])
   if t-g[2]<7*D and g[4]and g[4][0]:root7.add(r['plant'])
   if t-g[2]<7*D and g[4]and g[4][1]:edible7.add(r['plant'])
  if r['plant']in directmoms:assert directmoms[r['plant']][2]==plant['birth'] and directmoms[r['plant']][3]==plant['finish']
 assert len(p)<=q['priorityOpportunities']
 first=(samples[0]if samples else None)if mode=='capacity'else(p[0]if p else None)
 return {'actualCompletedFoodCountAndNominalDeliveredOverflowWaterMineral':actual,'actualRealMealCount':sum(x[0]for x in actual),'actualNominalEnergy':sum(x[1]for x in actual),'actualDeliveredEnergy':sum(x[2]for x in actual),'actualOverflowEnergyDiscarded':sum(x[3]for x in actual),'actualWaterRetrieved':sum(x[4]for x in actual),'actualMineralRetrieved':sum(x[5]for x in actual),'actualCapacityCandidateDeferrals':sum(deferrals),'potentialOverflowAvoidedOpportunityNotActualSavings':sum(overflow),'capacityFirstExamples':len(samples),'actualPriorityOpportunities':q['priorityOpportunities'],'actualPriorityMeals':len(p),'priorityRealFoodTypes':dict(returned),'distinctProtectedRoots':len(roots),'actualDirectG1ProtectedBeforeOwnDay1':len(firstdayprotected),'actualDirectG1ProtectedAndOwn7Rooted':len(root7),'actualDirectG1ProtectedAndOwn7Edible':len(edible7),'firstActualChangedMeal':first}
key=sys.argv[1]
if key=='summary':
 A,B=map(Path,sys.argv[2:]);rows=[];binary=None
 for mode in ['capacity','priority']:
  for k in L:
   d=A/('r301-field-'+mode+'-'+k);seal(d);r=read(d/'result.json');v=read(d/'native.json');assert(r['source'],r['mode'],r['key'])==(SOURCE,mode,k)
   assert r['candidate']==metrics(v) and r['actualQuarter']==quarter(v)and r['actualAppetite']==appetite(v,mode)
   sig=(d/'binary.sha256').read_bytes();binary=sig if binary is None else binary;assert sig==binary
   rows.append(r)
 (B/'summary.json').write_text(json.dumps({'source':SOURCE,'originalR300':ORIG,'actualNewNativeFields':12,'oldNativeFieldsNotRepeated':6,'modes':['capacity','priority'],'oneActualNativeBinarySHA':binary.decode().strip(),'normalAgeTrueResources':True,'noDeployment':True,'results':rows},indent=2,sort_keys=True)+'\n');sys.exit()
mode=sys.argv[2];A,B=map(Path,sys.argv[3:]);l=L[key];assert seal(A)==l['members'];assert (A/'source').read_text().splitlines()==l['sourceLines']==[ORIG,BEFORE];assert (A/'opening.json').read_bytes()==(B/'opening.json').read_bytes()
if key.startswith('external-'):assert (A/'geometry-screen.json').read_bytes()==(B/'geometry-screen.json').read_bytes()
o=read(A/'native.json');old=read(A/'result.json');v=read(B/'native.json');assert old['source']==ORIG and old['key']==key and old['candidate']==metrics(o)and old['actualQuarter']==quarter(o)
new=metrics(v);q=quarter(v);a=appetite(v,mode)
for tag in ('opening','budget','identicalBrushPlacementSHA'):assert o[tag]==v[tag]
assert o['days'][0]==v['days'][0] and [x[:2]for x in o['initialSeeds']]==[x[:2]for x in v['initialSeeds']]
first=a['firstActualChangedMeal'];t=first['tick']if first else v['days'][-1]['tick']+1
before=sum(x['tick']<t for x in o['days']);assert v['days'][:before]==o['days'][:before] and v['r300']['days'][:before]==o['r300']['days'][:before]
if not first:
 newraw=dict(v);newraw.pop('r301');assert newraw==o
out={'source':SOURCE,'mode':mode,'key':key,'previousR300':old['candidate'],'previousR300ActualQuarter':old['actualQuarter'],'candidate':new,'actualQuarter':q,'actualAppetite':a,'beforeFirstActualMealChangeCompleteDayPrefix':before,'trueDirectSeedMeets1000':new['actualDirectSeeds']>=1000,'actualNoChangeWhenNoIntervention':first is None,'noDeployment':True}
(B/'result.json').write_text(json.dumps(out,indent=2,sort_keys=True)+'\n')
