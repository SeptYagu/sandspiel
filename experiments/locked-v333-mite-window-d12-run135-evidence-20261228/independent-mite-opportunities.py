#!/usr/bin/env python3
"""Native prefix versus local original direct, then independent unique-mite/unique-slot and genuine funding analysis. No simulated outcomes."""
import json,sys,collections
from pathlib import Path
p,old=map(Path,sys.argv[1:3]);CUT=116399;B=97199
def rows(p,n):return [json.loads(s)for s in(p/n).read_text().splitlines()]
def arr(p):
 z=json.loads((p/'actual-terminal-trial.json').read_text());assert z['cooldown']==0 and not z['rest']and not z['no_expiry'];return z['records']
def c4(EWN):return EWN[0]>=72 and EWN[1]>0 and EWN[2]>0
r,ref=arr(p),arr(old);assert 0<len(r)<len(ref)
states=[z for z in rows(p,'actual-native-lineage.ndjson')if z['kind']in ('actual-native-D0','actual-native-day','actual-native-D1-observer-off')];assert len(states)==14;assert states==[z for z in rows(old,'actual-native-lineage.ndjson')if z['kind']in ('actual-native-D0','actual-native-day','actual-native-D1-observer-off')and z['physical']['tick']<=CUT]
pp=rows(p,'actual-organic-payment-days.ndjson');assert pp==rows(old,'actual-organic-payment-days.ndjson')[:12]
vt=['species','arrival','parent','birth'];deads=0;assert not any(v['birth']<=CUT for v in ref[len(r):])
for i,(a,b)in enumerate(zip(r,ref)):
 assert a['birth']<=CUT and all(a[k]==b[k]for k in vt)
 if b['finish'] and b['finish'][0]<=CUT:
  assert a==b;deads+=1
 else:assert a['finish']is None
# Every counted event group must originate from a real visited animal.
groups=collections.defaultdict(list)
for z in rows(p,'actual-window-decisions.ndjson'):
 for v in z['events']:groups[v['tick'],v['owner']].append(v)
who=collections.defaultdict(set);counts=collections.Counter();groupsByDate=collections.defaultdict(collections.Counter);pregroups=collections.Counter();preowners=collections.defaultdict(set);resourceT=collections.Counter();rOwners=collections.defaultdict(set);union=set();births={}
for (t,i),v in groups.items():
 stage={z['stage']:z for z in v};en=stage['enter'];assert en['owner']==i and en['EWN'][0]>0 and r[i]['species']=='Mite';assert (B<t<=CUT)
 lab='other'
 if 'decision'in stage:
  d=stage['decision'];a=d['data'];e,w,n=d['EWN'];bio=tuple(k for k,on in [('maturity',not a['mature']),('temperature',not a['temperatureEligible']),('energy',e<72),('water',w==0),('mineral',n==0)]if on)
  assert a['ready']==(not bio) and a['scheduled']==a['ready']
  bk=('supported'if a['targets']else'no-target')+';'+(','.join(bio)if bio else 'all-biology-eligible')
  resourceT[bk]+=1;rOwners[bk].add(i)
  if bio:lab='biology-blocked'
  elif 'passed-original-draw'not in stage:lab='eligible-random-not-admitted'
  elif 'real-child'not in stage:assert a['targets']==0;lab='original-draw-accepted-no-target'
  else:
   c=stage['real-child'];j=c['data']['child'];s=int(w>=2);assert j not in births and r[j]['parent']==i and r[j]['birth']==t and not r[j]['arrival']
   assert c['EWN']==[e-36,w-s,n-1] and c['data']['childEWN']==[35,s,0];births[j]=i;lab='real-birth'
 elif 'paid-food'in stage:
  lab='eating-preemption';z=stage['paid-food'];f=stage['selected-food']['data']['species'];prekey=f'food{f}/'+('mature'if en['data']['mature']else'nonmature')+'/'+('post-EWN-ready'if c4(z['EWN'])else'post-EWN-short')
  pregroups[prekey]+=1;preowners[prekey].add(i)
 elif 'real-flee'in stage:lab='actual-flight'
 elif 'post-maintenance'in stage and stage['post-maintenance']['data']['resting']:lab='resting'
 else:lab='exited-before-post-maintenance'
 counts[lab]+=1;who[lab].add(i);groupsByDate[str((t-1199+9599)//9600)][lab]+=1;union.add(i)
actual={i:x['parent']for i,x in enumerate(r)if x['species']=='Mite' and x['parent']is not None and B<x['birth']<=CUT};assert actual==births
def combined(counts,who):return {k:{'actualSlots':v,'distinctRealMites':len(who[k])}for k,v in counts.items()}
print(json.dumps(dict(allFullOriginalObservationRowsDirectlyEqual=len(states),exactOriginalPaymentIntervals=len(pp),allOriginalBirthParentAndDeathtimeIdentities=len(r),entireFinalRecordsOfAlreadyDeadExactlyEqual=deads,actualUpdateClockSlots=len(groups),actualDistinctOwners=len(union),actualDecisionPaths=combined(counts,who),actualByDay=groupsByDate,actualReachedDecisionCrossClassifiedByAvailableSupportedTargetAndMissingGates=combined(resourceT,rOwners),actualFoodWhichPreemptsBreeding=combined(pregroups,preowners),actualPaidChildren=len(births),directPhysicalFundedParents=len(set(births.values())),scope='Multiple resource gates and repeated slots, not counts of extra possible births. Every paid birth agrees with its original physical individual and actual E/W/N split.'),indent=2))
