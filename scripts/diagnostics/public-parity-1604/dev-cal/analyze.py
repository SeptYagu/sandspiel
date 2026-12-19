"""Baseline-only development calibration; no treatment path. Actions only."""
import os,sys,json,gzip,shutil,subprocess,hashlib
from collections import Counter
from pathlib import Path
from panel import worlds,run_native,name
P=Path(os.environ['PROOF']).resolve()
D=Path(__file__).resolve().parents[1]
schema=json.loads((P/'meal-trace-schema.json').read_text())['columns']
arms=[]; records=[]; checks=0
for sd,ss in worlds():
 st=ss*96000
 a=run_native(P,sd,ss);b=P/'control'/name(sd,ss)
 subprocess.run(['node',str(D/'normal-archive.cjs'),'archive/47bf28a576c337741393.module.wasm'],check=True,env=dict(os.environ,PROOF=str(a),FUNGAL_DEVSEED=str(sd),FUNGAL_SEASON=str(ss)))
 canonical=json.loads((a/'normal-world-parity.json').read_text())
 assert len(canonical)==2 and all(x['matches']==x['count']==65 for x in canonical)
 manifest=[]
 for h in ('mixed','forest'):
  endpoint='fungi-'+h+'.jsonl'
  assert (a/endpoint).read_bytes()==(b/endpoint).read_bytes()
  rows=[json.loads(l) for l in (a/endpoint).read_text().splitlines()]
  assert len(rows)==8 and all(x['birthTick']==st and x['sharedBed'] and x['seed']==sd and x['habitat']==h and x['season']==ss for x in rows)
  by={(int(x['noExpiry']),x['id']):x for x in rows}
  ids=[x['id'] for x in rows if not x['noExpiry']]
  assert len(by)==8 and len(set(ids))==4 and ids==[x['id'] for x in rows if x['noExpiry']]
  acc={key:{'dispatch':0,'firstMeal':None,'firstPositiveGain':None,'offers':0,'missedOffers':0,'wood':0,'litter':0,'usableGain':0,'paidMaintenance':0,'growthSpent':0,'active':0,'neverLocalOrRing2':0} for key in by}
  tr=a/(endpoint+'.trace')
  if tr.exists():
   with tr.open() as f:
    for line in f:
     raw=json.loads(line);assert len(raw)==len(schema)
     q=dict(zip(schema,raw));z=acc[(q['off'],q['id'])];z['dispatch']+=1
     assert st<=q['tick']<=st+76800
     if q['tag']!=3:continue
     z['active']+=int(q['active']==1);z['neverLocalOrRing2']+=int(q['contactWood']==q['contactLitter']==q['ring2Ed']==0)
     z['paidMaintenance']+=q['maintenancePaid'];z['growthSpent']+=10*(q['colonizeAt']>=0)+20*(q['extendAt']>=0)
     z['offers']+=q['woodElig']>0 or q['litElig']>0
     z['missedOffers']+=int((q['woodElig']>0 and not q['woodRoll']) or (q['litElig']>0 and not q['litRoll']))
     assert q['finalE']==min(q['preE'],100)-q['maintenancePaid']+q['woodGain']+q['litGain']-10*(q['colonizeAt']>=0)-20*(q['extendAt']>=0)
     for fam,kind in [('wood','wood'),('lit','litter')]:
      mask=q[fam+'Elig'];roll=q[fam+'Roll'];dest=q[fam+'At'];gain=q[fam+'Gain']
      if q['active']==1:assert mask>=0 and roll in (0,1) and (dest>=0)==bool(mask and roll)
      else:assert (mask,roll,dest)==(-1,-1,-1)
      if dest<0:continue
      z[kind]+=1;z['usableGain']+=gain
      event={'afterStart':q['tick']-st,'tick':q['tick'],'index':q['index'],'substrateIndex':dest,'kind':kind,'usableGain':gain,'preWater':q['preW'],'preMineral':q['preN']}
      if z['firstMeal'] is None:z['firstMeal']=event
      if gain>0 and z['firstPositiveGain'] is None:z['firstPositiveGain']=event
   with tr.open('rb') as fi,gzip.open(str(tr)+'.gz','wb') as fo:shutil.copyfileobj(fi,fo)
   tr.unlink()
  for off in (False,True):
   txt=str(off).lower()
   for t in range(st,st+76801,1200):
    for path in [f'raw-{h}-{txt}-{t:06}.bin',f'id-{h}-{txt}-{t:06}.json']:
     actual=(a/path).read_bytes();assert actual==(b/path).read_bytes(),(sd,ss,h,off,t,path)
     manifest.append([path,len(actual),hashlib.sha256(actual).hexdigest()]);(b/path).unlink()
     if t not in (st,st+76800):(a/path).unlink()
    checks+=1
   group=[x for x in rows if x['noExpiry']==off];assert len(group)==4
   assert all(x['designMeanTicks']==33000 for x in group)
   assert all(x['waterMinerals']==rows[0]['waterMinerals'] and x['founderOrigin']==rows[0]['founderOrigin'] for x in group)
   assert all((x['cause'] is None)==x['censored'] for x in group)
   later=group[0]['laterFungi']
   assert all(x['id'] not in ids for x in later)
   summary={'seed':sd,'season':ss,'habitat':h,'off':off,'n':4,'censored':sum(x['censored'] for x in group),'exposureTicks':sum(x['observedTicks'] for x in group),'restrictedMeanDays':sum(x['observedTicks'] for x in group)/38400,'causes':dict(Counter(str(x['cause']) for x in group)),'waterMinerals':group[0]['waterMinerals'],'independentOffspring':sum(x['parent'] is not None and not x['arrival'] for x in later),'arrivals':sum(x['arrival'] for x in later),'otherOrigins':sum(x['parent'] is None and not x['arrival'] for x in later),'noFirstMeal':0,'unfedExhaustedAfterMiss':0}
   for x in group:
    z=acc[(int(off),x['id'])];assert z['dispatch']>0 or x['cause'] in ['Eaten','Hazard','Temperature']
    none=z['firstMeal'] is None;summary['noFirstMeal']+=none
    qualifies=bool(none and x['cause']=='Exhausted' and z['missedOffers']>0);summary['unfedExhaustedAfterMiss']+=qualifies
    records.append({'seed':sd,'season':ss,'habitat':h,'off':off,'id':x['id'],'originIndex':dict(x['founderOrigin'])[x['id']],'cause':x['cause'],'censored':x['censored'],'survivalTicks':x['observedTicks'],'personalTerminalWater':x['water'],'personalTerminalMinerals':x['minerals'],'missedUnfedExhaustion':qualifies,**z})
   arms.append(summary);print('DEV_ARM '+json.dumps(summary,separators=(',',':')),flush=True)
  for t in range(st,st+76801,1200):
   for root in (a,b):(root/f'{h}-{t:06}.bin').unlink()
 (a/'compared-native-state-identity-sha256.json').write_text(json.dumps(manifest))
assert len(arms)==16 and len(records)==64 and checks==1040
(P/'development-founders.json').write_text(json.dumps(records,indent=1))
(P/'development-arms.json').write_text(json.dumps(arms,indent=1))
print('DEV_PARITY',checks,'untreated/observed pairs with both field bytes and identities,',8*65,'official archive normal snapshots, 64 original-founder receipts; both declared 3.4375d and observed normal supplied.')
