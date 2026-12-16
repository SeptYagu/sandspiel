"""Real founder endpoint comparison and seed-paired, censored-aware layout contrasts."""
import collections
import json
import statistics
import sys
from pathlib import Path

def read(p,tag):
    return [json.JSONDecoder().raw_decode(l[len(tag):])[0] for l in p.read_text().splitlines() if l.startswith(tag)]

raw=read(Path(sys.argv[1]),'BASIN_LAYOUT ')
original=read(Path(sys.argv[2]),'FUNGUS_COLD_HOLDOUT ')
k=lambda r:(r['season'],r['seed'],r['off'],r['layout'])
base=lambda r:(r['season'],r['seed'],r['off'])
runs={k(r):r for r in raw}
cohort=lambda r:(r['id'],r['ticks'],r['cause'])
assert len(raw)==len(runs)==192
observed={(*base(r),*cohort(p)) for r in raw if r['layout']==0 for p in r['fungus']}
gold={(r['season'],r['seed'],r['arm']==3,r['id'],r['ticks'],r['outcome'])
      for r in original if r['habitat']==1 and r['arm'] in [2,3]}
assert len(observed)==len(gold)==192 and observed==gold
seeds=sorted({r['seed'] for r in raw})
assert seeds==[257,263,269,271,277,281]
for q in range(4):
 for off in [False,True]:
  arms={l:[runs[q,s,off,l] for s in seeds] for l in range(4)}
  end=lambda rr:[p for r in rr for p in r['fungus']]
  fd=lambda r:sum(p['ticks'] for p in r['fungus'])/(9600*4)
  for l,rr in arms.items():
   f=end(rr)
   early=list(map(sum,zip(*(x['early'] for x in f))))
   pred=[a for r in rr for a in r['animals'] if a['species']=='Predator']
   mites=[a for r in rr for a in r['animals'] if a['species']=='Mite']
   fdcs=[sum(p['cause']=='censored' for p in r['fungus']) for r in rr]
   deltas=[fd(r)-fd(b) for r,b in zip(rr,arms[0])]
   same_positions=all([p['ord'] for p in r['fungus']]==[p['ord'] for p in b['fungus']]==[0,1,2,3] for r,b in zip(rr,arms[0]))
   assert same_positions
   field=lambda group:{'n':len(group),'mean_18d_or_lower':statistics.mean(p['ticks'] for p in group)/9600,
       'censored':sum(p['cause']=='censored' for p in group),'causes':dict(collections.Counter(p['cause'] for p in group))}
   rec={'season':q,'normal_age':not off,'layout':l,'fungus':field(f),'mite':field(mites),'predator':field(pred),
        'days_2_5_10_18_coexistence':list(map(sum,zip(*(r['coexist'] for r in rr)))),
        'offspring':sum(r['offspring'] for r in rr),'arrivals':sum(r['arrivals'] for r in rr),
        'early_joint':early[-1],'early_alive':early[0],'founders_ever_joint':sum(p['early'][-1]>0 for p in f),
        'per_seed_deltas_18d':deltas,'per_seed_fungus_censored':fdcs,
        'seed_signs_18d':[sum(x>0 for x in deltas),sum(x==0 for x in deltas),sum(x<0 for x in deltas)]}
   if l==3:
    rec['interaction_18d_window_by_seed']=[fd(ww)-fd(w)-fd(e)+fd(b) for ww,w,e,b in zip(rr,arms[1],arms[2],arms[0])]
   print(json.dumps(rec,sort_keys=True))
