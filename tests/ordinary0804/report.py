"""Collect all preregistered worlds, including genuine zeros and collateral losses."""
import json, pathlib, collections,sys
P=pathlib.Path
def read(p):return json.loads(p.read_text())
def summ(a):
 roots=[x['plant'] for x in a['f0'] if x['plant']]
 recruits=[x['plant'] for x in a['f1'] if x['plant']]
 st=a['days'][-1]['stats']
 return dict(families=len(a['f0']),emerged=len(roots),alive=sum(x['alive'] for x in roots),
     retained=sum(x['retained'] for x in roots),life=sum(x['age_obs'] for x in roots),
     emitted=len(a['f1']),bed=sum(bool(x['contact']&3) for x in a['f1']),
     soil=sum(bool(x['contact']&1) for x in a['f1']),organic=sum(bool(x['contact']&2) for x in a['f1']),
     eligible=sum(bool(x['contact']&12) for x in a['f1']),germ=len(recruits),
     durable=sum(x['proven'] for x in recruits),censored=sum(x['censored_short'] for x in recruits),
     grass=st[11],seed=st[19],fungi=st[18],mite=st[15],predator=st[24],water=st[25],mineral=st[26],waived=a['budget'][2])
def pair(path):
 a,b=read(path/'baseline.json'),read(path/'buffer.json')
 assert not a['buffer'] and b['buffer'] and a['meta']==b['meta'] and len(a['days'])==len(b['days'])==6
 assert a['days'][0]==b['days'][0] and a['budget']==[0]*5
 assert [z['site'] for z in a['f0']]==[z['site'] for z in b['f0']]
 assert [z['founder'] for z in a['f0']]==[z['founder'] for z in b['f0']]
 aa,bb=summ(a),summ(b)
 expected=a['days'][0]['stats'][25:27]
 budget_fail=[(q,k,day['stats'][25:27],sum(day['ledger'])) for q,run in enumerate([a,b]) for k,day in enumerate(run['days']) if day['stats'][25:27]!=expected or sum(day['ledger'])!=day['stats'][25]]
 no_effect_drift=not bb['waived'] and (a['days']!=b['days'] or a['f1']!=b['f1'] or a['f0']!=b['f0'])
 assert not no_effect_drift, 'unpaid waiver changed state'
 loss={};gain={}
 for key in ['alive','retained','age_obs']:
  def score(x):return (x['plant'] or {}).get(key,0)
  loss[key]=[x['site'] for x,y in zip(a['f0'],b['f0']) if score(x)>score(y)]
  gain[key]=[x['site'] for x,y in zip(a['f0'],b['f0']) if score(x)<score(y)]
 return dict(env=a['env'],size=a['size'],season=a['season'],ageoff=a['ageoff'],meta=a['meta'],baseline=aa,buffer=bb,
   loss=loss,gain=gain,budget_fail=budget_fail,
   lost_pop=[x for x in ['fungi','mite','predator'] if aa[x] and not bb[x]],
   baseline_daily=[(x['stats'],x['records']) for x in a['days']],buffer_daily=[(x['stats'],x['records']) for x in b['days']])
out=[pair(p) for p in sorted(P('results').iterdir())]
expect={(e,s,m) for e in ('grassland','wetland','mountain','desert','basin') for s in range(4) for m in [True,False]}
assert len(out)==40 and {(x['env'],x['season'],x['ageoff']) for x in out}==expect
groups=[]
for off in [False,True]:
 for e in ['grassland','wetland','mountain','desert','basin']:
  cells=[v for v in out if v['env']==e and v['ageoff']==off]
  def total(arm):return dict(sumdict(cells,arm))
  def sumdict(rows,arm):
   for key in rows[0][arm]:yield key,sum(x[arm][key] for x in rows)
  z=dict(env=e,ageoff=off,baseline=total('baseline'),buffer=total('buffer'),lost_pop=[(x['season'],x['lost_pop']) for x in cells if x['lost_pop']],
      founder_losses=sum(len(x['loss']['alive']) for x in cells),root_losses=sum(len(x['loss']['retained']) for x in cells),
      budget_issues=sum(len(x['budget_fail']) for x in cells));groups.append(z)
  print(json.dumps(z,separators=(',',':')))
P('ordinary-summary.json').write_text(json.dumps({'groups':groups,'worlds':out},indent=2))
