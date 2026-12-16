import collections,hashlib,json,statistics,sys
from pathlib import Path
prefix='BASIN_SLOW_LITTER '
decoder=json.JSONDecoder()
rows=[decoder.raw_decode(line[len(prefix):])[0] for line in Path(sys.argv[1]).read_text().splitlines() if line.startswith(prefix)]
key=lambda r:tuple(r[k] for k in ('season','seed','off','arm'))
lookup={key(r):r for r in rows}
seeds=[257,263,269,271,277,281]
assert len(rows)==len(lookup)==192
assert set(lookup)=={(s,e,o,a) for s in range(4) for e in seeds for o in (False,True) for a in (0,1,3,4)}
old=[]
for r in rows:
 assert r['initial']==lookup[key(r)[:3]+(0,)]['initial']
 assert len(r['fungi'])==len(r['days'])==len(r['first_last_feed'])==4
 assert len(r['animals'])==5 and len(r['coexist'])==3
 if r['arm']==0:
  for i,f in enumerate(r['fungi']):
   old.append([r['season'],r['seed'],r['off'],i,f['id'],f['ticks'],f['cause'],r['days'][i],r['first_last_feed'][i]])
assert hashlib.sha256(json.dumps(sorted(old),separators=(',',':')).encode()).hexdigest()=='3659e35ea3754b88b462274faf5978f9f3f6b2473553c69187d51ee74ef6a7ed'

reference=sorted([x for x in rows if x['arm'] in (0,1)],key=key)
assert len(reference)==96
assert hashlib.sha256(json.dumps(reference,sort_keys=True,separators=(',',':')).encode()).hexdigest()=='6d78f00595bb4aa52cfffa51b0b92df8d55d134a20079591832315d1ba93c296'
for s in range(4):
 for o in (False,True):
  for a in (0,1,3,4):
   arm=[lookup[(s,i,o,a)] for i in seeds]
   def stats(spec):
    rs=[x for r in arm for x in r['fungi']+r['animals'] if x['species']==spec]
    bs=[x for r in arm for x in lookup[key(r)[:3]+(0,)]['fungi']+lookup[key(r)[:3]+(0,)]['animals'] if x['species']==spec]
    assert [x['id'] for x in rs]==[x['id'] for x in bs]
    dif=[x['ticks']-y['ticks'] for x,y in zip(rs,bs)]
    return {'n':len(rs),'lower_days':statistics.mean(x['ticks']/9600 for x in rs),
            'mean_paired_days':statistics.mean(dif)/9600,
            'paired_improved':sum(x>0 for x in dif),'paired_worse':sum(x<0 for x in dif),
            'cause':dict(collections.Counter(x['cause'] for x in rs))}
   v=[x for r in arm for x in r['first_last_feed']]
   print(json.dumps({'season':s,'off':o,'arm':a,
    'founders':{s:stats(s) for s in ['Fungus','Mite','Predator']},
    'coexist_days_5_10_18':[sum(r['coexist'][i] for r in arm) for i in range(3)],
    'fed_by_day_one':sum(f is not None and f<=9600 for f,l in v),
    'fed_after_day_one':sum(l is not None and l>9600 for f,l in v),
    'maintenance_paid':sum(day[15] for r in arm for individual in r['days'] for day in individual)},sort_keys=True))
