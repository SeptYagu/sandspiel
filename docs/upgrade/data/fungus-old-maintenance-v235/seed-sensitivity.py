#!/usr/bin/env python3
"""Audit preregistered seed balance and threshold sensitivity, not a lifetime acceptance."""
import collections
import json
import sys
from pathlib import Path

DAY = 9600
GATE = 39600
SEEDS = (257, 263, 269, 271, 277, 281)
raw = Path(sys.argv[1])/'founders.log'
decoder=json.JSONDecoder()
totals = collections.Counter()
counts = collections.Counter()
censored = collections.Counter()
for line in raw.open(encoding='utf-8'):
    if not line.startswith('FUNGUS_COLD_HOLDOUT '):
        continue
    row = decoder.raw_decode(line.split(' ',1)[1])[0]
    key = tuple(row[k] for k in ('habitat','season','seed','arm'))
    totals[key] += row['ticks']
    counts[key] += 1
    censored[key] += int(row['censored'])
assert counts == {(h,q,s,a):4 for h in (0,1) for q in range(4) for s in SEEDS for a in (2,3,4,5)}, counts
for h in (0,1):
    for q in range(4):
        def group(seeds,a):
            return sum(totals[h,q,s,a] for s in seeds)
        subsets = [SEEDS[:i]+SEEDS[i+1:] for i in range(len(SEEDS))]
        ready = [(group(xs,5) >= len(xs)*4*GATE, 5*group(xs,5) >= 6*group(xs,4)) for xs in subsets]
        print(json.dumps({
          'habitat':h,'season':q,'seeds':SEEDS,
          'per_seed_18d_off_delta_days':[(totals[h,q,s,5]-totals[h,q,s,3])/(4*DAY) for s in SEEDS],
          'leave_one_out_above_4_125':sum(g[0] for g in ready),
          'leave_one_out_ratio_at_least_120pct':sum(g[1] for g in ready),
          'leave_one_out_both_bars':sum(all(g) for g in ready),
          'leave_one_out_candidate_18d_day_bounds':[min(group(xs,5) for xs in subsets)/(20*DAY),max(group(xs,5) for xs in subsets)/(20*DAY)],
          'censored_18d_by_arm':{a:sum(censored[h,q,s,a] for s in SEEDS) for a in (2,3,4,5)},
          'note':'18-day observed window; censored means are lower bounds and ratios are descriptive; leave-one-out is a sensitivity check, not a confidence interval'
        },sort_keys=True))
