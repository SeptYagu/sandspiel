import sys,json,collections,hashlib,statistics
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
# Preserve the previously measured exact endpoints in the test switch-off arms.
p=Path('untreated-oracle.log')
with p.open('w') as out:
 for tag,rr in [('FUNGUS_COLD_HOLDOUT ',found),('FUNGUS_OTHER ',other)]:
  for r in rr:
   if r['arm']<4:out.write(tag+json.dumps(r)+'\n')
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
  print(json.dumps({"habitat":h,"season":season,"arms":table},sort_keys=True))
