"""Gate fixed natural F1 families, without matching F1 IDs between diverged worlds."""
import sys, pathlib, json, itertools, collections
from pathlib import Path as P
def load(p):return json.loads(P(p).read_text())
def save(p,x):P(p).write_text(json.dumps(x,separators=(',',':'),sort_keys=True))
def case():
 prev=load('previous/outcome.json'); data={}
 for policy in ('original','candidate'):
  path=P(policy); a=load(path/'outcome.json');r=load(path/'route.json');s=load(path/'shed.json');g=load(path/'gap.json')
  assert r['checks']==188
  move=s['move_witness']; persons={f['id']:f for f in a['f1']}; assert set(map(int,move['focal_moves']))<=set(persons)
  if policy=='original':
   assert a==prev and move['all_moves']==0 and not move['focal_moves']
   assert r==load('previous/route.json') and g==load('previous/gap.json')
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
  data[policy]=dict(n=a['n'],map=a['id'],arm=a['arm'],mode=a['mode'],founders=a['founders'],days=a['days'],families=rows,move=move,
    initial_stats=s['initial_stats'],material=s['material'],initial_water=a['initial_water'],meta=a['meta'],sim_seed=a['sim_seed'],initial_seed_count=a['initial_seed_count'])
 o=data['original'];c=data['candidate']
 for k in ('n','map','arm','mode','meta','sim_seed','initial_water','initial_stats','initial_seed_count'):assert o[k]==c[k],k
 assert o['move']['first_legal_before_move']==c['move']['first_legal_before_move']
 assert bool(c['move']['first_legal_before_move'])==bool(c['move']['all_moves'])
 if not c['move']['all_moves']:assert load('original/outcome.json')==load('candidate/outcome.json') and o['material']==c['material']
 save('case-summary.json',data)
def counts(d):
 fs=d['families'];return dict(born=len(fs),moved=sum(bool(f['moves']) for f in fs),moves=sum(len(f['moves']) for f in fs),bed=sum(f['bed'] is not None for f in fs),
  eligible=sum(f['eligible'] is not None for f in fs),germ=sum(f['germ'] is not None for f in fs),est=sum(f['est'] for f in fs),strict=sum(f['gt9600'] for f in fs),
  primary=sum(f['primary'] for f in fs))
def report():
 files=sorted(P('outputs').glob('*/case-summary.json'));assert len(files)==24
 rows=[];roll={};loss=[];mat=[];changed=[]
 for path in files:
  pair=load(path);o,c=pair['original'],pair['candidate'];key=tuple(c[k] for k in ('n','map','arm','mode'));a,b=counts(o),counts(c)
  for i,(u,v) in enumerate(zip(o['founders'],c['founders'])):
   for k in ('f0_ongoing_at_end','f0_root_retained_end'):
    if u[k] and not v[k]:loss.append([key,i,k])
   if any(f['est'] for f in o['families'] if f['bank']==i) and not any(f['est'] for f in c['families'] if f['bank']==i):loss.append([key,i,'lost-f1-positive-family'])
  if a['est'] and not b['est']:loss.append([key,'lost-positive-world'])
  # Disclose unaffected/non-target groups, native resources and counts. No silent rounding or favorable filtering.
  for u,v in zip(o['material'],c['material']):
   assert u['tick']==v['tick']
   before,after=u['stats'],v['stats']
   if sum(u['water'])!=sum(v['water']):mat.append([key,u['tick'],'water',sum(u['water']),sum(v['water'])])
   d={str(i):[x,y] for i,(x,y) in enumerate(zip(before,after)) if x!=y}
   if d:changed.append([key,u['tick'],d])
  rows.append({'key':key,'original':a,'candidate':b,'absolute_moves_all':c['move']['all_moves']})
  for dim,value in (('n',c['n']),('map',c['map']),('mode',c['mode'])):
   k=f'{dim}={value}';s=roll.setdefault(k,[0,0]);s[0]+=a['est'];s[1]+=b['est']
 keys={tuple(r['key']) for r in rows};assert keys==set(itertools.product((300,450),(1,7),('A','B','C'),('normal','ageoff')))
 go=all(y>x for x,y in roll.values()) and not loss and not mat
 out={'cases':rows,'gates_by_dimension':roll,'losses':loss,'water_imbalance':mat,'native_daily_stat_deltas':changed,'provisional_establishment_gate_only':go,
 'decision':'review independent prereg only after unrelated/maternal review; no release' if go else 'no holdout; no release','linked_case_files':len(rows)}
 save('summary.json',out);print(json.dumps(out|{'native_daily_stat_deltas':len(changed)}))
if len(sys.argv)==1:case()
else:report()
