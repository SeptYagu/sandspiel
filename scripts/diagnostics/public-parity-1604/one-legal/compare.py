from pathlib import Path
import json, os, gzip, shutil, hashlib
from collections import Counter,defaultdict
P=Path(os.environ['PROOF']);O=P/'paired-off';T=P/'paired-on'
cols=json.loads((P/'meal-trace-schema.json').read_text())['columns']
read=lambda path: [json.loads(x) for x in path.read_text().splitlines()] if path.exists() else []
digest=lambda b:hashlib.sha256(b).hexdigest()
summ=[]; snapshots=[]; pause_count=0
for h in ['mixed','forest']:
 offsets={}
 for mode,folder in [('baseline',O),('candidate',T)]:
  eventfile=folder/f'fungi-{h}.jsonl.legal'
  events=read(eventfile); res=read(folder/f'fungi-{h}.jsonl')
  assert mode!='baseline' or not events
  # One and only one granted meal per colony across all tissues and dispatches, even later immigrants.
  assert len(events)==len({(e['off'],e['id']) for e in events})
  by={(int(e['off']),e['id'],e['tick'],e['index']):e for e in events}
  meal=defaultdict(lambda:{'maintenance':0,'naturalCount':0,'naturalGain':0,'grantCount':0,'grantGain':0,'growth':0,'firstMeal':None})
  if mode=='baseline':
   assert (P/f'fungi-{h}.jsonl').read_bytes()==(folder/f'fungi-{h}.jsonl').read_bytes()
  for e in events:
   assert 1<=e['age']<=96 and e['gain']>=0
   if not e['kind']:
    assert e['old'][0]!=e['new'][0] and e['new'][1:]==[65,0] and e['waterBefore']==e['waterAfter']+1 and e['missedWood']>0 and e['gain']<=26
   else:
    assert e['old'][:2]==e['new'][:2] and e['new'][2]==min(96,e['old'][2]+4) and e['old'][2]<e['new'][2] and e['waterBefore']==e['waterAfter'] and e['missedLitter']>0 and e['gain']<=8
  path=folder/f'fungi-{h}.jsonl.trace'
  with path.open() as f:
   for line in f:
    row=dict(zip(cols,json.loads(line)));off=row['off'];i=row['id'];d=meal[off,i]
    if row['tag']!=3:continue
    natural=(row['woodAt']>=0)+(row['litAt']>=0);growth=10*(row['colonizeAt']>=0)+20*(row['extendAt']>=0)
    key=(off,i,row['tick'],row['index']);grant=by.get(key);bonus=grant['gain'] if grant else 0
    assert row['finalE']==min(row['preE'],100)-row['maintenancePaid']+row['woodGain']+row['litGain']+bonus-growth,(h,key,row,bonus)
    if grant:
     assert d['firstMeal'] is None and natural==0 and row['stage']==0 and row['active']==1
     order=[row['index']+1,row['index']-row['height'],row['index']+row['height'],row['index']-1]
     bit=order.index(grant['at']);prefix='lit' if grant['kind'] else 'wood'
     assert row[prefix+'Roll']==0 and row[prefix+'Elig']&(1<<bit)
    if (natural or grant) and d['firstMeal'] is None:
     d['firstMeal']=[row['tick'],('fallback-litter' if grant['kind'] else 'fallback-wood') if grant else ('wood' if row['woodAt']>=0 else 'litter')]
    d['naturalCount']+=natural;d['naturalGain']+=row['woodGain']+row['litGain'];d['grantCount']+=int(bool(grant));d['grantGain']+=bonus;d['growth']+=growth;d['maintenance']+=row['maintenancePaid']
  if mode=='baseline':
   with gzip.open(P/f'fungi-{h}.jsonl.trace.gz','rb') as ref, path.open('rb') as twin:
    while True:
     a=ref.read(1024*1024);assert a==twin.read(1024*1024)
     if not a:break
  with path.open('rb') as a,gzip.open(str(path)+'.gz','wb') as b:shutil.copyfileobj(a,b)
  path.unlink()
  for off in [False,True]:
   flag=str(off).lower();table=[r for r in res if r['noExpiry']==off];f0={r['id'] for r in table}
   assert len(f0)==4 and all(r['sharedBed'] and r['seed']==1151 and r['season']==0 for r in table)
   for tick in range(0,76801,1200):
    fixed=[]
    for name in [f'raw-{h}-{flag}-{tick:06}.bin',f'id-{h}-{flag}-{tick:06}.json']:
     a=(folder/name).read_bytes();b=(P/'control'/name).read_bytes()
     if mode=='baseline' or tick==0:assert a==b,(mode,h,off,tick,name)
     fixed.append([digest(a),digest(b),a==b])
    snapshots.append([mode,h,off,tick,fixed])
    if tick:pause_count+=1
   start=json.loads((folder/f'id-{h}-{flag}-000000.json').read_text())
   final=json.loads((folder/f'id-{h}-{flag}-076800.json').read_text())
   collateral=defaultdict(lambda:Counter())
   for i,ind in enumerate(final['records']):
    d=collateral[str(ind['species'])];f=(i<len(start['records']));end=ind['finish'];age=(end[0] if end else 76800)-ind['birth']
    d['founders' if f else 'later']+=1;d['founderTicks' if f else 'laterTicks']+=age
    d['F0_'+(str(end[1]) if end else 'censored') if f else 'later_'+('immigrant' if ind['arrival'] else 'offspring' if ind['parent'] is not None else 'other')]+=1
   unique=sorted({(e['id'],e['kind']) for e in events if e['off']==off})
   result={'mode':mode,'habitat':h,'off':off,'founders':[{'id':r['id'],'age':r['observedTicks'],'cause':r['cause'],'censored':r['censored'],'endEnergy':r['energy'],'flow':meal[int(off),r['id']]} for r in table],'meanDays':sum(r['observedTicks'] for r in table)/38400,'allAssistedIdsFoods':unique,'additionalFungi':table[0]['laterFungi'],'endpointsBySpecies':collateral,'dailyLivingAndWood':table[0]['daily'],'waterMinerals':table[0]['waterMinerals']}
   if mode=='baseline':offsets[off]=result
   else:assert result['waterMinerals']==offsets[off]['waterMinerals']
   print('REAL_FIRST_MEAL',mode,h,off,result['meanDays'],[(f['id'],f['age'],f['cause'],f['flow']['firstMeal']) for f in result['founders']], 'paid-grants',unique,flush=True)
   print('FIRST_MEAL_COLLATERAL',h,mode,off,json.dumps(dict(collateral),separators=(',',':')),flush=True)
   print('FIRST_MEAL_FLOW',h,mode,off,json.dumps(result['founders'],separators=(',',':')),flush=True)
   print('FIRST_MEAL_EVENTS',h,mode,off,json.dumps([e for e in events if e['off']==off],separators=(',',':')),flush=True)
   summ.append(result)
(P/'paired-founders-and-collateral.json').write_text(json.dumps(summ,indent=1))
(P/'paired-bytes-snapshots.json').write_text(json.dumps(snapshots))
assert len(snapshots)==520 and pause_count==512
# Retain native lifetime identities, candidate raw traces and compact field digests; already have full old controls above.
for f in O.glob('*.bin'):f.unlink()
print('Eight native solver worlds with 512 public-byte/identity zero-tick pause round-trips; original branch OFF identity and public-field histories matched 260/260.')
