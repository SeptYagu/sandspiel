#!/usr/bin/env python3
"""Independent reader of actual future gate-probe receipts. Never synthesize
missing native output or turn a failed/partial study into a success."""
from pathlib import Path
import collections,json,sys,hashlib
D=Path(sys.argv[1]);native=Path(sys.argv[2]);wasm=Path(sys.argv[3]);d1=Path(sys.argv[4])
sha=lambda p:hashlib.sha256(p.read_bytes()).hexdigest()
rows=lambda p:[json.loads(x)for x in p.read_text().splitlines()]
FULL=['tick','cellsSha','birthSha','temperatureSha','windSha','burnSha','rng','weather','stats','water','minerals','seed','germ','birth','death','arrivals','shared']
KEYS=[('tick','tick'),('cellsSha','cellsSha'),('birthSha','birthSha'),('water','water'),('minerals','minerals'),('seed','seedBirthObserver'),('germ','germinationObserver'),('birth','animalBirthObserver'),('death','animalDeathObserver'),('arrivals','naturalArrivals')]
start=1199;DAY=9600
def hist(pairs,n):
 m={}
 for k,v in pairs:
  assert isinstance(k,int) and isinstance(v,int) and 0<=k<(1<<n) and v>0 and k not in m
  m[k]=v
 f=[0]*(n+1);a=[0]*n
 for k,v in m.items():
  f[0 if k==0 else (k&-k).bit_length()]+=v
  for b in range(n):
   if k&(1<<b):a[b]+=v
 return m,f,a
actual=rows(D/'actual-probe-physical-lineage.ndjson');gates=rows(D/'actual-founder-gate-census.ndjson')
old=rows(native);w=rows(wasm);d1data=json.loads(d1.read_text())
assert len(actual)==29 and len(gates)==26
assert actual[-1]['kind']=='actual-probe-complete' and actual[-1]['actualMatchedDailyNativeAndWasm']==27
assert actual[-1]['observerOffOnFullD1'] and actual[-1]['noExpiry']==False and actual[-1]['noProduction']==True
ar=[a for a in actual if a['kind']in('actual-probe-D0','actual-probe-day')]
nr=[a for a in old if a['kind']in('actual-native-D0','actual-native-day')]
wr=[a for a in w if a['kind']=='actual-day']
assert len(ar)==27 and len(nr)==len(wr)==40
control=[a for a in actual if a['kind']=='actual-probe-D1-observer-off'];assert len(control)==1
assert control[0]['physical']==ar[1]['physical']==nr[1]['physical']
assert control[0]['lineage']==ar[1]['lineage']==nr[1]['lineage']
for k in FULL:assert control[0]['physical'][k]==d1data[k],k
for a,n,w in zip(ar,nr,wr):
 assert a['physical']==n['physical'] and a['lineage']==n['lineage']
 for x,y in KEYS:assert a['physical'][x]==w[y],(x,y)
summary=[]
all_seed_ids=set()
for day,(g,a)in enumerate(zip(gates,ar[1:]),1):
 assert g['day']==day and g['endTick']==start+day*DAY and g['startTick']==start+(day-1)*DAY
 assert g['allChecksValid'];term_names=g['termBitNames'];side_names=g['sideBitNames']
 assert len(term_names)==10 and len(side_names)==7
 assert len(g['completeParentRows'])==100
 ids=[];counts=collections.Counter();terminal_masks=collections.Counter();side_masks=collections.Counter()
 parent_actual_t=collections.Counter();parent_actual_s=collections.Counter()
 for s in g['actualSeedReceipts']:
  assert s['seed_id'] not in all_seed_ids and g['startTick']<s['tick']<=g['endTick']
  assert 0<=s['parent']<100
  assert 0<=s['energy']<=100 and 0<=s['water']<=6 and 0<=s['mineral']<=14
  all_seed_ids.add(s['seed_id']);ids.append((s['seed_id'],s['parent'],s['tick']))
  (parent_actual_t if s['terminal'] else parent_actual_s)[s['parent']]+=1
 prior=[(r['seedId'],r['parentF0'],r['birthTick'])for r in a['lineage']['directF0SeedIds']if g['startTick']<r['birthTick']<=g['endTick']]
 assert sorted(ids)==sorted(prior)
 for i,o in enumerate(g['completeParentRows']):
  assert o['id']==i and all(o['checks'])
  t=o['terminal'];s=o['side'];tm,tf,ta=hist(t['mask'],10);sm,sf,sa=hist(s['mask'],7)
  assert tf==t['first']and ta==t['all']and sf==s['first']and sa==s['all']
  assert sum(tm.values())==t['visits'] and sum(sm.values())==s['visits']
  assert tm.get(0,0)==t['entered']==t['paid']==parent_actual_t[i]
  assert t['visits']==t['entered']+o['youngExtended']+s['visits']
  assert s['deterministicPrefixEligible']==sum(n for k,n in sm.items()if k&15==0)
  assert s['originalGrowthDrawRejected']==s['deterministicPrefixEligible']-s['originalGrowthDrawPassed']>=0
  assert s['actualTargetNoneAfterDraw']==s['originalGrowthDrawPassed']-s['actualTargetSome']>=0
  assert s['actualSeedDrawRejected']==s['actualSeedDrawEligible']-s['actualSeedSelected']>=0
  assert s['actualSeedSelected']<=s['actualSeedDrawEligible']<=s['actualTargetSome']
  assert s['actualSeedSelected']+s['actualPlantSelected']==s['actualTargetSome']
  assert s['actualSeedSelected']==s['paid']==parent_actual_s[i]
  terminal_masks.update(tm);side_masks.update(sm)
  for k in ('visits','entered','paid','energySum','waterSum','mineralSum','lightSum','temperatureSum','zeroWater','zeroMineral','directRootContactVisits'):counts['terminal_'+k]+=t[k]
  counts['young_extended']+=o['youngExtended']
  for k in ('visits','deterministicPrefixEligible','originalGrowthDrawPassed','originalGrowthDrawRejected','actualTargetSome','actualTargetNoneAfterDraw','actualSeedDrawEligible','actualSeedSelected','actualPlantSelected','actualSeedDrawRejected','paid'):counts['side_'+k]+=s[k]
 # Conditional opportunity, not births. These masks come from real plant
 # visits; excluding schedule bits does not assert removal would be safe.
 def mask_info(c,names):
  n=len(names);m,f,a=hist(sorted(c.items()),n)
  pairs=collections.Counter()
  for k,v in c.items():
   setbits=[i for i in range(n)if k&(1<<i)]
   for bi,i in enumerate(setbits):
    for j in setbits[bi+1:]:pairs[(i,j)]+=v
  return dict(visits=sum(m.values()),deterministicNoBlock=m.get(0,0),
   firstBlock={name:f[j+1]for j,name in enumerate(names)},allCoBlock={name:a[j]for j,name in enumerate(names)},
   soleBlock={name:m.get(1<<j,0)for j,name in enumerate(names)},
   topActualMaskCounts=[dict(mask=k,count=v,blocks=[name for j,name in enumerate(names)if k&(1<<j)])for k,v in sorted(m.items(),key=lambda kv:(-kv[1],kv[0]))[:12]],
   mostCommonBlockPairs=[dict(pair=[names[k[0]],names[k[1]]],count=v)for k,v in sorted(pairs.items(),key=lambda kv:(-kv[1],kv[0]))[:12]])
 summary.append(dict(day=day,actualF0LiveMothers=a['lineage']['maternalLiveIndividualCount'],actualF0NewSeeds=len(ids),actualF0TerminalSeeds=sum(parent_actual_t.values()),actualF0SideSeeds=sum(parent_actual_s.values()),
     terminal=mask_info(terminal_masks,term_names),sideCurrentDeterministicContext=mask_info(side_masks,side_names),
     terminalIgnoringOnlyScheduleMasks=sum(v for k,v in terminal_masks.items() if k&255==0),
     terminalOnlyTimingBlockedNonBirthVisits=sum(v for k,v in terminal_masks.items() if k!=0 and k&255==0),
     actualCounters=dict(counts),terminalRawMask={str(k):v for k,v in sorted(terminal_masks.items())},sideRawMask={str(k):v for k,v in sorted(side_masks.items())}))
assert len(all_seed_ids)==actual[-1]['allCommittedF0IdsMatched']
def interval(lo,hi):
 r=summary[lo-1:hi];term=collections.Counter();side=collections.Counter();counts=collections.Counter()
 for a in r:
  term.update({int(k):v for k,v in a['terminalRawMask'].items()});side.update({int(k):v for k,v in a['sideRawMask'].items()});counts.update(a['actualCounters'])
 return dict(days=[lo,hi],actualF0NewSeeds=sum(x['actualF0NewSeeds']for x in r),
     actualF0TerminalSeeds=sum(x['actualF0TerminalSeeds']for x in r),actualF0SideSeeds=sum(x['actualF0SideSeeds']for x in r),
     terminal=mask_info(term,term_names),sideCurrentDeterministicContext=mask_info(side,side_names),
     terminalNonTimingEligibleActualVisits=sum(x['terminalIgnoringOnlyScheduleMasks']for x in r),
     terminalOnlyTimingBlockedNonBirthVisits=sum(x['terminalOnlyTimingBlockedNonBirthVisits']for x in r),
     actualCounters=dict(counts))
result=dict(scope='actual matched native test-only reproduction gate census, no physical change or production',
 actualPhysicalDailyMatches=27,completeD1TrackedObserverOffOnNativeAndWasmMatch=True,
 trueCommittedF0SeedIdsCrosschecked=len(all_seed_ids),intervals=[interval(1,3),interval(4,5),interval(6,20),interval(21,26)],
 actualNativeReferenceSHA256=sha(native),actualWasmReferenceSHA256=sha(wasm),
 actualGateReceiptSHA256=sha(D/'actual-founder-gate-census.ndjson'),actualPhysicalLineageSHA256=sha(D/'actual-probe-physical-lineage.ndjson'),
 daily=summary,interpretation='Terminal masks are actual reached deterministic visits, actual paid seeds crosschecked. Side full masks record current necessary-condition context even if actual RNG was not reached. Original RNG outcomes counted only at original branches. Counterfactual opportunities are not births or evidence of a safe change.')
print(json.dumps(result,indent=2))
