"""True normal-age maternal fertility with explicit physical endpoints. Endpoint root contact does not prove entire-day nutrition."""
from pathlib import Path
import sys,json,collections
P=Path(sys.argv[1]);B=1199;D=9600;DL=331200
R=json.loads((P/'actual-terminal-trial.json').read_text())['records'];allrows=[json.loads(s)for s in(P/'actual-native-lineage.ndjson').read_text().splitlines()];rows=[z for z in allrows if z['kind'] in ('actual-native-D0','actual-native-day') and z['physical']['tick']<=DL]
assert rows[0]['physical']['tick']==B and rows[-1]['physical']['tick']==DL and len(rows)==36
seed=[(i,v['parent'],v['birth'])for i,v in enumerate(R)if v['species']=='Seed'and v['parent']in range(100)and v['birth']<=DL];assert {v[0]for v in seed}=={z['seedId']for z in rows[-1]['lineage']['directF0SeedIds'] if z['birthTick']<=DL}
windows={};ac=collections.Counter();exposure=0
for a,b in zip(rows,rows[1:]):
 l,r=a['physical']['tick'],b['physical']['tick'];key=next(s for day,s in [(3,'opening–D3'),(5,'D3–5'),(10,'D5–10'),(20,'D10–20'),(30,'D20–30'),(35,'D30–normal deadline')] if r<=B+day*D)
 if key not in windows:windows[key]=collections.Counter()
 C=windows[key];counts=collections.Counter(m for i,m,t in seed if l<t<=r);al=a['lineage'];bl=b['lineage'];assert len(al['motherTissue'])==len(bl['motherTissue'])==100
 for i,rr in enumerate(R[:100]):
  assert rr['species']=='Plant'and rr['parent']is None and rr['birth']==B and not rr['arrival']
  en=rr['finish'][0] if rr['finish'] else DL
  obs=max(0,min(en,r)-l);C['motherDaysAtRiskTicks']+=obs
  C['seeds']+=counts[i]
  if en<=r:C['seedsFromMothersNotAliveAtRightEndpoint']+=counts[i]
  else:
   assert al['motherTissue'][i]>0 and bl['motherTissue'][i]>0
   bothRoots=al['motherDirectRootContactCells'][i]>0 and bl['motherDirectRootContactCells'][i]>0
   C['motherIntervalsSurvivedWithRootAtBothEndpoints']+=int(bothRoots);C['rootBothEndpointsAndNoSeedIntervals']+=int(bothRoots and not counts[i]);C['rootBothEndpointsAndOneOrMoreSeedIntervals']+=int(bothRoots and counts[i]>0);C['seedsFromRootBothEndpoints']+=int(bothRoots)*counts[i]
   C['motherIntervalsSurvivedButMissingRootAtOneOrBothEndpoints']+=int(not bothRoots);C['seedsFromMissingRootAtOneOrBothEndpoints']+=int(not bothRoots)*counts[i]
  assert counts[i]==bl['directF0SeedByMother'][i]-al['directF0SeedByMother'][i]
 for m,n in counts.items():ac[m]+=n
assert sum(ac.values())==sum(v['seeds'] for v in windows.values())==len(seed)
print(json.dumps(dict(normalAge100FounderSeeds=len(seed),mothersWithAtLeastTenSeeds=sum(ac[i]>=10 for i in range(100)),mothersWithZeroSeeds=sum(ac[i]==0 for i in range(100)),maxSingleMother=max(ac.values(),default=0),actualFounderSeedDistribution=dict(sorted(collections.Counter(ac[i]for i in range(100)).items())),actualWindowOutcomes=windows,qualification='No daily snapshot gives continuous root contact, shoot hydration, adequate mineral, recipient room, or causal threshold. Counts are founder IDs, not total grass.'),indent=2))
