#!/usr/bin/env python3
"""Independent raw ordinary field check: actual before/after cells, geometry, original paid receipts, and conditional unit allocation through exact set recursion. No policy outcome inferred."""
import json,collections,functools,sys
from pathlib import Path
q=Path(sys.argv[1]);p=q/'actual-field'; ref=Path(sys.argv[2]);target=int(sys.argv[3]);assert target in(20,29)
def rows(f):return [json.loads(l)for l in f.read_text().splitlines()]
def bits(raw):return (raw[0],raw[1]&15,raw[1]>>4,raw[2],raw[3])
def near(root,donor):
 x,y=divmod(root,300);dx,dy=divmod(donor,300)
 return ((dx,dy) in ((x,y+1),(x-1,y),(x+1,y)))
orig=[z for z in rows(ref/'actual-native-lineage.ndjson')if z['kind']in('actual-native-D0','actual-native-day')]
actual=rows(p/'actual-prefix-lineage.ndjson')
assert actual[:-1]==orig[:target+1]and actual[-1]['actualAllPriorPhysicalLineageAndPaymentRowsExact']
real_payments=rows(p/'actual-prefix-payments.ndjson')
assert real_payments==rows(ref/'actual-organic-payment-days.ndjson')[:target]
obs=rows(p/'actual-donor-competition.ndjson');assert len(obs)==len(real_payments)==target
trial=json.loads((p/'actual-prefix-terminal-trial.json').read_text())['records']
def group(i):
 if i<100:return 'F0'
 mom=trial[i]['parent']
 return 'G1'if mom is not None and trial[mom]['species']=='Seed' and trial[mom]['parent']in range(100)else 'OtherPlant'
sharedRichDonorReceipts=[];seen=collections.Counter();hist=collections.Counter();alloc=collections.defaultdict(lambda:collections.defaultdict(set));fates=collections.Counter()
for pd,day in zip(real_payments,obs):
 assert (pd['startTick'],pd['endTick'])==(day['startTick'],day['endTick']);depleted={}
 pp={(x['tick'],x['rootSite'],x['owner']):x for x in pd['actualPayments']}
 for r in day['observations']:
  t=r['tick']
  if r['kind']=='actual-second-payment':
   site=r['payerSite'];i=r['payer'];d=r['donorSite'];s=pp[t,site,i]
   assert near(site,d)and s['donorSite']==d and (s['rootMineralBefore'],s['rootMineralAfter'])==(1,2)
   assert [r['rootAfter'][0],r['rootAfter'][1],r['rootAfter'][2]&15,r['rootAfter'][3]]==[r['rootBefore'][0],r['rootBefore'][1],r['rootBefore'][2]&15,r['rootBefore'][3]]
   assert r['rootBefore'][0]==11 and r['rootAfter'][2]>>4==2 and r['rootBefore'][2]>>4==1
   ba,bb=bits(r['donorBefore']),bits(r['donorAfter']);assert ba[0]==23 and ba[:2]+ba[3:]==bb[:2]+bb[3:] and ba[2]==bb[2]+1 and ba[1]>0
   assert r['donorTemperature']>0 and ba[2]==s['donorMineralBefore'] and bb[2]==s['donorMineralAfter']
   hist[group(i),'paid']+=1;seen['paid']+=1;seen['fungusNearby']+=bool(r['adjacentFungusAtPayment'])
   assert len({c['site']for c in r['otherPhysicalContactsAtPayment']})==len(r['otherPhysicalContactsAtPayment'])
   for c in r['otherPhysicalContactsAtPayment']:assert c['site']!=site and near(c['site'],d)
   donors=[c for c in r['otherPhysicalContactsAtPayment']if c['cell'][0]==11 and c['actualRootedThisPass']and 0<c['cell'][2]<16]
   seen['currentlyWetBrokeRootAdjacent']+=bool(donors)
   if bb[2]>0 and donors:
    ordered=pd['actualPayments']; k=ordered.index(s)
    for c in donors:
     matches=[v for v in ordered[k+1:] if (v['tick'],v['rootSite'],v['owner'],v['donorSite'],v['rootMineralBefore'])==(t,c['site'],c['owner'],d,0)]
     assert len(matches)<=1
     if matches:
      later=matches[0]
      sharedRichDonorReceipts.append(dict(tick=t,rootPayer=i,laterActualRecipient=c['owner'],sameTrueOwner=c['owner']==i,donor=d,first=s,later=later))

   if bb[2]==0:
    assert r['exhaustedLastRealN']and not r['protectedLastClaimNow']and (t,d)not in depleted;depleted[t,d]=r
    seen['lastN']+=1;seen['lastNWithWetBrokeRootAdjacent']+=bool(donors);hist[group(i),'lastN']+=1
   continue
  assert r['kind']=='actual-later-zero-reserve-attempt' and r['actualRootedThisPass']
  s,i=r['rootSite'],r['owner']; assert r['rootCell'][0]==11 and 0<r['rootCell'][2]<16
  alt=r['actualOrdinaryChoice'];assert (alt is None)==r['actualNoOtherEligibleDonor'];seen['laterN0calls']+=1
  if alt is None:assert (t,s,i)not in pp
  else:assert pp[t,s,i]['donorSite']==alt['site']and pp[t,s,i]['rootMineralBefore']==0;seen['paidElsewhere']+=1
  eligible=[]
  for c in r['previouslyExhaustedPhysicalContacts']:
   d=c['donorSite'];earlier=depleted[t,d];assert near(s,d)and s!=earlier['payerSite']and c['actualEarlierPayer']==earlier['payer']and c['sameTrueOwner']==(i==earlier['payer'])
   if c['sameOneRealMineralDepleted']:
    assert c['actualDonor']==earlier['donorAfter']and c['actualDonorTemperature']>0;eligible.append(d)
  if eligible and alt is None:
   seen['actualUnservedN0Calls']+=1;hist[group(i),'unserved']+=1
   for d in eligible:
    alloc[t][s].add(d);fates[group(depleted[t,d]['payer']),group(i),i==depleted[t,d]['payer']]+=1
# For potentially competing donors and recipients, exact subset enumeration is independent
# of the original augmenting-path reviewer. Multiple calls cannot each consume one paid unit.
def bound(D):
 ds=sorted({j for js in D.values()for j in js});idx={j:i for i,j in enumerate(ds)};S=tuple(tuple(idx[j]for j in opts)for opts in D.values())
 @functools.lru_cache(None)
 def f(i,used):
  if i==len(S):return 0
  return max([f(i+1,used)]+[1+f(i+1,used|(1<<j)) for j in S[i]if not(used>>j)&1])
 return f(0,0)
upper=sum(bound(v)for v in alloc.values())
old=json.loads((q/'actual-prefix-summary.json').read_text());assert upper==old['maxIndependentOneUnitConditionalMatchingUpperBound']
keymap={'paid':'actualSecondRealPayments','lastN':'actualSecondLastMineralDepletions','currentlyWetBrokeRootAdjacent':'N1PaymentsWithAnotherCurrentlyN0WetRootAtMoment','fungusNearby':'N1PaymentsWithActualFungusNeighborAtMoment','lastNWithWetBrokeRootAdjacent':'LastDepletionsWithAnotherCurrentlyN0WetRootAtMoment','laterN0calls':'actualLaterN0AttemptsWithEarlierExhaustedContact','paidElsewhere':'attemptActuallyPaidFromOtherDonor','actualUnservedN0Calls':'actualUnservedN0CallsWithValidEarlierDepletedDonor'}
for k,z in keymap.items():assert seen[k]==old['actualCounts'].get(z,0)
print(json.dumps(dict(day=target,actualPriorFullPhysicalAndLineageRows=target+1,actualPriorFullPaymentDays=target,counts={k:seen[k] for k in keymap},conditionalUnitUpperBound=upper,sharedRichSourceRealPaymentPairs=sharedRichDonorReceipts,receiptGroups=[(a,b,n)for(a,b),n in sorted(hist.items())],unservedEdgesByGroup=[(*k,n)for k,n in sorted(fates.items())],note='No interventions. Local same-tick conditional opportunity only, never realized extra payment or birth.'),indent=2))
