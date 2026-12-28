"""Verify full frozen original prefixes before using any additional passive native decision. All biological outcomes allowed."""
import json,sys,hashlib,collections
from pathlib import Path
p=Path(sys.argv[1]);arm=sys.argv[2];cut=116399;base=97199;ref=json.loads(Path(sys.argv[3]).read_text())[arm]
def rd(n):return [json.loads(x)for x in(p/n).read_text().splitlines()]
def h(v):return hashlib.sha256(json.dumps(v,sort_keys=True,separators=(',',':')).encode()).hexdigest()
full=rd('actual-native-lineage.ndjson');states=[z for z in full if z['kind']in('actual-native-D0','actual-native-day')];org=rd('actual-organic-payment-days.ndjson')
assert [h(z)for z in states]==ref['completeOriginalStateAndLineage']and [h(z)for z in org]==ref['completeOriginalOrganicPayments']
assert full[-1]['lastTick']==cut and full[-1]['deadline']==331200 and full[-1]['noExpiry']is False and full[-1]['individualF0']==100 and full[-1]['observerOffOnD1Exact']
R=json.loads((p/'actual-terminal-trial.json').read_text())['records']
def projection(r):return [r['species'],r['parent'],r['birth'],r['arrival'],r['finish']]
assert h([projection(r)for r in R])==ref['fullOriginalProjectedEveryPhysicalIdentity']
L=rd('actual-window-decisions.ndjson');assert len(L)==12 and not any(q['events']for q in L[:10]);ever={}; byday={};real=set()
for q in L[10:]:
 groups=collections.defaultdict(list);fate=collections.Counter();blocked=collections.Counter();reached=collections.Counter();bygen=collections.Counter()
 for z in q['events']:
  t,i,s=z['tick'],z['owner'],z['birthStamp'];assert q['startTick']<t<=q['endTick'] and base<t<=cut and t%1200==((max(s,1)-1)*37*8)%1200
  r=R[i];assert r['species']=='Mite'and r['birth']<=t<=(r['finish']or[cut])[0]
  groups[t,i].append(z)
 for (t,i),entries in groups.items():
  tags=[v['stage']for v in entries];assert tags[0]=='enter'and len(tags)==len(set(tags));m={v['stage']:v for v in entries}
  if 'real-child'in m:
   assert tags[-1]=='real-child' and 'decision'in m and 'passed-original-draw'in m
   d=m['decision'];a,w,n=d['EWN'];v=m['real-child'];j=v['data']['child'];s=int(w>=2)
   assert R[j]['species']=='Mite' and R[j]['parent']==i and R[j]['birth']==t and not R[j]['arrival']
   assert v['EWN']==[a-36,w-s,n-1]and v['data']['childEWN']==[35,s,0]and d['data']['targets']>0
   assert j not in real;real.add(j)
  if 'selected-food'in m:assert tags[-1]=='paid-food'and tags[-2]=='selected-food' and 'decision'not in m
  if 'real-flee'in m:assert tags[-1]=='real-flee' and 'decision'not in m
  if 'passed-original-draw'in m:
   assert m['decision']['data']['scheduled'] and ('real-child'in m)==(m['decision']['data']['targets']>0)
  outcome=None
  if 'decision'in m:
   v=m['decision'];d=v['data'];e,w,n=v['EWN'];assert d['generous']and d['paced'];dets=[not d['mature'],not d['temperatureEligible'],e<72,w==0,n==0];assert d['scheduled']==d['ready']==(not any(dets));labels=['maturity','temperature','energy','water','mineral']
   g=','.join(k for k,o in zip(labels,dets)if o)or'eligible';blocked[g]+=1;reached['withTarget'if d['targets']else'withoutTarget']+=1
   if any(dets):outcome='physiology'
   elif 'passed-original-draw'not in m:outcome='original-random-draw-not-admitted'
   elif 'real-child'not in m:outcome='passed-original-draw-no-valid-target'
   else:outcome='paid-real-child'
  elif 'selected-food'in m:outcome='actual-food-and-return'
  elif 'real-flee'in m:outcome='actual-flight-return'
  elif 'post-maintenance'not in m:outcome='ended-before-after-maintenance'
  else:assert m['post-maintenance']['data']['resting'];outcome='resting-return'
  fate[outcome]+=1;ever.setdefault(i,set()).add(outcome)
  r=R[i];gen=0
  while r['parent']is not None:gen+=1;r=R[r['parent']];assert r['species']=='Mite'
  assert r['arrival'];bygen[str(gen)+'/'+outcome]+=1
 assert sum(fate.values())==len(groups)
 byday[str((q['endTick']-1199)//9600)]=dict(nativeClockReachedIndividualSlots=len(groups),uniqueOwners=len({i for t,i in groups}),outcomes=fate,actualBroodStageSpecificBlockerCombination=blocked,actualAdjacentSupportedAndSafeEmptyTargets=reached,outcomesByGenuineGeneration=bygen)
children={i for i,r in enumerate(R)if r['species']=='Mite'and r['parent']is not None and base<r['birth']<=cut}
assert children==real and h(sorted(children))==ref['realChildIDsAcrossWindow']and len(children)==ref['numRealChildren']
print(json.dumps(dict(arm=arm,actualOriginalSamplesAndCompletePedigreePrefixExact=True,originalRun=ref['run'],allRealPaidChildrenInWindowAccounted=len(real),actualUniqueWindowOwners=len(ever),byDay=byday,scope='No nonsampled clock/individual permits inference; exact executed original decisions, coupled multiple blockers not separable causes. Not a new ecology policy.'),indent=2))
