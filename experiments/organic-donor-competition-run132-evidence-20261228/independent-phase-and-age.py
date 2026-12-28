#!/usr/bin/env python3
"""Multi-output data reduction of unaltered #116/#126 native Trial records; no new simulation or inference of causality."""
from collections import Counter,defaultdict
import json, hashlib
from pathlib import Path
R=Path('.');out={}
def load(base,scene):
 q=R/base/scene/'actual-field'; rr=(q/'actual-terminal-trial.json').read_bytes()
 tt=json.loads(rr); assert tt['no_expiry'] is False
 rows=list(map(json.loads,(q/'actual-native-lineage.ndjson').read_text().splitlines()))
 D=rows[-1]['deadline'];sed={(z['seedId'],z['birthTick'],z['parentF0'])for z in rows[-2]['lineage']['directF0SeedIds'] if z['birthTick']<=D}
 r=tt['records'];assert all(x['species']=='Plant' and x['parent']is None and not x['arrival'] for x in r[:100])
 ids={(i,x['birth'],x['parent'])for i,x in enumerate(r)if x['species']=='Seed'and x['parent']in range(100)and x['birth']<=D}
 assert ids==sed and len(ids)==rows[-2]['lineage']['directF0SeedCountByNormalDeadline']
 pay=[p for l in(q/'actual-organic-payment-days.ndjson').read_text().splitlines()for p in json.loads(l)['actualPayments']]
 return rows[0],r,ids,pay,hashlib.sha256(rr).hexdigest()
for scene in ['grass-300','wet-300']:
 a,r0,ki0,_,s0=load('sand-organic-root-mineral-run116-actual-20261227',scene)
 b,r1,ki1,pay,s1=load('sand-organic-v331-standalone-field-run126-actual-20261227',scene)
 assert a==b;start=a['physical']['tick'];assert start==1199
 def endpoint(r):return min(331200,(r['finish']or[331200])[0])
 shared=[min(endpoint(r0[i]),endpoint(r1[i]))for i in range(100)]
 ph={}
 for lo,hi,lab in [(5,20,'D6-20'),(20,29,'D21-29')]:
  arms=[Counter((m,t)for i,t,m in ids if start+lo*9600<t<=start+hi*9600 and t<=shared[m])for ids in [ki0,ki1]]
  qa,qb=arms; common=qa&qb
  def moms(x):c=Counter();[c.update({m:n})for (m,t),n in x.items()];return c
  ma,mb=map(moms,arms);delta=[mb[i]-ma[i]for i in range(100)];assert sum(delta)==sum(qb.values())-sum(qa.values())
  def by_day(x):
   dd=Counter()
   for (m,t),n in x.items():dd[(t-start-1)//9600+1]+=n
   return dict(sorted(dd.items()))
  ph[lab]=dict(sharedTrueMotherLifetimeOnly=True,rootOnlySeeds=sum(ma.values()),secondReserveSeeds=sum(mb.values()),pairedMothersUp=sum(d>0 for d in delta),pairedMothersDown=sum(d<0 for d in delta),pairedMothersUnchanged=delta.count(0),deltaHistogram=dict(sorted(Counter(delta).items())),sameMotherAndAbsoluteBirthTickOverlap=sum(common.values()),rootOnlyByDay=by_day(qa),secondReserveByDay=by_day(qb))
 second=[p for p in pay if p['rootMineralBefore']==1];assert len(second)==65
 def group(i):
  if i<100:return 'F0'
  p=r1[i]['parent'];return 'G1'if p is not None and r1[p]['species']=='Seed'and r1[p]['parent']in range(100)else 'OtherPlant'
 def agebin(t):
  assert t>=0
  return 'zero'if t==0 else '1-8ticks'if t<=8 else '9-136ticks'if t<=136 else '137-1200ticks'if t<=1200 else '1201-4800ticks'if t<=4800 else 'older'
 ages=defaultdict(list);young=defaultdict(list)
 for p in second:
  i=p['owner'];assert r1[i]['species']=='Plant'and r1[i]['birth']<=p['tick']<=(r1[i]['finish']or[404399])[0]
  age=p['tick']-r1[i]['birth'];ages[(group(i),agebin(age))].append((i,p['tick']))
  if age<=136:young[group(i)].append((i,p['tick']))
 def trim(vals):
  first={}
  for i,t in vals:first[i]=min(first.get(i,t),t)
  kids={j:(rec['parent'],rec['birth']) for j,rec in enumerate(r1) if rec['species']=='Seed'and rec['parent']in first and rec['birth']>first[rec['parent']]}
  return dict(realN1Payments=len(vals),uniqueOwners=len(first),uniqueOwnersLaterCreditedDirectSeed=len({i for i,t in kids.values()}),uniqueLaterTrueSeeds=len(kids),firstPaymentTicksByOwner=first)
 out[scene]=dict(rootOnlyActualTerminalTrialFileSHA256=s0,secondReserveActualTerminalTrialFileSHA256=s1,sharedLifetimePhases=ph,whole42dPaidByOwnerAgeGrouped=[dict(group=g,ageAtActualPaidReceipt=k,**trim(v))for(g,k),v in sorted(ages.items())],within136Ticks= {k:trim(v)for k,v in young.items()})
print(json.dumps(dict(definitions='Actual normal-lifespan maternal windows; same mother and identical birth tick are coincidences of receipts, not matched descendant identities. Payment ages use actual tracked owner birth, not presumed cell-stage. Later means strictly greater tick through D42 and may include several seeds; each owner and distinct seed counted once within each reported group, never sum overlapping bins. Not causal.',scenes=out),indent=2))
