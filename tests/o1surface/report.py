"""O1 gate / paired reports; no tuning, no guessed event counts."""
from pathlib import Path as P
from collections import Counter
import sys,json,os
def read(p):return json.loads(p.read_text())
scope={};exec(P('tests/ordinary0804/report.py').read_text().split('out=[pair')[0],scope);summ=scope['summ']
envs=['grassland','wetland','mountain','desert','basin']
root=P('raw');mode=sys.argv[1];worlds=[]
def load_arm(d,n):
 s=str(n);a=read(d/('arm'+s+'.json'));r=read(d/('routes'+s+'.json'));o=read(d/('events'+s+'.json'))
 by={v['seed']:v for v in a['f1']}; routes={v['seed']:v for v in r};obs={v['seed']:v for v in o}
 assert set(by)==set(routes)==set(obs) and len(by)==len(a['f1'])==len(r)==len(o)
 assert a['budget']==[0]*5 and len(a['days'])==6
 exp=a['days'][0]['stats'][25:27]
 assert all(t['stats'][25:27]==exp and sum(t['ledger'])==exp[0] for t in a['days']), 'water/mineral mismatch'
 totals=summ(a); totals['delivery']=sum(bool(z['contact']&3 or sum(routes[i]['under'][:4])) for i,z in by.items())
 totals['focal_actual_collisions']=totals['ever_immediate']=totals['ever_long_only']=totals['never_immediate_long_only']=totals['focal_moved']=0
 totals['focal_moves']=0
 for i,z in by.items():
  e=obs[i]['events'];assert len(e)==6 and all(v>=0 for v in e)
  assert e[5]==sum(e[1:n+1]) if n else e[5]==0
  totals['focal_actual_collisions']+=int(any(e[:5]))
  totals['ever_immediate']+=int(bool(e[1]))
  totals['ever_long_only']+=int(any(e[2:5]))
  totals['never_immediate_long_only']+=int(any(e[2:5]) and not e[1])
  totals['focal_moved']+=int(bool(e[5]));totals['focal_moves']+=e[5]
  p=z['plant'];assert not (p and p['proven']) or p['duration']>=9600
 return a,totals
def delta(orig,new):
 assert orig['meta']==new['meta'] and orig['days'][0]==new['days'][0] and orig['start']==new['start']
 assert [(r['site'],r['founder']) for r in orig['f0']]==[(r['site'],r['founder']) for r in new['f0']]
 out={};score=lambda r,k:(r['plant'] or {}).get(k,0)
 for k in ['alive','retained','age_obs']:
  out[k]={'losses':[r['site'] for r,s in zip(orig['f0'],new['f0']) if score(r,k)>score(s,k)],'gains':[r['site'] for r,s in zip(orig['f0'],new['f0']) if score(r,k)<score(s,k)]}
 return out
worlddirs=sorted(root.glob('o1-zero-*'))
for d in worlddirs:
 a,t=load_arm(d,0);z={'env':a['env'],'season':a['season'],'n':a['size'],'ageoff':a['ageoff'],'zero':t}
 if mode=='report':
  alt=d.with_name(d.name.replace('o1-zero-','o1-arms-',1));assert alt.is_dir()
  for n,k in [(1,'short'),(4,'corridor')]:
   b,v=load_arm(alt,n);z[k]=v;z[k+'_founders']=delta(a,b)
   z[k+'_lost_pop']=[j for j in ('fungi','mite','predator') if t[j] and not v[j]]
   z[k+'_daily']=[{'stats':x['stats'],'ids':x['records']} for x in b['days']]
  z['zero_daily']=[{'stats':x['stats'],'ids':x['records']} for x in a['days']]
 worlds.append(z)
assert len(worlds)==40 and {(w['env'],w['season'],w['ageoff']) for w in worlds}=={(e,s,o) for e in envs for s in range(4) for o in [False,True]}
ok=[w for w in worlds if not w['ageoff'] and w['env']!='basin' and w['zero']['ever_long_only']>0]
gate=len({w['env'] for w in ok})>=2 and {w['n'] for w in ok}=={300,450}
print('Gate:',gate,'normal ordinary cells:',[(w['env'],w['season'],w['zero']['ever_long_only']) for w in ok])
if mode=='gate':
 with open(os.environ['GITHUB_OUTPUT'],'a') as f:f.write('qualifies='+('true' if gate else 'false')+'\n')
groups=[]
for off in [False,True]:
 for e in envs+['all_generated']:
  rows=[w for w in worlds if w['ageoff']==off and (w['env']==e or e=='all_generated' and w['env']!='basin')]
  z=dict(env=e,ageoff=off)
  for arm in (['zero'] if mode=='gate' else ['zero','short','corridor']):
   z[arm]=dict(sum((Counter(w[arm]) for w in rows),Counter()))
  if mode=='report':
   for arm in ['short','corridor']:
    z[arm+'_paired_founder_losses']={k:sum(len(w[arm+'_founders'][k]['losses']) for w in rows) for k in ['alive','retained','age_obs']}
    z[arm+'_lost_pop']=[(w['env'],w['season'],w[arm+'_lost_pop']) for w in rows if w[arm+'_lost_pop']]
  groups.append(z); print(json.dumps(z,separators=(',',':')))
P('o1-'+mode+'.json').write_text(json.dumps(dict(qualified=gate,worlds=worlds,groups=groups),indent=2))
