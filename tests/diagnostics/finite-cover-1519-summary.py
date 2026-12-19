"""Predeclared numerical summary; all founders, right censoring distinguished."""
import json,sys,statistics,collections
from pathlib import Path
D={}
for p in Path(sys.argv[1]).rglob('*.json'):
 w=json.loads(p.read_text());D[w['seed'],w['age_off'],w['candidate']]=w
assert len(D)==20
def mites(w):return [f for f in w['founders'] if f['sp']=='Mite']
def agg(off,ca):
 worlds=[D[s,off,ca] for s in range(8,13)]
 records=[f for w in worlds for f in mites(w)]
 assert len(records)==20
 return dict(n=len(records), restricted_mean_days=sum(f['age'] for f in records)/len(records)/9600, censored=sum(f['cause'] is None for f in records), causes=dict(collections.Counter(f['cause'] or 'censored' for f in records)),day3_eaten=sum(f['cause']=='Eaten' and f['age']<=3*9600 for f in records),all_moves=sum(a[0] for w in worlds for a in w['escapes'].values()),founders_moved=sum(str(f['id']) in w['escapes'] for w in worlds for f in mites(w)),day50=pop(worlds,-1),day10=pop(worlds,2))
def pop(ws,j):
 v={}
 for w in ws:
  for n,counts in w['checkpoints'][j]['counts'].items():
   dst=v.setdefault(n,[0,0,0,0])
   for i,a in enumerate(counts):dst[i]+=a
 return v
out={'aggregates':{},'seeds':[],'pop_order':['alive','cumulative_offspring','cumulative_arrivals','F0_alive']}
for off in [False,True]:
 for ca in [False,True]:out['aggregates'][f'age_off={off},candidate={ca}']=agg(off,ca)
 for seed in range(8,13):
  a=D[seed,off,False];b=D[seed,off,True]
  assert a['initial']==b['initial'] and all(w['archive_byte_equal'] for w in a['checkpoints'])
  assert [c['water_mineral'] for c in a['checkpoints']]==[c['water_mineral'] for c in b['checkpoints']]
  l=mites(a);r=mites(b);assert [i['id'] for i in l]==[i['id'] for i in r]
  def first(rr):return min(((f['age'],f['cause'],f['id']) for f in rr if f['cause'] is not None),default=None)
  out['seeds'].append(dict(seed=seed,age_off=off,first_baseline=first(l),first_candidate=first(r),F0=[[x['id'],x['age'],x['cause'],y['age'],y['cause'],b['escapes'].get(str(x['id']))] for x,y in zip(l,r)]))
for k,v in out['aggregates'].items(): print('FC-AGG',k,json.dumps(v,separators=(',',':')))
for seed in out['seeds']:print('FC-ROW',json.dumps(seed,separators=(',',':')))
Path('finite-cover-summary.json').write_text(json.dumps(out,indent=2))
