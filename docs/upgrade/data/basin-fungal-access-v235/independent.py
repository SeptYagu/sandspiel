#!/usr/bin/env python3
"""Separate per-founder and pooled sample statistics; no fit or lifetime acceptance."""
import collections,json,statistics,sys
from pathlib import Path

p=Path(sys.argv[1])
tag='BASIN_JOINT_ACCESS '
founders=[json.JSONDecoder().raw_decode(l[len(tag):])[0] for l in (p/'founders.log').open() if l.startswith(tag)]
assert len(founders)==96
assert collections.Counter(r['season'] for r in founders)=={s:24 for s in range(4)}
nids=lambda rows:len({(r['season'],r['seed'],r['id']) for r in rows})
assert nids(founders)==96
# Published 18-day baseline was independently verified; the 5-day observer
# must not alter an endpoint, including those eaten at the first step interval.
gold=collections.Counter()
for l in Path(sys.argv[2]).read_text().splitlines():
 if l.startswith('FUNGUS_COLD_HOLDOUT '):
  r=json.JSONDecoder().raw_decode(l.split(' ',1)[1])[0]
  if r['habitat']==1 and r['arm']==3:
   gold.update([(r['season'],r['seed'],r['id'],r['ticks'],r['outcome'])])
assert collections.Counter((r['season'],r['seed'],r['id'],r['ticks'],r['outcome']) for r in founders)==gold
for season in [0,1,2,3,'pooled']:
 rows=[r for r in founders if season=='pooled' or r['season']==season]
 for name,slice_ in [('first_day',slice(0,1)),('later_days',slice(1,None))]:
  vals=[list(map(sum,zip(*r['days'][slice_]))) for r in rows]
  totals=list(map(sum,zip(*vals)))
  assert sum(totals[1:7])==totals[0]
  med=lambda field:statistics.median(v[field]/v[0] for v in vals if v[0]) if totals[0] else None
  print(json.dumps(dict(season=season,window=name,raw_counts=totals,founders_at_risk=sum(v[0]>0 for v in vals),
    founders_ever_food=sum(v[7]>0 for v in vals),founders_ever_joint=sum(v[6]>0 for v in vals),
    founders_ever_soil_bridge=sum(v[8]>0 for v in vals),median_joint_fraction=med(6),
    median_wet_only_fraction=med(3)),sort_keys=True))
