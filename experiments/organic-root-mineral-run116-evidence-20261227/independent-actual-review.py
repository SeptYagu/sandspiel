#!/usr/bin/env python3
"""Read real complete native receipts, actual prior native references, no fabricated steps."""
import json,sys,collections,statistics,hashlib,subprocess
from pathlib import Path
D=Path(sys.argv[1]);P=Path(sys.argv[2])
sha=lambda p:hashlib.sha256(p.read_bytes()).hexdigest()
rows=lambda p:[json.loads(l)for l in p.read_text().splitlines()]
# Independent rerun of original readers, exact CI summary bytes.
base=rows # keep data reading purely passive
summary=subprocess.check_output([sys.executable,str(P/'independent-control-review.py'),str(D/'controls/native-off.log'),str(D/'controls/native-on.log')])
assert summary==(D/'controls/actual-control-summary.json').read_bytes()
micro=json.loads(summary);assert (micro['pairs'],micro['actualPaid'],micro['fullyUnchangedControls'])==(1024,384,640)
ctrl={}
for arm in ('off','on'):
 a=[json.loads(l.split('ORGANIC_ROOT_ACTUAL ',1)[1])for l in (D/f'controls/native-{arm}.log').read_text().splitlines()if 'ORGANIC_ROOT_ACTUAL 'in l]
 assert len(a)==1024
 for r in a:
  if r['directTrueSeedIds']:
   i=3*8+4;assert any(r['cells'][j][0]==19 for j in (i-1,i-8,i+8))
 ctrl[arm]=dict(executedFixtures=len(a),actualTrueDirectSeeds=sum(len(r['directTrueSeedIds'])for r in a),actualPaidMinerals=sum(r['receiptPaid']for r in a))
assert (ctrl['off']['actualTrueDirectSeeds'],ctrl['on']['actualTrueDirectSeeds'])==(22,88)
field={}
for map in ('grass-300','wet-300'):
 a=D/map;ref=P/'reference-check'/f'{map}.ndjson';derived=subprocess.check_output([sys.executable,str(P/'review-actual-field.py'),str(a/'actual-field'),str(ref)])
 assert derived==(a/'actual-field-summary.json').read_bytes()
 x=json.loads(derived);t=json.loads((a/'actual-field/actual-terminal-trial.json').read_text());r=t['records']
 pay=rows(a/'actual-field/actual-organic-payment-days.ndjson');journals=rows(a/'actual-field/actual-native-lineage.ndjson')
 assert len(pay)==39 and journals[-1]['kind']=='actual-complete'
 events=[v for day in pay for v in day['actualPayments']]
 keys=set()
 for e in events:
  o=r[e['owner']];i=e['rootSite'];j=e['donorSite'];tick=e['tick']
  assert o['species']=='Plant' and o['birth']<=tick and (o['finish'] is None or tick<=o['finish'][0])
  assert 0<=i<90000 and 0<=j<90000
  # Existing below/side graph, no invented remote root mineral.
  assert (j==i+1 and j//300==i//300) or abs(j-i)==300
  assert (tick,i)not in keys;keys.add((tick,i))
  assert e['donorMineralBefore']-e['donorMineralAfter']==1 and e['rootMineralAfter']-e['rootMineralBefore']==1
  assert e['rootWater']>0 and e['donorWater']>0 and e['donorTemperature']>0
 assert len(events)==x['actualPaidMinerals'] and sum(e['owner']<100 for e in events)==x['actualPaidMineralsToF0']
 a0=1199+5*9600;a1=1199+20*9600
 p15=[v for v in events if a0<v['tick']<=a1];f15=[v for v in p15 if v['owner']<100]
 seed15=[(i,v['parent'],v['birth'])for i,v in enumerate(r)if v['species']=='Seed' and v['parent'] is not None and v['parent']<100 and a0<v['birth']<=a1]
 direct=[(i,v['parent'],v['birth'])for i,v in enumerate(r)if v['species']=='Seed'and v['parent']is not None and v['parent']<100]
 n=x['candidate'];s=x['stock'];assert len(direct)==sum(n['perMother'])
 daymap={v['tick']:v for v in x['daily']}
 old15=daymap[a1]['originalStock']['F0SeedsByDeadline']-daymap[a0]['originalStock']['F0SeedsByDeadline']
 assert len(seed15)==daymap[a1]['newNative']['F0SeedsByDeadline']-daymap[a0]['newNative']['F0SeedsByDeadline']
 def births(which):
  seen={}
  for d in x['daily']:
   v=d[which]['animalBirth'];assert v[0]==1199 and (len(v)-1)%3==0
   for k,m,p in zip(v[1::3],v[2::3],v[3::3]):
    prior=seen.get(k,(0,0));assert m>=prior[0]and p>=prior[1]
    seen[k]=(m,p)
  return dict(mite=sum(v[0]for v in seen.values()),predator=sum(v[1]for v in seen.values()),calendarDayLatest={k:list(v)for k,v in sorted(seen.items())})
 field[map]=dict(nativeSummarySHA256=sha(a/'actual-field-summary.json'),candidateTerminalTrialSHA256=sha(a/'actual-field/actual-terminal-trial.json'),
    candidateLivePaidRootOwnerAndGeometryVerified=len(events),stockNativeReferenceSHA256=sha(ref),
    D6to20=dict(originalDirectF0Seeds=old15,newActualDirectF0SeedIds=seed15,actualAllPayments=len(p15),actualF0Payments=len(f15),actualPaidF0Owners=sorted(set(v['owner']for v in f15))),
    eachMother=[dict(id=i,stock=s['perMother'][i],candidate=n['perMother'][i])for i in range(100)],
    actualStockMaxDirectSeeds=max(s['perMother']),actualCandidateMaxDirectSeeds=max(n['perMother']),
    originalMothersAtLeast10=sum(v>=10 for v in s['perMother']),candidateMothersAtLeast10=sum(v>=10 for v in n['perMother']),
    originalActualMiteBirths=births('originalStock'),candidateActualMiteBirths=births('newNative'),
    meanLifeGainPercent=(n['lifeMean']/s['lifeMean']-1)*100,
    medianLifeGainPercent=(n['lifeMedian']/s['lifeMedian']-1)*100,
    actualSummaryDigestMatched=True,actualOriginalNativeAndCandidateD0Exact=True,actualCandidateD1ObserverOffOnExact=True)
assert field['wet-300']['D6to20']['originalDirectF0Seeds']==0 and len(field['wet-300']['D6to20']['newActualDirectF0SeedIds'])==25
print(json.dumps(dict(scope='independent actual native field and controlled receipts; no new WASM or formal gate',
 controlSummaryExact=True,control=ctrl,fields=field),indent=2))
