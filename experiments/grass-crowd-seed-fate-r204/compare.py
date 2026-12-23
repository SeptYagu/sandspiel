from collections import Counter,defaultdict
from hashlib import sha256
from pathlib import Path
from statistics import median
import os,json,sys
DAY=9600
FENCE=28*DAY
cases=('spring-east','spring-west','autumn-east','autumn-west')
arms=('uniform3','unclustered')
labels=('ready','noBed','noWater','noMineral','temperature','cover','hazard','expiry')
below=('soil','organic','sameMotherPlant','otherPlant','seedBody','solid','water','airOrFungus','other')
base,out=map(Path,sys.argv[1:])
assert {p.name for p in base.iterdir()}=={f'r204-world-{n}-{a}' for n in cases for a in arms}
sha=lambda b:sha256(b).hexdigest()
def load(case,arm):
 p=base/f'r204-world-{case}-{arm}';hs={}
 assert (p/'source').read_text().splitlines()[0]==os.environ['GITHUB_SHA']
 for row in (p/'evidence.sha256').read_text().splitlines():
  h,n=row.split('  ./',1)
  assert n not in hs and '/' not in n and sha((p/n).read_bytes())==h
  hs[n]=h
 assert set(hs)=={f.name for f in p.iterdir() if f.is_file()}-{'evidence.sha256'}
 assert hs['Cargo.lock']=='d9da96469540b2ca4a8849c567ef226e497addfd6c091976cdddef195b525dff'
 q=json.loads((p/'native.json').read_bytes())
 assert q['case']==case and q['arm']==arm and q['normalAge'] and hs['layout.json']==q['opening']['mapLayout']
 return q

def record(q):
 ds=q['days'];t0=q['opening']['start'];m0={r[0]:r for r in q['mothers']};roots={r[1]:r for r in q['durable']}
 x={u[0]:u[1:] for u in q['seeds']};r={u['id']:u for u in q['fates']}
 assert len(r)==len(q['fates']) and len(q['mothers'])==len(m0)==100
 assert len(x)==len(q['seeds'])==ds[-1]['directSeeds'] and x.keys()<=r.keys()
 assert len(ds)==50 and all(z['day']==i and z['tick']==i*DAY+t0 and sum(z['water'])==q['budget'][0] and sum(z['minerals'])==q['budget'][1] for i,z in enumerate(ds))
 assert roots.keys()<=x.keys() and len(roots)==len(q['durable'])
 c={g:(kid,t) for kid,g,t in q['children'] if g in x}
 kept={u for u,e in roots.items() if e[4]}
 counted=Counter();routes=Counter();class_mothers=defaultdict(set);groups=Counter();group_moms=defaultdict(set);ages={'Eaten':[],'Germinated':[]}
 trace_rows=[]
 for id,(m,b,finish) in x.items():
  assert m in m0 and id>m and t0<=b<=m0[m][4]
  z=r[id];birth=z['creation'];assert (birth['id'],birth['parent'],birth['tick'])==(id,m,b) and type(birth['branch']) is bool
  route='branch' if birth['branch'] else 'atHead';routes[route]+=1
  if id in c:assert c[id][0]>id and finish==[c[id][1],'Germinated']
  if id in roots:
   assert id in c and roots[id][2]==c[id][1] and 7*DAY<=roots[id][3]-roots[id][2]<8*DAY
  assert len(z['gates'])==len(z['single'])==len(labels) and len(z['routes'])==3 and len(z['visibleBelow'])==len(below)
  assert sum(z['gates'])==sum(z['routes'][:2]) and sum(z['visibleBelow'])==z['routes'][0]
  assert sum(z['single'])+z['mixed']+z['gates'][0]==sum(z['gates'])
  end,kind=finish if finish else (t0+49*DAY,'unendedBy49');assert b<=end<=t0+49*DAY
  counted[kind]+=1
  if kind in ages:ages[kind].append(end-b)
  if z['first'] is None:
   assert z['last'] is None and not sum(z['routes']) and z['firstReady'] is None
  else:
   assert b<=z['first']<=z['last']<=end and z['last']-b<FENCE
  rr=z['firstReady'];ld=z['lastReady']
  if rr is not None:assert z['gates'][0]>0 and z['first']<=rr<=ld<=z['last']
  else:assert ld is None and not z['gates'][0]

  if kind!='Eaten':continue
  within=end-b<FENCE
  covered=within and z['first'] is not None and z['first']<=b+16 and z['last']>=end-16 and z['maxGap']<=32
  if rr is not None:
   group='experiencedNativeReady'
  elif not within:
   group='eatenAfter28DayRiskWindow'
  elif covered:
   group='noObservedNativeReadyCovered'
  else:
   group='noObservedNativeReadyCoverageGap'
  groups[group]+=1;group_moms[group].add(m)
  if kind=='Eaten' and (end-b)<7*DAY:counted['eatenWithinOwn7']+=1
  winning='none'
  if covered and rr is None:
   n=sum(z['gates'])
   strong=[k for k,v in enumerate(z['single']) if k>0 and v*5>=n*3 and v>0]
   assert len(strong)<=1
   if strong:
    k=strong[0];winning=labels[k]
    if winning=='noBed':
     visible=z['routes'][0]
     body=[i for i,v in enumerate(z['visibleBelow']) if v*2>visible]
     if body:winning+=':'+below[body[0]]
   elif z['routes'][2]>sum(z['routes'][:2]):
    winning='closedBankDominant'
   else:winning='mixedOrUnattributed'
   class_mothers[winning].add(m)
  trace_rows.append([id,m,b,end,route,group,winning])
 assert groups.total()==counted['Eaten']
 kinds=Counter(z[6] for z in trace_rows if z[5]=='noObservedNativeReadyCovered')
 spring_gate={k:[v,len(class_mothers[k])] for k,v in sorted(kinds.items()) if k not in ('mixedOrUnattributed','none') and v>=10 and len(class_mothers[k])>=5}
 return dict(case=q['case'],arm=q['arm'],trueSeeds=len(x),actualByRoute=dict(routes),actualFates=dict(counted),
  nativeEatenGrouping=dict(groups),eatenMothersByGroup={k:len(v) for k,v in group_moms.items()},
  coveredNoReadyDominantConstraints={k:[v,len(class_mothers[k])] for k,v in sorted(kinds.items())},
  prospectiveBroadMechanismGroups=spring_gate,actualRootsAt7=len(roots),actualEdibleAt7=len(kept),
  actualGerminatedThroughDay42=sum(t<=t0+42*DAY for _,t in c.values()),
  knownMedianOutcomeAgeTicks={k:median(v) if v else None for k,v in ages.items()},
  trackedActualEatenSeedProvenance=trace_rows)

rows=[record(load(n,a)) for n in cases for a in arms]
spring=[z for z in rows if z['case'].startswith("spring") and z['arm']=='unclustered']
assert len(spring)==2
can=set(spring[0]['prospectiveBroadMechanismGroups']).intersection(spring[1]['prospectiveBroadMechanismGroups'])
valid=all(2*z['nativeEatenGrouping'].get('noObservedNativeReadyCovered',0)>z['actualFates'].get('Eaten',0) for z in spring)
result=dict(status='R204_OBSERVED_COMMON_PHYSICAL_RISK_REQUIRES_SEPARATE_CAUSAL_TEST' if valid and can else 'R204_NO_COMMON_COVERED_PRE_FEEDING_RISK',
    possibleCommonGroups=sorted(can) if valid else [],observationalOnly=True,noBehaviorChange=True,requiresIndependentR203Parity=True,
    noCausalityOrDeployment=True,report=rows)
out.write_text(json.dumps(result,sort_keys=True,indent=2)+"\n")
print(result['status'])
