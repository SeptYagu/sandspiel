"""Aggregate the precommitted real recruitment funnel; counts refer to identities, not visits."""
import json,collections,pathlib,itertools
P=pathlib.Path; C=collections.Counter; H=9600
def read(f):return json.loads(f.read_text())
def row(d):
 a=read(d/'observed.json');ref=read(d/'baseline.json')
 assert a==ref, (a['env'],a['season'],'reference parity')
 trace={x['seed']:x for x in read(d/'routes.json')};assert len(trace)==len(a['f1'])
 by=C();orig=collections.defaultdict(C);fate=C();under=C();blocks=C();starts=C();roots=C();overlap=C()
 by['f0']=len(a['f0']);by['emitters']=len({x['mother'] for x in a['f1']});by['all']=len(a['f1'])
 for z in a['f1']:
  t=trace[z['seed']];u=t['under'];cm=z['contact'];p=z['plant'];ms=t['observed_masks'];mat=t['germ_mat'];end=t['seed_terminal']
  root=(p or {}).get('root');proven=bool(p and p['proven']);short=bool(p and p['censored_short']);elig=bool(cm&12);bed=bool(cm&3);ons=bool(u[0]+u[1]+u[2]+u[3]);arr=ons or bed
  assert (ms[0]>0)==bool(cm&1) and (ms[1]>0)==bool(cm&2)
  assert bool((ms[0]|ms[1])&1)==elig
  assert bool(p)==bool(mat) and (not p or bool(cm&(mat<<2))) and (not proven or p['duration']>=H) and not(short and proven)
  if end is not None:assert sum(u)==end[0]-a['start']-z['birth'],(t,z,a['env'])
  else:assert sum(u)==48000-z['birth']+1,(t,z,a['env'])
  by.update({'eot':ons,'delivery':arr,'eval':bed,'eligible':elig,'sprout':bool(p),'durable':proven,'short':short})
  by['past0']=by['past0']+int(any(u[2:4]));by['onlyeval']+=int(bed and not ons)
  stage=('A_no_observed_bed' if not arr else 'B_delivery_no_eval' if not bed else 'C_eval_ineligible' if not elig else 'D_eligible_no_sprout' if not p else 'E_rooted_day' if proven else 'G_right_censored' if short else 'F_root_fails')
  by[stage]+=1
  if not arr:
   top=max(u) if len(u) else 0;dom=tuple(k for k,n in enumerate(u) if top and n==top)
   under[str(dom)]+=1; fate[str(end[1]) if end else 'still_seed']+=1
  if bed and not elig:
   # Never eligible. If a blocker is present in *every* observed check (across bed types/ticks),
   # it is necessary to resolve in one of those observations. Blockers overlap.
   combos=[k for k in range(32) if (ms[0]|ms[1])&(1<<k)]
   assert combos and not 0 in combos
   bits=31
   for k in combos:bits&=k
   for n,label in enumerate(['seed_temperature','overhead_cover','dry_bed','unfertile','cold_bed']):
    if bits&(1<<n):blocks[label]+=1
   overlap[str(bits)]+=1
  if p:
   material={1:'soil',2:'organic'}[mat];v=orig[material];v['sprout']+=1;v['day']+=int(proven);v['censored']+=int(short)
   v['failure']+=int(not proven and not short);v[root]+=1
   starts[str((material,root))]+=1
   if not proven and not short:
    assert p['duration'] is None or p['duration']<H
    state='untracked' if p['duration'] is None else 'lost_zero' if not p['duration'] else 'lost_observed'
    roots[state]+=1
   assert end and end[1]=='Germinated'
 assert sum(v for k,v in by.items() if k[:2] in ('A_','B_','C_','D_','E_','F_','G_'))==len(trace)
 return {'env':a['env'],'season':a['season'],'off':a['ageoff'],'n':a['size'],'meta':a['meta'],'funnel':dict(by),'nosupport_dominant':dict(under),'nosupport_fate':dict(fate),'ever_ineligible_all_blockers':dict(blocks),'ineligible_joint_all':dict(overlap),'origin':dict(orig),'basis':dict(starts),'shortfall_root_reason':dict(roots)}
def total(rows):
 result={}
 for k in ['funnel','nosupport_dominant','nosupport_fate','ever_ineligible_all_blockers','ineligible_joint_all','basis','shortfall_root_reason']:
  t=C()
  for r in rows:t.update(r[k])
  result[k]=dict(t)
 result['origin']={}
 for m in ['soil','organic']:
  t=C()
  for r in rows:t.update(r['origin'].get(m,{}))
  result['origin'][m]=dict(t)
 return result
rows=[row(p) for p in sorted(P('raw').iterdir())]
expect={(e,s,b) for e in ['grassland','wetland','mountain','desert','basin'] for s in range(4) for b in [True,False]}
assert {(r['env'],r['season'],r['off']) for r in rows}==expect and len(rows)==40
groups=[]
for off in [False,True]:
 for e in ['grassland','wetland','mountain','desert','basin','all_generated']:
  subset=[r for r in rows if r['off']==off and (r['env']==e or e=='all_generated' and r['env']!='basin')]
  g=dict(env=e,off=off,**total(subset));print("STAGE "+json.dumps(g,separators=(',',':')));groups.append(g)
P('route-summary.json').write_text(json.dumps({'worlds':rows,'groups':groups},indent=2))
