import collections,hashlib,json,sys
from pathlib import Path
TAG='BASIN_LAYOUT '
S=(257,263,269,271,277,281)
D=9600
rows=[json.JSONDecoder().raw_decode(l[len(TAG):])[0] for l in
      Path(sys.argv[1]).read_text().splitlines() if l.startswith(TAG)]
key=lambda r:(r['season'],r['seed'],r['off'],r['layout'])
assert len(rows)==192 and {key(r) for r in rows}=={(q,s,a,l) for q in range(4) for s in S for a in (False,True) for l in range(4)}
fungal=[];animals=[]
for r in rows:
 q,s,a,l=key(r)
 f=r['fungus'];m=r['animals']
 assert len(f)==4 and len(m)==5
 assert {p['ord'] for p in f}==set(range(4)) and len({p['id'] for p in f+m})==9
 assert collections.Counter(p['species'] for p in f+m)=={'Fungus':4,'Mite':4,'Predator':1}
 assert len(r['coexist'])==4 and all(type(x) is bool for x in r['coexist'])
 assert all(isinstance(r[k],int) and r[k]>=0 for k in ('offspring','arrivals'))
 for p in f+m:
  assert 0 < p['ticks'] <= 18*D
  assert (p['cause']!='Expired' or not a) and (p['cause']!='censored' or p['ticks']==18*D)
  if p['species']=='Fungus':
   t,w,h,food,j=p['early']
   assert t==min(5*80,(p['ticks']+119)//120) and j<=min(h,food)<=t and max(h,food)<=w<=t
  else: assert p['early'] is None
 if l==0:
  fungal += [(q,s,a,p['id'],p['ticks'],p['cause']) for p in f]
  animals += [(q,s,a,p['id'],p['species'],p['ticks'],p['cause']) for p in m]
def dg(li):return hashlib.sha256(json.dumps(sorted(li),separators=(',',':')).encode()).hexdigest()
assert len(fungal)==192 and dg(fungal)=='0d621087abf85fd04935e0e0d698229de6c1863dc34968332cabbfc496ec42d0',dg(fungal)
assert len(animals)==240 and dg(animals)=='1c1ea66633df23c88020666240bd2095f51199e6e526c77225ab87577c2ba706',dg(animals)
def stats(pp):
 return dict(n=len(pp),ticks=sum(p['ticks'] for p in pp),censored=sum(p['cause']=='censored' for p in pp),
             causes=dict(collections.Counter(p['cause'] for p in pp)))
for q in range(4):
 for l in range(4):
  arms={}
  for a in (False,True):
   rr=[r for r in rows if (r['season'],r['layout'],r['off'])==(q,l,a)]
   f=[p for r in rr for p in r['fungus']]
   m=[p for r in rr for p in r['animals']]
   arms[int(a)]={k:stats(pp) for k,pp in
        [('Fungus',f),('Mite',[p for p in m if p['species']=='Mite']),('Predator',[p for p in m if p['species']=='Predator'])]}
   arms[int(a)].update(offspring=sum(r['offspring'] for r in rr),arrivals=sum(r['arrivals'] for r in rr),
        coexist=list(map(sum,zip(*(r['coexist'] for r in rr)))),early=list(map(sum,zip(*(p['early'] for p in f)))),
        founders_ever_joint=sum(p['early'][-1]>0 for p in f))
  u,v=arms[0]['Fungus'],arms[1]['Fungus']
  print(json.dumps(dict(season=q,layout=l,arms=arms,at_least_4_125=(v['ticks']>=39600*v['n']),
     confirmed_120pct_observed_control=(u['censored']==0 and 5*v['ticks']*u['n']>=6*u['ticks']*v['n']),
    ),sort_keys=True))
