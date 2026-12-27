#!/usr/bin/env python3
"""Review passive measured competition without calling opportunities realized payments."""
from pathlib import Path
import json,collections,sys
P,R=map(Path,sys.argv[1:3]);target=int(sys.argv[3]);assert target in (20,29)
def rows(p):return [json.loads(x)for x in p.read_text().splitlines()]
new=rows(P/'actual-prefix-lineage.ndjson');prior=[x for x in rows(R/'actual-native-lineage.ndjson')if x['kind']in ('actual-native-D0','actual-native-day')]
assert new[:-1]==prior[:target+1] and new[-1]['actualAllPriorPhysicalLineageAndPaymentRowsExact']
pays=rows(P/'actual-prefix-payments.ndjson');assert pays==rows(R/'actual-organic-payment-days.ndjson')[:target]
raw=rows(P/'actual-donor-competition.ndjson');assert len(raw)==target==len(pays)
trial=json.loads((P/'actual-prefix-terminal-trial.json').read_text())['records']
def group(i):
 x=trial[i];assert x['species']=='Plant'
 if i<100:return 'F0'
 if x['parent']is not None:
  r=trial[x['parent']]
  if r['species']=='Seed' and r['parent']is not None and r['parent']<100:return 'G1'
 return 'OtherPlant'
def live_at(i,t):
 r=trial[i];return r['birth']<=t and (r['finish']is None or r['finish'][0]>=t)
counts=collections.Counter();bygroups=collections.Counter();unserved=[]
g_by_tick=collections.defaultdict(lambda:collections.defaultdict(set))
for pd,obs in zip(pays,raw):
 assert (pd['startTick'],pd['endTick'])==(obs['startTick'],obs['endTick'])
 extra=[p for p in pd['actualPayments']if p['rootMineralBefore']==1]
 assert len(extra)==obs['n1ActualPaid']
 check={(p['tick'],p['rootSite'],p['owner']):p for p in pd['actualPayments']}
 assert len(check)==len(pd['actualPayments'])
 ei=0;previous={};seen_attempt=0
 for r in obs['observations']:
  t=r['tick'];assert pd['startTick']<t<=pd['endTick']
  if r['kind']=='actual-second-payment':
   p=extra[ei];ei+=1
   assert (t,r['payer'],r['payerSite'],r['donorSite'])==(p['tick'],p['owner'],p['rootSite'],p['donorSite'])
   assert live_at(r['payer'],t)
   assert r['rootBefore'][2]>>4==1 and r['rootAfter'][2]>>4==2
   assert r['donorBefore'][1]>>4==p['donorMineralBefore'] and r['donorAfter'][1]>>4==p['donorMineralAfter']
   assert r['donorBefore'][1]>>4==(r['donorAfter'][1]>>4)+1
   assert r['donorBefore'][1]&15==r['donorAfter'][1]&15
   counts['actualSecondRealPayments']+=1
   cands=[q for q in r['otherPhysicalContactsAtPayment']if q['cell'][0]==11 and q['cell'][2]&15>0 and q['cell'][2]>>4==0 and q['actualRootedThisPass']]
   counts['N1PaymentsWithAnotherCurrentlyN0WetRootAtMoment']+=bool(cands)
   counts['N1PaymentsWithActualFungusNeighborAtMoment']+=bool(r['adjacentFungusAtPayment'])
   if r['exhaustedLastRealN']:
    assert r['donorAfter'][1]>>4==0 and not r['protectedLastClaimNow']
    counts['actualSecondLastMineralDepletions']+=1
    counts['LastDepletionsWithAnotherCurrentlyN0WetRootAtMoment']+=bool(cands)
    key=t,r['donorSite'];assert key not in previous;previous[key]=r
   continue
  assert r['kind']=='actual-later-zero-reserve-attempt';seen_attempt+=1;counts['actualLaterN0AttemptsWithEarlierExhaustedContact']+=1
  owner=r['owner'];assert live_at(owner,t) and r['actualRootedThisPass'] and r['rootCell'][0]==11 and r['rootCell'][2]>>4==0 and r['rootCell'][2]&15>0
  ordinary=check.get((t,r['rootSite'],owner))
  if r['actualNoOtherEligibleDonor']:assert ordinary is None and r['actualOrdinaryChoice'] is None
  else:
   assert ordinary is not None and r['actualOrdinaryChoice']is not None
   assert ordinary['donorSite']==r['actualOrdinaryChoice']['site'] and ordinary['rootMineralBefore']==0
   counts['attemptActuallyPaidFromOtherDonor']+=1
  opportunities=[]
  for c in r['previouslyExhaustedPhysicalContacts']:
   key=t,c['donorSite'];donor=previous[key]
   assert c['actualEarlierPayer']==donor['payer'] and c['actualEarlierPayerSite']==donor['payerSite']
   assert c['sameTrueOwner']==(c['actualEarlierPayer']==owner)
   if c['sameOneRealMineralDepleted']:
    assert c['actualDonor']==donor['donorAfter'] and c['actualDonor'][0]==23 and c['actualDonor'][1]>>4==0 and c['actualDonor'][1]&15>0 and c['actualDonorTemperature']>0
    opportunities.append(c)
  if not opportunities or not r['actualNoOtherEligibleDonor']:continue
  # One actual N0 root call with no other donor, conditional genuine opportunity.
  # Several subsequent attempts may cite the SAME spent real mineral.
  counts['actualUnservedN0CallsWithValidEarlierDepletedDonor']+=1
  counts['actualUnservedN0F0Calls']+=group(owner)=='F0'
  counts['actualUnservedN0G1Calls']+=group(owner)=='G1'
  for c in opportunities:
   counts['actualUnservedConditionalContactEdges']+=1
   bygroups[(group(c['actualEarlierPayer']),group(owner),c['sameTrueOwner'])]+=1
   g_by_tick[t][r['rootSite']].add(c['donorSite'])
  unserved.append(dict(tick=t,rootSite=r['rootSite'],actualOwner=owner,actualGroup=group(owner),eligiblePreviouslyDepletedDonors=opportunities))
 assert ei==len(extra) and seen_attempt==obs['actualLaterRootAttemptsWithEarlierExhaustedContact']
def max_matching(g):
 assigned={}
 def augment(root,seen):
  for donor in sorted(g[root]):
   if donor in seen:continue
   seen.add(donor)
   if donor not in assigned or augment(assigned[donor],seen):assigned[donor]=root;return True
  return False
 return sum(augment(root,set())for root in sorted(g))
upper=sum(max_matching(g)for g in g_by_tick.values())
assert counts['actualSecondRealPayments']==new[-1]['actualSecondPaidCount']
print(json.dumps(dict(scope='actual passive already measured physical prefix; no policy intervention, no actual benefit claimed; conditional same-tick opportunity upper bound not realized payment',actualAllOldPrefixRowsExact=True,actualPrefixDay=target,actualCounts=dict(counts),
  maxIndependentOneUnitConditionalMatchingUpperBound=upper,actualPotentialEdgesByPayerRecipientGroup=[dict(payer=a,recipient=b,sameTrueOwner=c,edges=n)for (a,b,c),n in sorted(bygroups.items())],actualUnservedCalls=unserved),indent=2))
