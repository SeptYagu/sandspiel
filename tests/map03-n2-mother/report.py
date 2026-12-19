"""Compare the two exact archived policies. Each case is one normal-age matched world."""
import json,sys,collections,gzip,shutil
from pathlib import Path
def load(p):return json.loads(Path(p).read_text())
def save(p,v):Path(p).write_text(json.dumps(v,separators=(',',':'),sort_keys=True))
if len(sys.argv)>1:
 result=[load(x) for x in sorted(Path('results').rglob('case-summary.json'))];assert len(result)==9
 save('maternal-results.json',result)
 for r in result:
  for k in r['sentinels']:
   z=r['banks'][k];p=r['pair'];print('MOTHER',r['case'],k,'slip/world/RNG/inside/out',p['first'] and p['first']['t'],p['world'] and p['world']['t'],p['rng'] and p['rng']['t'],p['region'][k] and p['region'][k]['t'],p['region'][2] and p['region'][2]['t'],'first-eval-div',z['eval_diff'],'first-poor',[(a['first_lowdry'] or [None,None])[1] for a in z['arms']],'shared direct/possible and all shared events',[(a['shared_direct'],a['shared_one'],a['total_shared_draw']) for a in z['arms']],'last-health',[(a['lastF0'] or [])[4:14] for a in z['arms']])
 sys.exit()
cases={'300/7/A':[1],'450/1/A':[0],'450/1/C':[0,1],'450/7/A':[0],'450/7/C':[0],'450/7/B':[1],'300/7/B':[1],'300/1/C':[1],'300/1/B':[0]}
def distance(i,j,n):return max(abs(i//n-j//n),abs(i%n-j%n))
arms=[]
for name in ['original','candidate']:
 path=Path(name);old=Path('previous')/name
 for file in ['outcome.json','route.json','gap.json','shed.json']:
  assert load(path/file)==load(old/file),(name,file)
 a=load(path/'outcome.json');n=a['n'];p=load('pair.json');case=f"{n}/{a['id']}/{a['arm']}"
 banks=[{'eval':collections.defaultdict(list),'withdraws':[],'slips':[],'seeds':[]} for k in range(2)]
 with (path/'timeline.tsv').open() as f:
  for line in f:
   row=list(map(int,line.rstrip().split('\t')));assert len(row)==14;kind,t=row[:2]
   if kind==0: banks[row[2]]['eval'][t].append(row)
   elif kind==1:banks[row[2]]['withdraws'].append(row)
   elif kind==2:
    for b in banks:b['seeds'].append(row)
   else:
    assert kind==3
    for b in banks:b['slips'].append(row)
 with (path/'timeline.tsv').open('rb') as i,gzip.open(path/'timeline.tsv.gz','wb') as o:shutil.copyfileobj(i,o)
 rows=[]
 for k,b in enumerate(banks):
  m=a['founders'][k];ev=[v for vs in b['eval'].values() for v in vs];land=m['f0_finish'][0] if m['f0_finish'] else 48000
  # Retain chronological raw rows; times before the original first slip are background, not attribution.
  short=lambda r:(r[4]<=36 and r[7]==0)
  first=lambda xs:next(iter(xs),None)
  def state(r):
   e=max(0,min(100,r[4])-r[5])
   return ('temperature' if not 3<=r[11]<=42 else 'light' if r[10]<35 else 'energy>76' if e>76 else 'no_water' if r[7]==0 else 'eligible')
  end=[r for r in ev if r[1]==land and r[6]==0 and r[13]==1]
  last=first(end);near=min(((distance(x[2],last[3],n),x[1],x[2]) for x in b['slips'] if last and x[1]<=land),default=None)
  seeds=[r for r in b['seeds'] if r[1]<=land and r[6] and (r[4] or r[5])]
  direct=[r for r in seeds if r[8]&(1<<k)];one=[r for r in seeds if r[9]&(1<<k)]
  takes=[r for r in b['withdraws'] if r[1]<=land]
  b['summary']={'maternal':m,'first_lowdry':first(r for r in ev if short(r)),'first_water_block':first(r for r in ev if state(r)=='no_water'),'first_lowdry_after_slip':first(r for r in ev if short(r) and p['first'] and r[1]>=p['first']['t']),
   'first_tissue_exhausted':first(r for r in ev if r[6]==0),'lastF0':last,'nearest_predeath_shed':near,'predeath1000':dict(collections.Counter(state(r) for r in ev if land-1000<r[1]<=land)),
   'frontier_counts':dict(collections.Counter(state(r) for r in ev)), 'plane_uptake_by_kind':dict(collections.Counter(r[5] for r in takes)),
   'shared_direct':len(direct),'shared_one':len(one),'shared_own_host':sum(bool(r[7]&(1<<k)) for r in seeds),'total_shared_draw':len(seeds),
   'direct_rows':direct[:4],'one_rows':one[:4],'grid_direct':sum(1 for r in b['seeds'] if not r[6] and r[1]<=land and r[8]&(1<<k)),
   'uptake_from_exact_shared_sites':sum(1 for q in takes if any(s[3]==q[4] and s[1]<q[1] for s in direct+one)),
   'first_block_each':{key:first(r for r in ev if state(r)==key) for key in ['temperature','light','energy>76','no_water']}}
  if m['f0_finish'] and m['f0_finish'][1]=='Exhausted':assert last is not None
 arms.append(banks)
def diff(old,new):
 for t in sorted(old.keys()|new.keys()):
  vs=sorted(old.get(t,[]));ws=sorted(new.get(t,[]))
  if vs!=ws:
   return [t,first_diff(vs,ws),first_diff(ws,vs)]
 return None
def first_diff(a,b):return next((r for r in a if r not in b),None)
result=[]
for k in range(2):
 result.append({'arms':[b[k]['summary'] for b in arms],'eval_diff':diff(arms[0][k]['eval'],arms[1][k]['eval'])})
if p['rng']:
 step=0x9e3779b97f4a7c15;mod=1<<64
 p['rng']['draws']=[((int(y,16)-int(x,16))*pow(step,-1,mod))%mod for x,y in zip(p['rng']['start'],p['rng']['end'])]
save('case-summary.json',{'case':case,'sentinels':cases[case],'pair':p,'banks':result})
