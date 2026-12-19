from pathlib import Path
from collections import defaultdict,Counter
import json, shutil,gzip,hashlib
proof=Path('proof')
ref=proof/'control'
cols=["tick","id","off","index","tag","temp","preE","preW","preN","width","height","phase","generous","stage","suitable","active","contactWood","contactLitter","rawLitter","ring2Ed","ring2Raw","nCard","waterSrc","postW","woodElig","woodRoll","woodAt","woodGain","colonizeAt","litElig","litRoll","litAt","litGain","extendAt","maintenance","maintenancePaid","finalE","finalW","finalN","transpired"]
firsts=['firstLocal','firstActiveFood','firstWoodMeal','firstLitMeal','firstGain','firstRingWithoutContact']
for h in ['mixed','forest']:
 a=(proof/f'fungi-{h}.jsonl').read_bytes();b=(ref/f'fungi-{h}.jsonl').read_bytes();assert a==b
 founders={(int(i['noExpiry']),i['id']):i for i in map(json.loads,a.splitlines())};assert len(founders)==8
 for off in ['false','true']:
  for tick in range(0,76801,1200):
   for name in [f'raw-{h}-{off}-{tick:06d}.bin',f'id-{h}-{off}-{tick:06d}.json']:
    A=(proof/name).read_bytes();B=(ref/name).read_bytes()
    assert A==B,(h,off,tick,name,len(A),len(B),next((i for i,(a,b) in enumerate(zip(A,B)) if a!=b),None))
 summary={};meta={};places=defaultdict(set)
 p=proof/f'fungi-{h}.jsonl.trace'
 last=None
 for line in p.open():
  v=json.loads(line);assert len(v)==len(cols);d=dict(zip(cols,v)); key=(d['off'],d['id']);assert key in founders
  idx=d['index'];places[key].add(idx)
  if key not in summary:summary[key]=Counter();meta[key]={f:None for f in firsts}
  c=summary[key];m=meta[key];tag=d['tag'];c['dispatch']+=1;c[['skipFresh','hazard','age','metabolism'][tag]]+=1
  def first(k):
   m['last'+k[5:]]={'tick':d['tick'],'index':idx,'initialEnergy':d['preE'],'water':d['preW'],'degrees':d['temp']}
   if m[k] is None:m[k]=m['last'+k[5:]]
  if tag!=3:continue
  adj=(d['contactWood']>0 or d['contactLitter']>0);active=d['active']==1;ring=d['ring2Ed']>0
  if adj:c['startLocal']+=1;first('firstLocal')
  elif ring:c['onlyRing2']+=1;first('firstRingWithoutContact')
  else:c['neitherLocalNorRing2']+=1
  if not adj and d['rawLitter']>0:c['localRawInedible']+=1
  if d['nCard']<4:c['boundary']+=1
  if d['waterSrc']>=0:c['uptakes']+=1
  if active:c['active']+=1
  elif d['suitable']==0:c['unsuitable']+=1
  else:c['noWater']+=1
  if adj and not active:c['localButInactive']+=1
  if active and (d['woodElig'] or d['litElig']):c['actualActiveOpportunity']+=1;first('firstActiveFood')
  if active and d['woodElig']==0 and d['litElig']==0:c['activeWithoutReachableFood']+=1
  c['maintenancePaid']+=d['maintenancePaid'];c['maintenancePositive']+=d['maintenancePaid']>0
  for fam in ['wood','lit']:
   mask=d[fam+'Elig'];roll=d[fam+'Roll'];dest=d[fam+'At'];gain=d[fam+'Gain']
   if not active:assert (mask,roll,dest)==(-1,-1,-1)
   else:
    assert mask>=0 and roll in (0,1)
    assert (dest>=0)==(roll==1 and mask!=0),(key,d)
   if mask>0:
    c[fam+'Offer']+=1
    if not roll:c[fam+'EligibleRollMiss']+=1
   if dest>=0:
    order=[idx+1,idx-d['height'],idx+d['height'],idx-1]
    assert dest==order[next(bit for bit in range(4) if mask&(1<<bit))]
    c[fam+'Meal']+=1;c[fam+'Energy']+=gain;first('firstWoodMeal' if fam=='wood' else 'firstLitMeal')
   if gain>0:first('firstGain')
  colon=d['colonizeAt']>=0;grow=d['extendAt']>=0;c['growthSpent']+=10*colon+20*grow
  assert d['preE']>=0 and d['finalE']==min(d['preE'],100)-d['maintenancePaid']+d['woodGain']+d['litGain']-10*colon-20*grow,(h,key,d)
 assert set(summary)==set(founders)
 out=[]
 for k in sorted(summary):
  c=summary[k];m=meta[k];f=founders[k]
  row={'habitat':h,'noExpiry':bool(k[0]),'id':k[1],'finishOrCensorTick':f['observedTicks'],'cause':f['cause'],'censored':f['censored'],'distinctVisitedByAllFounderCells':len(places[k]),'counts':dict(sorted(c.items())),'first':m}
  out.append(row)
  print('MEAL_DETAIL',json.dumps(row,separators=(',',':')))
  print('MEAL_LEDGER',h,k,f['observedTicks'],'active/total',c['active'],c['metabolism'],'local/ring/absent',c['startLocal'],c['onlyRing2'],c['neitherLocalNorRing2'],'real-opps',c['actualActiveOpportunity'],'meals',c['woodMeal'],c['litMeal'],'gains/paid/growth',c['woodEnergy']+c['litEnergy'],c['maintenancePaid'],c['growthSpent'],'firstGain',m['firstGain'])
 (proof/f'{h}-meal-summary.json').write_text(json.dumps(out,indent=1))
 with p.open('rb') as fi,gzip.open(str(p)+'.gz','wb') as fo:shutil.copyfileobj(fi,fo)
 p.unlink()
(proof/'meal-trace-schema.json').write_text(json.dumps({'columns':cols,'tag':['skipFresh','hazard','age','metabolism'],'contactMaskOrder':['down','left','right','up'],'notEvaluated':-1,'offsetRule':'index=x*height+y','ring2':'Manhattan distance exactly two; observational only'},indent=1))
print('CONTROL PARITY: 4*65 public and native identity snapshots; 16 founder receipts, paired exact bytes.')
