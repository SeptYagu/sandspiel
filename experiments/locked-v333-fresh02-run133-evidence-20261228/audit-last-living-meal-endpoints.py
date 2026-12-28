#!/usr/bin/env python3
"""Actual last tissue of eaten F0/G1 from complete original Trial. The consumer is not present in these records, so these are only food-side eligibility bounds, not successful or predicted bites."""
from pathlib import Path
import json,sys,collections
P=Path(sys.argv[1]);R=json.loads((P/'actual-terminal-trial.json').read_text())['records']
def g(i,r):
 if i<100:return 'F0'
 p=r['parent']
 if r['species']=='Plant' and p is not None and R[p]['species']=='Seed'and R[p]['parent']in range(100):return 'G1'
 return None
out={}
for group in ('F0','G1'):
 selected=[(i,r)for i,r in enumerate(R)if g(i,r)==group]; eaten=[(i,r)for i,r in selected if (r['finish']or[0,None])[1]=='Eaten']
 bins=collections.Counter(); ids={};mining=collections.Counter()
 for i,r in eaten:
  site,cell,temp=r['endpoint'];assert cell['species']=='Plant'and r['finish'][0]>=r['birth']
  e,w,n=cell['ra'],cell['rb']&15,cell['rb']>>4
  band='E_23_45'if 23<=e<46 else 'E_le22'if e<23 else 'E_ge46';bins[band]+=1
  mining[(band,'Wplus'if w>0 else 'W0','Nplus'if n>0 else 'N0')]+=1
  ids[i]=dict(tick=r['finish'][0],ageTicks=r['finish'][0]-r['birth'],energy=e,water=w,storedN=n,site=site)
 assert sum(bins.values())==len(ids)
 out[group]=dict(cohortSize=len(selected),actuallyEatenLastTissue=len(ids),foodEnergyBands={k:bins[k]for k in ('E_le22','E_23_45','E_ge46')},foodWAndNByEnergy=[(*k,v) for k,v in sorted(mining.items())],actuallyEatenUnderHalfDay=sum(v['ageTicks']<4800 for v in ids.values()),foodEnergyRangeAndActuallyEatenUnderHalfDay=sum(v['ageTicks']<4800 and 23<=v['energy']<46 for v in ids.values()),note='Final tissue cell at actual true owner death. No eater, no inferred water/mineral, no claim the optional paid grazing rule would operate or save this mother.')
print(json.dumps(out,indent=2))
