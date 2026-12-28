"""Distribution of actual resource shortfalls in a supported, mature, favorable-temperature original native decision. Not hypothetical offspring."""
import json,sys,collections
from pathlib import Path
p=Path(sys.argv[1]);rs=collections.defaultdict(list)
for z in map(json.loads,(p/'actual-window-decisions.ndjson').read_text().splitlines()):
 for a in z['events']:
  if a['stage']!='decision':continue
  d=a['data'];e,w,n=a['EWN']
  if not(d['mature']and d['temperatureEligible']and d['targets']>0):continue
  outcome='/'.join(name for name,val in [('E',e<72),('W',w==0),('N',n==0)] if val)or'ready'
  rs[outcome].append((a['owner'],a['tick'],e,w,n,d['targets']))
o={}
for k,ds in sorted(rs.items()):
 es=[v[2]for v in ds];o[k]=dict(actualSlots=len(ds),actualDistinctOwners=len({q[0]for q in ds}),minimumObservedEnergy=min(es),maximumObservedEnergy=max(es),trueEWNDebit36WouldLeaveEnergyStrictlyPositive=sum(v>36 for v in es),within1OfE72=sum(v==71 for v in es),within4OfE72=sum(68<=v<72 for v in es),within20OfE72=sum(52<=v<72 for v in es),actualEnergyDistribution=dict(sorted(collections.Counter(es).items())))
print(json.dumps(o,indent=2))
