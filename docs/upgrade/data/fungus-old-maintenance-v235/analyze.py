#!/usr/bin/env python3
import collections,hashlib,json,statistics,sys
from pathlib import Path

root=Path(sys.argv[1])
log=root/'founders.log'
decoder=json.JSONDecoder()
def load(tag):
 rows=[]
 with log.open() as f:
  for line in f:
   if line.startswith(tag+' '): rows.append(decoder.raw_decode(line[len(tag)+1:])[0])
 return rows
f=load('FUNGUS_COLD_HOLDOUT')
o=load('FUNGUS_OTHER')
a=load('SENESCENT_FUNGUS_OTHER')
assert(len(f),len(o),len(a))==(768,192,192)
def key(row):return tuple(row[k] for k in ('habitat','season','seed','arm'))
uniq=lambda data,k: len(set(map(k,data)))==len(data)
assert uniq(f,lambda r:key(r)+(r['id'],)) and uniq(o,key) and uniq(a,key)
same=lambda r:(r['habitat'],r['season'],r['seed'],r['id'])
windows=collections.defaultdict(list)
for row in f:windows[same(row)].append(row)
assert all(set(v['arm'] for v in g)=={2,3,4,5} for g in windows.values())
assert len(windows)==192
assert all(x['ticks']>=0 and x['ticks']<=18*9600 for x in f)
assert all(x['outcome']!='Expired' for x in f if x['arm'] in (3,5))
assert all(x['discounted_pulses']==0 for x in a if x['arm'] in (2,3))
assert any(x['discounted_pulses']>0 for x in a if x['arm'] in (4,5))
O={key(x):x for x in o};A={key(x):x for x in a}
assert set(O)==set(A)=={key(x) for x in f}
def mean(rows):return statistics.mean(x['ticks'] for x in rows)/9600 if rows else None
def board(h,s,arm):
 sel=[x for x in f if x['habitat']==h and x['season']==s and x['arm']==arm]
 mat=[x for x in a if x['habitat']==h and x['season']==s and x['arm']==arm]
 assert len(sel)==24 and len(mat)==6
 result={'fungus_mean':mean(sel),'fungus_censored':sum(x['censored'] for x in sel),'fungus_outcomes':dict(collections.Counter(x['outcome'] for x in sel)),
   'offspring':sum(O[key(x)]['offspring'] for x in mat),'arrivals':sum(O[key(x)]['arrivals'] for x in mat),
   'discounted_pulses':sum(x['discounted_pulses'] for x in mat),'coexist_at_end':sum(all(x['living']) for x in mat),
   'three_species_population':list(map(sum,zip(*(x['living'] for x in mat))))}
 for sp in ('Mite','Predator'):
  r=[k for x in mat for k in x['founders'] if k['species']==sp]
  result[sp]={'founders':len(r),'mean_or_lower_bound':mean(r),'censored':sum(k['outcome'] is None for k in r)}
 return result
for h in range(2):
 for s in range(4):
  arms={i:board(h,s,i) for i in (2,3,4,5)}
  gains=collections.Counter()
  for g in windows.values():
   if (g[0]['habitat'],g[0]['season'])!=(h,s):continue
   d={x['arm']:x for x in g}
   delta=d[5]['ticks']-d[3]['ticks']
   gains['equal' if delta==0 else 'late' if delta>0 else 'early']+=1
  r=arms[5]['fungus_mean']/arms[4]['fungus_mean']
  assert sum(gains.values())==24
  print(json.dumps(dict(habitat=h,season=s,arms=arms,expiry_disabled_against_candidate_normal=r,design_threshold=4.125,
    candidate_clears_both_bars=r>=1.2 and arms[5]['fungus_mean']>=4.125,per_founder_delta_without_expiry=gains),sort_keys=True))
print(json.dumps({'source':(root/'source.txt').read_text().strip(),'raw_log_sha256':hashlib.sha256(log.read_bytes()).hexdigest()}))
