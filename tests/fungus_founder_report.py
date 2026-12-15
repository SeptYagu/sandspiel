"""Reduce a completed, test-only GitHub Actions fungus screen."""
import json, sys
from collections import defaultdict
seeds={16,31,73,127,191}
groups=defaultdict(dict)
for line in open(sys.argv[1]):
 marker='FUNGUS_FOUNDER '
 if marker not in line: continue
 try: record=json.JSONDecoder().raw_decode(line.split(marker,1)[1])[0]
 except ValueError: continue
 h,season,arm=(record[x] for x in ('habitat','season','arm'))
 seed=record['seed']
 assert h in {0,1} and season in range(4) and arm in {0,1} and seed in seeds
 id=record['id']
 cohort=groups[h,season,arm,seed]
 assert id not in cohort and isinstance(record['censored'],bool)
 assert 0<=record['ticks']<=14*9600
 if record['censored']: assert record['ticks']==14*9600
 cohort[id]=record
assert len(groups)==80
for h in range(2):
 for s in range(4):
  arms=[]
  for seed in seeds:
   assert set(groups[h,s,0,seed])==set(groups[h,s,1,seed])
  for a in range(2):
   allrows=[r for seed in seeds for r in groups[h,s,a,seed].values()]
   assert len(allrows)==20 and all(len(groups[h,s,a,seed])==4 for seed in seeds)
   total=sum(r['ticks'] for r in allrows); alive=sum(r['censored'] for r in allrows)
   arms.append((total,alive))
  (normal,nalive),(extended,ealive)=arms
  design=extended>=20*39600
  status='normal denominator censored' if nalive else (
      'subgroup lower-bound passes' if 5*extended>=6*normal and design and ealive else
      'subgroup passes' if 5*extended>=6*normal and design else
      'age-off bound unresolved' if ealive else 'subgroup below target')
  print(json.dumps(dict(habitat=h,season=s,n=20,normal_days=normal/192000,
    disabled_days=extended/192000,normal_censored=nalive,disabled_censored=ealive,
    design_floor_met_by_bound=design,status=status)))
