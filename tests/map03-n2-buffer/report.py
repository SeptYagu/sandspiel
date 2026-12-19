"""Gate fixed natural F1 families, without matching F1 IDs between diverged worlds."""
import sys, pathlib, json, itertools, collections
from pathlib import Path as P
def load(p):return json.loads(P(p).read_text())
def save(p,x):P(p).write_text(json.dumps(x,separators=(',',':'),sort_keys=True))
def case():
 data={}
 for policy in ('original','candidate','buffer','combo'):
  path=P(policy); a=load(path/'outcome.json');r=load(path/'route.json');s=load(path/'shed.json');g=load(path/'gap.json')
  assert r['checks']==188
  move=s['move_witness']; persons={f['id']:f for f in a['f1']}; assert set(map(int,move['focal_moves']))<=set(persons)
  for fn in ('outcome.json','route.json','gap.json','shed.json'):
   if policy in ('original','candidate'):assert load(path/fn)==load(P('previous')/policy/fn),(policy,fn)
  budget=load(path/'budget.json'); assert len(budget)==5 and budget[0]==budget[1]+budget[2] and budget[2]<=budget[1]
  if policy in ('original','candidate'):assert budget==[0]*5
  if policy in ('original','buffer'):assert move['all_moves']==0 and not move['focal_moves']
  rows=[];terminal={v['id']:v for v in g['terminal']};assert set(terminal)==set(persons)
  for id,f in persons.items():
   moves=move['focal_moves'].get(str(id),[]); birth=f['source']['tick'];assert len(set(z[0] for z in moves))==len(moves)
   assert all(z[0]>=birth and z[3] in (-1,1) for z in moves)
   germ=f['germination'];bed=s['first_tick_end_bed_by_id'].get(str(id));route=r['by_id'].get(str(id),{})
   # Bed immediately before native germination is proven by the actual eligible hook even if terminal tick samples miss a transient.
   obs=[(bed['tick'],'native-tick-end',bed)] if bed else []
   if f['first_contact']:obs.append((f['first_contact']['tick'],'eligible-assessment',f['first_contact']))
   for k,v in route.items():
    if k.startswith('bot:') and ':direct:' in k:obs.append((v['first']['t'],'actual-botany-bed',v['first']))
    if k=='park:admitted':obs.append((v['first']['t'],'actual-shared-admission',v['first']))
   reach=min(obs,key=lambda z:z[0]) if obs else None
   t=terminal[id];assert len(t['grid'])+len(t['parked'])==int(f['seed_alive_censored_at_end'])
   proven=bool(germ and germ['proven_9600'] is not None);strict=bool(proven and ((germ['first_root_loss'] or a['end']+1)-germ['germination_eval']['tick']-1)>9600)
   rows.append(dict(id=id,bank=f['bank'],birth=birth,source=f['source'],moves=moves,bed=reach,first_bed_delay=reach[0]-birth if reach else None,
    eligible=f['first_contact'],germ=germ,est=proven,gt9600=strict,primary=f['primary'],terminal=t,seed_finish=f['seed_finish']))
  data[policy]=dict(budget=budget,n=a['n'],map=a['id'],arm=a['arm'],mode=a['mode'],founders=a['founders'],days=a['days'],families=rows,move=move,
    initial_stats=s['initial_stats'],material=s['material'],initial_water=a['initial_water'],meta=a['meta'],sim_seed=a['sim_seed'],initial_seed_count=a['initial_seed_count'])
 o=data['original']
 for name,d in data.items():
  for k in ('n','map','arm','mode','meta','sim_seed','initial_water','initial_stats','initial_seed_count'):assert o[k]==d[k],(name,k)
  assert d['initial_seed_count']==18 and len(d['founders'])==2 and len(d['material'])==5
  assert all(sum(x['water'])==sum(o['initial_water']) for x in d['material'])
 for old,new in [('original','candidate'),('buffer','combo')]:
  assert data[old]['move']['first_legal_before_move']==data[new]['move']['first_legal_before_move']
 save('case-summary.json',data)
def counts(d):
 fs=d['families'];return dict(born=len(fs),moved=sum(bool(f['moves']) for f in fs),moves=sum(len(f['moves']) for f in fs),bed=sum(f['bed'] is not None for f in fs),
  eligible=sum(f['eligible'] is not None for f in fs),germ=sum(f['germ'] is not None for f in fs),est=sum(f['est'] for f in fs),strict=sum(f['gt9600'] for f in fs),
  primary=sum(f['primary'] for f in fs))
arms=['original','candidate','buffer','combo']
pairs=[('original','candidate'),('original','buffer'),('candidate','combo'),('original','combo')]
def report():
 rows=[]; dailies=[]; totals={}; changes=[]; strengths={}; fails=[]; budgets={}; allstats={}
 for path in sorted(P('outputs').glob('*/case-summary.json')):
  data=load(path);o=data['original'];key=tuple(o[k] for k in ('n','map','arm','mode'));n,id,g,mode=key
  cs={}; mother={}; pos={}
  for name,d in data.items():
   m=d['founders']; f=d['families']
   cs[name]=counts(d)|{'f0alive':sum(x['f0_ongoing_at_end'] for x in m),'f0root':sum(x['f0_root_retained_end'] for x in m)}
   mother[name]=[{k:v for k,v in x.items() if k in ('bank','f0_ongoing_at_end','f0_root_retained_end','f0_first_root_loss','f0_finish')} for x in m]
   pos[name]=[{'bank':x['bank'],'duration':x['germ']['observed_duration'],'strict':x['gt9600'],'root':x['germ']['root_support'],'sameopen':x['primary'],'end':x['germ']['adult_alive_end']} for x in f if x['germ']]
   t=totals.setdefault(mode,{}).setdefault(name,collections.Counter());t.update(cs[name])
   z=budgets.setdefault(mode,{}).setdefault(name,[0]*5);z[:]=[a+b for a,b in zip(z,d['budget'])]
   sts=allstats.setdefault(mode,{}).setdefault(name,[0]*31);sts[:]=[a+b for a,b in zip(sts,d['material'][-1]['stats'])]
   strengths[(n,id,g,mode,name)]=[[sum(x['gt9600'] for x in f if x['bank']==i),sum(x['gt9600'] and x['primary'] for x in f if x['bank']==i)] for i in range(2)]
  for old,new in pairs:
   for i in range(2):
    for k in ['f0_ongoing_at_end','f0_root_retained_end']:
     a,b=(mother[j][i][k] for j in (old,new))
     if a!=b:changes.append([key,old,new,i,k,'gain' if b else 'loss'])
     if a and not b and (old,new)!=('original','candidate'):fails.append([key,old,new,i,k])
   for a,b in zip(data[old]['material'],data[new]['material']):
    assert a['tick']==b['tick'];wa,wb=sum(a['water']),sum(b['water']);ma,mb=a['stats'][26],b['stats'][26]
    if wa!=wb or ma!=mb:fails.append([key,old,new,a['tick'],'resource inequality',wa,wb,ma,mb])
    dailies.append([key,old,new,a['tick'],[y-x for x,y in zip(a['stats'],b['stats'])],wa,wb,ma,mb])
  rows.append({'key':key,'counts':cs,'mothers':mother,'germinations':pos,'budget_by_arm':{s:v['budget'] for s,v in data.items()}})
 assert {tuple(r['key']) for r in rows}==set(itertools.product((300,450),(1,7),('A','B','C'),('normal','ageoff')))
 for k,(v0,v1) in strengths.items():
  n,id,g,mode,name=k
  if name!='candidate' or id!=1:continue
  alt=strengths[(n,id,g,mode,'combo')]
  for i,reference in enumerate([v0,v1]):
   if any(x<y for x,y in zip(alt[i],reference)):fails.append([k,i,'#01 original positive family count not retained',reference,alt[i]])
 for mo in ('normal','ageoff'):
  if not sum(sum(t[0] for t in val) for (n,id,g,m,pol),val in strengths.items() if id==7 and m==mo and pol=='combo'):fails.append(['#07 no strict establishment',mo])
  for target in ['buffer','combo']:
   if not budgets[mo][target][2]:fails.append(['no actual concessions in matrix',mo,target])
 assert all(totals[m]['original']['f0alive']==21 and totals[m]['candidate']['f0alive']==17 and totals[m]['candidate']['strict']==3 for m in totals)
 out={'cases':rows,'totals':totals,'terminal_native_stats_sum':allstats,'budget':budgets,'maternal_contrasts':changes,'gates_failed':fails,'daily_stat_deltas':dailies,
      'decision':'development gates passed; no holdout or release authorized' if not fails else 'development gates failed; no holdout or release'}
 save('summary.json',out)
 print('N2_RESULT',json.dumps({k:out[k] for k in ['totals','budget','maternal_contrasts','gates_failed','decision','terminal_native_stats_sum']}))
if __name__=='__main__':report() if len(sys.argv)>1 else case()
