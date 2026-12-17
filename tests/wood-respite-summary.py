import sys,json,collections,statistics
from pathlib import Path
root=Path(sys.argv[1]); raw=root.read_text().splitlines()
def rows(tag):
 return [json.JSONDecoder().raw_decode(s[len(tag):])[0] for s in raw if s.startswith(tag)]
def key(r): return tuple(r[k] for k in ('habitat','season','seed','arm'))
found=rows('FUNGUS_COLD_HOLDOUT '); live=rows('SENESCENT_FUNGUS_OTHER '); other=rows('FUNGUS_OTHER ')
assert len(found)==768 and len(live)==len(other)==192
assert len(set(key(r)+(r['id'],) for r in found))==768
L={key(r):r for r in live};O={key(r):r for r in other};assert len(L)==len(O)==192 and set(L)==set(O)
assert all(r['discounted_pulses']==0 for r in live if r['arm']<4)
HOLDOUT = (257, 263, 269, 271, 277, 281)
DAYS = 18
DAY_TICKS = 9600
expected = {(h, s, seed, arm) for h in range(2) for s in range(4)
            for seed in HOLDOUT for arm in (2,3,4,5)}
assert set(L) == set(O) == expected
assert collections.Counter(key(r) for r in found) == {k:4 for k in expected}
cohorts = collections.defaultdict(dict)
for r in found:
 h, season, seed, arm = key(r)
 assert 0 <= r['ticks'] <= DAYS * DAY_TICKS
 assert r['censored'] == (r['outcome'] == 'censored')
 if r['censored']: assert r['ticks'] == DAYS * DAY_TICKS
 if arm in (3,5): assert r['outcome'] != 'Expired'
 cohorts[h,season,seed,r['id']][arm]=r
assert len(cohorts) == 192 and all(set(g)=={2,3,4,5} for g in cohorts.values())
for k, row in L.items():
 assert row['discounted_pulses'] >= 0
 for r in row['founders']:
  assert 0 <= r['ticks'] <= DAYS * DAY_TICKS
  if r['outcome'] is None: assert r['ticks'] == DAYS * DAY_TICKS
  if k[-1] in (3,5): assert r['outcome'] != 'Expired'
print(json.dumps({'total_eligible_discount_pulses':sum(r['discounted_pulses'] for r in live)}))
def stats(r,f=None):
 if not r:return [0,None,0]
 return [len(r),round(statistics.mean(x['ticks'] for x in r)/9600,4),sum(f(x) for x in r) if f else 0]
for h in range(2):
 for season in range(4):
  table={}
  for arm in (2,3,4,5):
   F=[r for r in found if (r['habitat'],r['season'],r['arm'])==(h,season,arm)]
   ls=[r for r in live if (r['habitat'],r['season'],r['arm'])==(h,season,arm)]
   assert len(F)==24 and len(ls)==6
   table[arm]={"fungus":stats(F,lambda r:r['censored']),"discounted_worlds":sum(x['discounted_pulses']>0 for x in ls),
       "buds":sum(O[key(x)]['offspring'] for x in ls),"arrivals":sum(O[key(x)]['arrivals'] for x in ls),
       "coexist":sum(all(x['living']) for x in ls)}
   for species in ('Mite','Predator'):
    table[arm][species]=stats([f for x in ls for f in x['founders'] if f['species']==species],lambda r:r['outcome'] is None)
  totals={arm:sum(r['ticks'] for r in found if
         (r['habitat'],r['season'],r['arm'])==(h,season,arm)) for arm in (2,3,4,5)}
  # Integer gate comparisons, before display rounding. Ratios and endpoint differences
  # are observational when any subjects are censored.
  print(json.dumps({"habitat":h,"season":season,"arms":table,
      "candidate_18d_above_4_125":totals[5]>=24*39600,
      "candidate_18d_ratio_at_least_120_percent":5*totals[5]>=6*totals[4],
      "cohort_total_ticks":totals},sort_keys=True))

