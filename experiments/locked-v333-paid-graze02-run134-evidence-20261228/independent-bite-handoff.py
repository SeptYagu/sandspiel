#!/usr/bin/env python3
"""Additional direct comparison on both real native artifacts and actual paid participants. Does not claim counterfactual rescues."""
import json,collections,sys
from pathlib import Path
base,new=map(Path,sys.argv[1:3]);D=9600;begin=1199;end=404399;dl=331200
def read(p,n):return [json.loads(l)for l in(p/n).read_text().splitlines()]
def native(p):
 R=json.loads((p/'actual-terminal-trial.json').read_text())['records'];arr=read(p,'actual-native-lineage.ndjson');pp=read(p,'actual-organic-payment-days.ndjson')
 states=[r for r in arr if r['kind']in('actual-native-D0','actual-native-day')]
 assert len(states)==44 and len(pp)==43 and arr[-1]['individualF0']==100 and not arr[-1]['noExpiry']
 return R,states,pp
r0,s0,p0=native(base);r1,s1,p1=native(new)
assert s0[0]==s1[0]
events=[];seen=collections.defaultdict(list);plants=collections.defaultdict(list);mites=collections.defaultdict(list)
for entry in read(new,'actual-proven-low-grazes.ndjson'):
 assert entry['count']==len(entry['actualPaidGrazes'])
 for r in entry['actualPaidGrazes']:
  t=r['tick'];assert entry['startTick']<t<=entry['endTick']
  a,b,c,d=(r[k]for k in ('eaterBefore','plantBefore','eaterAfter','plantAfter'))
  assert a[1]+b[1]==c[1]+d[1]and (a[2]&15)+(b[2]&15)==(c[2]&15)+(d[2]&15)and(a[2]>>4)+(b[2]>>4)==(c[2]>>4)+(d[2]>>4)
  assert c[0]==a[0]==15 and d[0]==b[0]==11 and 23<=b[1]<46 and 22<=d[1]<b[1]and c[1]>=72
  assert r1[r['plant']]['birth']<=t<=(r1[r['plant']]['finish']or[end])[0]
  assert r1[r['eater']]['birth']<=t<=(r1[r['eater']]['finish']or[end])[0]
  plants[r['plant']].append(t);mites[r['eater']].append(t);events.append(r)
first=min([r['tick']for r in events],default=None)
for a,b in zip(s0,s1):
 if first is None or a['physical']['tick']<first:assert a==b
for a,b in zip(p0,p1):
 if first is None or a['endTick']<first:assert a==b
def cohort(i):
 if i<100:return 'F0'
 r=r1[i];parent=r['parent']
 return 'G1' if parent is not None and r1[parent]['species']=='Seed'and r1[parent]['parent']in range(100)else 'OtherPlant'
part={}
for group in ['F0','G1','OtherPlant','Mite']:
 owners=mites if group=='Mite'else{i:ts for i,ts in plants.items()if cohort(i)==group}
 firsts={i:min(ts)for i,ts in owners.items()};lasts={i:max(ts)for i,ts in owners.items()}
 def survive(orig,l):
  survived=died=unk=0
  for i,t in orig.items():
   r=r1[i];ft=(r['finish']or[end])[0]
   if ft>=t+l:survived+=1
   elif r['finish']:died+=1
   else:unk+=1
  assert survived+died+unk==len(orig)
  return {'actuallyObservedToHorizon':survived,'actuallyDiedBefore':died,'liveInsufficientFollowup':unk}
 child_species='Mite'if group=='Mite'else 'Seed'
 kids={i:r for i,r in enumerate(r1)if r['species']==child_species and r['parent']in owners and not r['arrival']and r['birth']>firsts[r['parent']]}
 part[group]=dict(owners=len(owners),totalPayments=sum(map(len,owners.values())),genuineDirectChildrenLater=len(kids),ownersWithLaterChildren=len(set(v['parent']for v in kids.values())),D42Fates=dict(collections.Counter((r1[i]['finish']or[0,'living'])[1]for i in owners)),afterFirst={str(h):survive(firsts,h)for h in (8,136,9600,7*D)},afterLast={str(h):survive(lasts,h)for h in (8,136,9600,7*D)})
def outcome(rr):
 return dict(F0finish=dict(collections.Counter((r['finish']or[0,'live'])[1]for r in rr[:100])),F0directNormal=sum(r['species']=='Seed' and r['parent']in range(100) and r['birth']<=dl for r in rr))
print(json.dumps(dict(actualFirstNewPaidBite=first,originalAndCurrentD0Exact=True,allComparableRawPriorSnapshotsExactUntilFirstNewPayment=True,baseline=outcome(r0),candidate=outcome(r1),actualUniquePlants=len(plants),actualUniqueMites=len(mites),actualSmallPaymentEvents=len(events),actualFoodEnergyRemoved=sum(r['biteE']for r in events),actualWaterPaid=sum(r['waterPaid']for r in events),actualStoredMineralPaid=sum(r['storedMineralPaid']for r in events),participantFollowup=part,warning='Event participants and actual later families, not individual saved lives, causal reproduction, or mite special 100 founder qualification.'),indent=2))
