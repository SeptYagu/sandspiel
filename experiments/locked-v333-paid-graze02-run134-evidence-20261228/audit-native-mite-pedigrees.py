#!/usr/bin/env python3
"""Reconstruct every actual mite parent from four complete field Trials, not an injected 100-mother trial. No new simulation."""
import json,collections,sys
from pathlib import Path
DAY=9600;END=404399
def load(p):
 p=Path(p);raw=json.loads((p/'actual-terminal-trial.json').read_text());assert raw['no_expiry']is False
 R=raw['records'];who={i:r for i,r in enumerate(R)if r['species']=='Mite'};kids=collections.defaultdict(list);root={};gen={};coh=collections.defaultdict(list);born={}
 for i,r in who.items():
  q=r['parent'];assert r['birth']<=END
  if q is None:
   assert r['arrival'];root[i]=i;gen[i]=0
  else:
   assert not r['arrival']and q in who and q<i and who[q]['birth']<=r['birth']<=(who[q]['finish']or[END])[0]
   root[i]=root[q];gen[i]=gen[q]+1;kids[q].append(i)
  coh[root[i]].append(i);born[i]=r['birth']
 def one(arr):
  S=set(arr);lens=[len(kids[i])for i in arr];fates=collections.Counter((who[i]['finish']or[END,'living'])[1]for i in arr);tally=collections.Counter()
  for i in arr:
   r=who[i];t=(r['finish']or[END])[0]-r['birth'];assert t>=0
   for h in [1,3,5,7]:
    if t>=h*DAY:tally[str(h)+'dReached']+=1
    elif r['finish']:tally[str(h)+'dDiedEarlier']+=1
    else:tally[str(h)+'dStillLiveShortFollowup']+=1
   if r['finish']and r['finish'][1]=='Exhausted':
    j,c,k=r['endpoint'];assert c['species']=='Mite';tally['finalExhaustedN0']+=int(c['rb']>>4==0);tally['finalExhaustedW0']+=int(c['rb']&15==0)
  for i in arr:
   assert who[i]['last_brood']==max((born[j]for j in kids[i]),default=None)
  return dict(individuals=len(arr),actualBreedingParents=sum(v>0 for v in lens),actualDirectChildren=sum(lens),maxActualChildrenFromOne=max(lens,default=0),actualParentsByChildren=dict(sorted(collections.Counter(lens).items())),actualTerminalFates=fates,actualSurvivalAndFinalReserves=tally)
 arrivals=[i for i in who if gen[i]==0];assert arrivals and len(who)-len(arrivals)==sum(len(v)for v in kids.values())
 early=sorted(arrivals,key=lambda i:(born[i],i));f=early[0];assert sum(born[i]==born[f]for i in early)==1
 table={str(g):one([i for i in who if gen[i]==g])for g in range(max(gen.values())+1)}
 assert sum(v['individuals']for v in table.values())==len(who)
 assert sum(v['actualDirectChildren']for v in table.values())==len(who)-len(arrivals)
 for g in range(max(gen.values())):assert table[str(g)]['actualDirectChildren']==table[str(g+1)]['individuals']
 def fam(i):return dict(birth=born[i],directChildren=len(kids[i]),realDescendantsExcludingImmigrant=len(coh[i])-1,deepestGeneration=max(gen[j]for j in coh[i]),descendantsD42Alive=sum(who[j]['finish']is None for j in coh[i]if j!=i))
 before=collections.Counter();aft=collections.Counter()
 for i in who:
  if gen[i]==0:continue
  window=next(k for day,k in [(3,'opening-D3'),(10,'D3-10'),(20,'D10-20'),(30,'D20-30'),(43,'D30-42')]if born[i]<=1199+day*DAY)
  before[window]+=1
  if root[i]==f:aft[window]+=1
 snapshots=[json.loads(x)for x in(p/'actual-native-lineage.ndjson').read_text().splitlines()];snap={v['physical']['tick']:v['physical']['stats'][15]for v in snapshots if v['kind']in('actual-native-D0','actual-native-day')}
 daily=[];prevLive=0
 for day in range(1,43):
  b,e=1199+(day-1)*DAY,1199+day*DAY
  live=sum(v['birth']<=e<(v['finish']or[END+1])[0] for v in who.values());assert snap[e]==live
  arr=sum(v['arrival']and b<v['birth']<=e for v in who.values());child=sum(v['parent']is not None and b<v['birth']<=e for v in who.values());deaths=collections.Counter(v['finish'][1]for v in who.values()if v['finish']and b<v['finish'][0]<=e)
  assert prevLive+arr+child-sum(deaths.values())==live
  daily.append(dict(day=day,immigrants=arr,children=child,deaths=deaths,livingEnd=live));prevLive=live
 assert sum(v['children']for v in daily)==len(who)-len(arrivals)and sum(v['immigrants']for v in daily)==len(arrivals)
 return dict(actualDailyReconciledWithPhysicalMites=daily,miteIdentities=len(who),naturalImmigrants=len(arrivals),totalActualChildren=len(who)-len(arrivals),immigrantsWithAnyRealChildren=sum(bool(kids[i])for i in arrivals),directFromImmigrants=table['0']['actualDirectChildren'],deeperGenerations=len(who)-len(arrivals)-table['0']['actualDirectChildren'],actualBreedingIndividuals=sum(bool(kids[i])for i in who),deepestNativeGeneration=max(gen.values()),earliestUniqueImmigrant=fam(f),allRemainingImmigrantFamiliesDescendants=sum(len(coh[i])-1 for i in early[1:]),familiesByNumberOfDescendants=dict(sorted(collections.Counter(len(coh[i])-1 for i in early).items())),byParentGeneration=table,birthsByWindow=before,firstFamilyBirthsByWindow=aft)
base,new=map(load,sys.argv[1:3]);assert base['earliestUniqueImmigrant']['birth']==new['earliestUniqueImmigrant']['birth']
print(json.dumps(dict(prior=base,new=new,scope='Every actual mite parent and distinct immigrant founder; descendant figures do not establish an interaction mechanism, 100-mite-founder target, or equal lifetime opportunity. Unrelated immigrants are not artificially paired.'),indent=2))
