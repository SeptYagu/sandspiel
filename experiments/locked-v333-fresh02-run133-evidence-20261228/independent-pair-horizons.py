#!/usr/bin/env python3
"""Direct no-counterfactual analysis on both complete native Trial arrays; no production claims."""
from pathlib import Path
import json,sys,collections
root,second=map(Path,sys.argv[1:3]);begin=1199;end=404399;dl=331200;D=9600
def read(path):
 path=Path(path);z=json.loads((path/'actual-terminal-trial.json').read_text());assert z['no_expiry']is False;R=z['records']
 L=[json.loads(x)for x in(path/'actual-native-lineage.ndjson').read_text().splitlines()]
 assert L[0]['kind']=='actual-native-D0'and L[-1]['deadline']==dl and L[-1]['lastTick']==end and L[-1]['individualF0']==100
 assert all(v['species']=='Plant' and v['parent']is None and v['birth']==begin and not v['arrival'] for v in R[:100])
 seed={i:v for i,v in enumerate(R)if v['species']=='Seed' and v['parent']in range(100)}
 assert {(i,s['birth'],s['parent'])for i,s in seed.items()}=={(v['seedId'],v['birthTick'],v['parentF0'])for v in L[-2]['lineage']['directF0SeedIds']}
 g1={i:v for i,v in enumerate(R)if v['species']=='Plant'and v['parent']in seed}
 assert {v['parent']for v in g1.values()}=={i for i,v in seed.items()if (v['finish']or[None,None])[1]=='Germinated'}
 assert len({v['parent']for v in g1.values()})==len(g1)
 def bounds(group):
  out={}
  for n in (1,3,7,14,21):
   t=n*D
   reached=[];died=[];unknown=[]
   for i,v in group.items():
    follow=(v['finish']or[end])[0]-v['birth'];assert follow>=0
    if follow>=t:reached.append(i)
    elif v['finish']:died.append(i)
    else:unknown.append(i)
   assert len(reached)+len(died)+len(unknown)==len(group)
   out[str(n)]=dict(confirmedReached=len(reached),actuallyDiedBeforeAge=len(died),stillAliveWithoutCompleteFollowup=len(unknown),observedCohortSize=len(group))
  return out
 return L[0],R,[(v['parent'],v['birth'])for v in seed.values()if v['birth']<=dl],bounds(g1)
baseline,r0,b0,g0=read(root);fresh,r1,b1,g1=read(second);assert baseline==fresh
ends=[[min(dl,(r['finish']or[end])[0])for r in rr[:100]]for rr in [r0,r1]]
sr=[min(a,b)for a,b in zip(*ends)]
result={}
for name,lo,hi in [('all',begin,dl),('D1–3',begin,begin+3*D),('D4–5',begin+3*D,begin+5*D),('D6–20',begin+5*D,begin+20*D),('D21–29',begin+20*D,begin+29*D),('D30–deadline',begin+29*D,dl)]:
 old,new=[],[];opair={}
 for label,rr,ss,en in [('root',r0,b0,ends[0]),('second',r1,b1,ends[1])]:
  k=collections.Counter((m,t)for m,t in ss if lo<t<=hi)
  shared=collections.Counter({(m,t):v for(m,t),v in k.items()if t<=sr[m]})
  tail=collections.Counter({(m,t):v for(m,t),v in k.items()if t>sr[m]})
  assert k==shared+tail
  mothers=collections.Counter()
  for (m,t),z in shared.items():mothers[m]+=z
  opair[label]=dict(actualSeeds=sum(k.values()),birthsInSharedParentLifetime=sum(shared.values()),birthsAfterPairedParentFinish=sum(tail.values()),motherExposureTicks=sum(max(0,min(hi,t)-lo)for t in en))
  if label=='root':old=[shared,mothers]
  else:new=[shared,mothers]
 fm=[new[1][i]-old[1][i]for i in range(100)]
 opair.update(dict(coincidentMotherBirthTickCount=sum((old[0]&new[0]).values()),sharedLifeMothersUp=sum(x>0 for x in fm),sharedLifeMothersDown=sum(x<0 for x in fm),sharedLifeMothersTied=fm.count(0),commonMothersTimeAtRiskTicks=sum(max(0,min(hi,t)-lo)for t in sr)))
 result[name]=opair
print(json.dumps(dict(seedCountsByExactSharedAndExclusiveLifeWindows=result,trueG1AllOutcomesIncludingUncertain={'root':g0,'second':g1},note='Real events of the same 100 D0 F0 only. G1 age counts include all known early deaths, even if born too late for a full observation window, and distinguish still-alive insufficient followup. Not cause, individual identity match between descendants, formal LIFE-120, or biome generalization.'),indent=2))
