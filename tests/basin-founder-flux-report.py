#!/usr/bin/env python3
"""Verify observer parity endpoints before reporting actual digestive events."""
import collections,hashlib,json,statistics,sys
from pathlib import Path
TICKS=9600
SEEDS=(257,263,269,271,277,281)
FIELDS=('updates','eligible_temp','reserve_water','water_source','wood_present','organic_present',
        'soil_drink','litter_drink','liquid_drink','vapor','wood_digests','wood_credited',
        'litter_digests','litter_credited','maintenance_requested','maintenance_paid','colonize_cost','bud_cost')
def parse(path,prefix):
    d=json.JSONDecoder()
    return [d.raw_decode(line[len(prefix):])[0] for line in Path(path).read_text().splitlines()
            if line.startswith(prefix)]
def group(p):return tuple(p[k] for k in ('season','seed','off','layout'))
a=parse(sys.argv[1],'BASIN_FUNGUS_FLUX ')
# Actions 49717624556 (source 2e910551), verified exact normalized
# endpoints for both matched layouts. The old raw log is not copied into
# the test branch; it can be independently normalized from the artifact.
seen={(*group(r),r['ord'],r['id'],r['ticks'],r['cause']) for r in a}
assert len(a)==len(seen)==384
endpoint_sha=hashlib.sha256(json.dumps(sorted(seen),separators=(",",":")).encode()).hexdigest()
assert endpoint_sha=="aa22cb619827c8cc763fb1319ae0633ee9e9efd49317db22f0570c9e0f50b0ee",endpoint_sha
assert {(*group(r),r['ord']) for r in a}=={
    (season,seed,off,layout,i) for season in range(4) for seed in SEEDS for off in (False,True)
    for layout in (0,3) for i in range(4)}
div=lambda x,y:x/y if y else None
states=collections.defaultdict(set)
for r in a:
    states[group(r)].add(r['state'])
    assert len(r['days'])==18
    for row in r['days']:
        assert len(row)==len(FIELDS) and all(isinstance(n,int) and n>=0 for n in row)
        q=dict(zip(FIELDS,row))
        assert max(q[k] for k in FIELDS[1:6])<=q['updates']
        assert sum(q[k] for k in FIELDS[6:9])<=q['updates']
        assert q['wood_credited']<=26*q['wood_digests'] and q['litter_credited']<=8*q['litter_digests']
        assert q['maintenance_paid']<=q['maintenance_requested']
    acc=list(map(sum,zip(*r['days'])))
    first,last=r['first_last_feed']
    if acc[10]+acc[12]==0:assert first is None and last is None
    else:assert 0<=first<=last<=r['ticks']
assert len(states)==96 and all(len(v)==1 for v in states.values())
def summary(founders,days):
    vals=[list(map(sum,zip(*r['days'][days]))) for r in founders]
    s=dict(zip(FIELDS,map(sum,zip(*vals))))
    duration=[r['first_last_feed'][1]-r['first_last_feed'][0] for r in founders if r['first_last_feed'][0] is not None]
    return {**s,'founders_with_any_event':sum(row[10]+row[12]>0 for row in vals),
        'founders_with_credited_food':sum(row[11]+row[13]>0 for row in vals),
        'food_per_1000_updates':div(1000*(s['wood_digests']+s['litter_digests']),s['updates']),
        'feed_window_median_days_all_observed':statistics.median(duration)/TICKS if duration else None,
        'nominal_food_not_credited':26*s['wood_digests']+8*s['litter_digests']-s['wood_credited']-s['litter_credited']}
for q in range(4):
 for expiry in (False,True):
  for l in (0,3):
   rr=[r for r in a if (r['season'],r['off'],r['layout'])==(q,expiry,l)]
   assert len(rr)==24
   print(json.dumps({'season':q,'off':expiry,'layout':l,'first_day':summary(rr,slice(0,1)),
         'days_2_to_5':summary(rr,slice(1,5)), 'days_6_to_18':summary(rr,slice(5,18))},sort_keys=True))
