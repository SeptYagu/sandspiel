"""Developer paired screen. A red scientific result is valid data, not a CI error."""
from collections import Counter
from pathlib import Path
import json,itertools
P=Path
def read(p):return json.loads(p.read_text())
AB=['stock','LB','NB','LC','NC'];IDs=[1,5,9,13];raw={};cases=read(P('case-manifest.json'))
def one(d):
 a=read(d/'observed.json');m=a['meta'];n=m['n'];seed=int(m['seed'].split('-')[-1]);arm=m['arm']
 assert a['size']==n and a['env']=='grassland' and a['season']==0 and a['start']==0 and not a['ageoff'] and not a['buffer'] and a['budget']==[0]*5
 route={v['seed']:v for v in read(d/'routes.json')};assert len(route)==len(a['f1'])
 q=Counter();q['founders']=len(a['f0']);assert q['founders']==m['ledger']['seeds']
 f0={x['plant']['id'] for x in a['f0'] if x['plant']};q['F0emerged']=len(f0)
 for p in [x['plant'] for x in a['f0'] if x['plant']]:
  q['F0retained']+=p['retained'];q['F0durable']+=p['proven'];q['F0alive']+=p['alive']
  assert not p['proven'] or p['duration']>=9600
 q['emitters']=len({z['mother'] for z in a['f1']})
 for z in a['f1']:
  assert z['mother'] in f0 and 0<z['birth']<=28800
  t=route[z['seed']];u=t['under'];cm=z['contact'];p=z['plant'];ms=t['observed_masks'];end=t['seed_terminal'];mat=t['germ_mat']
  assert bool(ms[0])==bool(cm&1) and bool(ms[1])==bool(cm&2)
  assert bool((ms[0]|ms[1])&1)==bool(cm&12) and bool(p)==bool(mat)
  assert sum(u)==(end[0]-z['birth'] if end is not None else 48000-z['birth']+1)
  if p:assert cm&(mat<<2) and end[1]=='Germinated' and p['germ']==end[0] and (not p['proven'] or p['duration']>=9600)
  q['F1natural']+=1;q['F1physical']+=bool(sum(u[:4]));q['F1checked']+=bool(cm&3);q['F1eligible']+=bool(cm&12)
  q['F1bedObserved']+=bool(sum(u[:4]) or cm&3);q['F1sprouted']+=bool(p);q['F1durable']+=bool(p and p['proven']);q['F1censored']+=bool(p and p['censored_short'])
 assert len(a['days'])==6
 init=a['days'][0]['stats'];assert {str(k):v for k,v in enumerate(init[:25]) if v}==m['counts']
 led=m['ledger'];expected=[led['liquid']+led['soilWater'],led['minerals']+led['seeds']]
 assert init[25:27]==expected
 balances=[];daily=[]
 for i,t in enumerate(a['days']):
  v=t['stats'];rec=t['records']
  if sum(t['ledger'])!=v[25] or v[25:27]!=expected:balances.append({'day':i,'waterMineral':v[25:27],'ledgerSum':sum(t['ledger']),'expected':expected})
  daily.append(dict(grass=v[11],seed=v[19],fungus=v[18],mite=v[15],pred=v[24],water=v[25],mineral=v[26],records=rec))
  if i:q['foodDays']+=v[11]+v[19]
 for k,j in [('mite',3),('pred',4)]:
  q[k+'Births']=daily[-1]['records'][j][2];q[k+'Arrivals']=daily[-1]['records'][j][1];q[k+'Alive']=daily[-1]['records'][j][0]
  # Also catches transient organisms between day boundaries through cumulative identity records.
  q[k+'Observed']=max(sum(x['records'][j][i] for i in (0,3)) for x in daily)
 return (n,seed,arm),dict(metrics=dict(q),daily=daily,meta=m,balanceFailures=balances)
for d in P('raw').iterdir():
 key,x=one(d);assert key not in raw;raw[key]=x
assert set(raw)==set(itertools.product([300,450],IDs,AB))
def metric(r,k):return r['metrics'].get(k,0)
pairs=[];strata=[];bygeo=[];bysize=[]
for n,i in itertools.product([300,450],IDs):
 for g in 'BC':
  manifest=next(v for v in cases if (v['n'],v['id'],v['a'])==(n,i,g))
  for arm,label in [('stock','stock'),('L'+g,'L'),('N'+g,'N')]:assert raw[n,i,arm]['meta']==manifest[label]
  for ctl in ['stock','L']:
   ref=raw[n,i,ctl if ctl=='stock' else ctl+g];nz=raw[n,i,'N'+g]
   names=ref['metrics'].keys()|nz['metrics'].keys()
   delta={k:metric(nz,k)-metric(ref,k) for k in names}
   extinct=[k for k in ['grass','seed','fungus','mite','pred'] if ref['daily'][-1][k]>0 and nz['daily'][-1][k]==0]
   pairs.append(dict(n=n,id=i,g=g,ctl=ctl,delta=delta,extinctions=extinct))
def sm(rows,k):return sum(p['delta'].get(k,0) for p in rows)
for n,g,ctl in itertools.product([300,450],'BC',['stock','L']):
 rows=[p for p in pairs if (p['n'],p['g'],p['ctl'])==(n,g,ctl)]
 assert len(rows)==4
 d={k:sm(rows,k) for k in ['F1durable','F0retained','F0durable','foodDays','miteBirths','miteAlive','predBirths','predAlive']}
 ctrls=[raw[n,i,ctl if ctl=='stock' else ctl+g] for i in IDs]
 coverage={k:sum(metric(r,k+'Observed')>0 for r in ctrls) for k in ['mite','pred']}
 strata.append(dict(n=n,g=g,ctl=ctl,deltas=d,coverage=coverage,nondecline=all(v>=0 for v in d.values())))
for g,ctl in itertools.product('BC',['stock','L']):
 rows=[p for p in pairs if (p['g'],p['ctl'])==(g,ctl)];bygeo.append(dict(g=g,ctl=ctl,durableDelta=sm(rows,'F1durable')))
for n,ctl in itertools.product([300,450],['stock','L']):
 rows=[p for p in pairs if (p['n'],p['ctl'])==(n,ctl)];bysize.append(dict(n=n,ctl=ctl,wins=sum(p['delta'].get('F1durable',0)>0 for p in rows)))
gates=dict(stratumNonDecline=all(s['nondecline'] for s in strata),strictInBothGeographies=all(p['durableDelta']>0 for p in bygeo),pairedWinEachSize=all(p['wins']>0 for p in bysize),noPairedExtinction=not any(p['extinctions'] for p in pairs),resourceConservation=not any(r['balanceFailures'] for r in raw.values()))
coverage=all(all(v>0 for v in s['coverage'].values()) for s in strata)
def add(arm):
 vals=[r for k,r in raw.items() if k[2]==arm];c=Counter()
 for r in vals:c.update(r['metrics'])
 return dict(c)
totals={a:add(a) for a in AB};answer=dict(passedNativeScience=all(gates.values()),consumerCoverage=coverage,readyForRelease=False,LIFE120Evaluated=False,gates=gates,totals=totals,geography=bygeo,size=bysize,strata=strata,pairs=pairs,worlds=[dict(n=n,id=i,arm=a,**v) for (n,i,a),v in sorted(raw.items())])
P('result.json').write_text(json.dumps(answer,sort_keys=True,indent=2)+'\n')
print(json.dumps({k:answer[k] for k in ('passedNativeScience','consumerCoverage','gates','totals','geography','size','strata')},sort_keys=True))
