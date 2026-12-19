"""Classify each actual aperture mask and summarize the full paired replay; never run a model here."""
import json,sys,pathlib,collections
def read(p):return json.loads(pathlib.Path(p).read_text())
def write(p,data):pathlib.Path(p).write_text(json.dumps(data,separators=(',',':'),sort_keys=True))
def category(m):
 left=m&3==3; right=m&12==12
 if left and right:return 'both'
 if left:return 'left'
 if right:return 'right'
 level=bool(m&5);diag=bool(m&10)
 return 'opposite_disjoint' if level and diag else 'level_only' if level else 'diagonal_only' if diag else 'neither'
if len(sys.argv)==1:
 a=read('outcome.json');assert a==read('previous/outcome.json')
 g=read('gap.json');r=read('route.json');assert r['checks']==188
 term={v['id']:v for v in g['terminal']}; ids={f['id'] for f in a['f1']}; assert set(term)==ids
 assert set(map(int,g['runs']))<=ids and set(map(int,r['by_id']))<=ids
 rows=[]
 for f in a['f1']:
  id=f['id'];b=f['source']['tick'];runs=g['runs'].get(str(id),[]);v=r['by_id'].get(str(id),{})
  counts=collections.Counter(); firstlegal=lastlegal=None; bymask=collections.Counter()
  def witness(t,u):return dict(t=t,age=t-b,x=u['x'],y=u['y'],mask=u['mask'],kind=category(u['mask']))
  for u in runs:
   lo=u['first'];hi=u['last'];m=u['mask']; assert 0<=m<=15 and b<=lo<=hi<=a['end']
   cnt=hi-lo+1;k=category(m);counts[k]+=cnt;bymask[m]+=cnt
   if k in ('both','left','right'):
    if firstlegal is None:firstlegal=witness(lo,u)
    lastlegal=witness(hi,u)
  blocked=sum(counts.values());assert blocked==v.get('park:multi-grass',{}).get('count',0)
  assert blocked<=v.get('physics:stays-over:Plant',{}).get('count',0)
  t=term[id];owned=len(t['grid'])+len(t['parked'])
  assert owned==int(f['seed_alive_censored_at_end']) and (f['seed_finish'] is None)==(owned==1)
  rows.append(dict(id=id,bank=f['bank'],mother=f['f0_id'],birth=f['source'],terminal=t,finish=f['seed_finish'],alive=f['seed_alive_censored_at_end'],first_contact=f['first_contact'],germination=f['germination'],counts=dict(counts),byMask=dict(bymask),blocked=blocked,first_legal=firstlegal,last_legal=lastlegal,first_blocked=witness(runs[0]['first'],runs[0]) if runs else None,last_blocked=witness(runs[-1]['last'],runs[-1]) if runs else None,unique_blocked_positions=len({(u['x'],u['y']) for u in runs}),route_counts={k:x['count'] for k,x in v.items()}))
 out={k:a[k] for k in ('n','id','arm','mode','founders','end')};out.update(seeds=rows,equal_checkpoints=r['checks'],prior_outcome_equal=True)
 write('case-summary.json',out);print('REPLAY_MATCH',len(rows),'F1',sum(x['first_legal'] is not None for x in rows),'distinct F1 with aperture')
else:
 import itertools
 cases=[read(p) for p in sorted(pathlib.Path('outputs').glob('*/case-summary.json'))]
 key=lambda c:(c['n'],c['id'],c['arm'],c['mode'])
 assert len(cases)==24 and set(map(key,cases))==set(itertools.product([300,450],[1,7],'ABC',['normal','ageoff']))
 def summary(rows):
  counter=collections.Counter();mask=collections.Counter()
  for s in rows:counter.update(s['counts']);mask.update(s['byMask'])
  return dict(all_F1=len(rows),any_blocked=sum(s['blocked']>0 for s in rows),any_legal=sum(s['first_legal'] is not None for s in rows),no_legal=sum(s['first_legal'] is None for s in rows),one_side_seen=sum(bool(s['counts'].get('left',0)+s['counts'].get('right',0)) for s in rows),both_seen=sum(bool(s['counts'].get('both',0)) for s in rows),one_event_only=sum(s['counts'].get('left',0)+s['counts'].get('right',0)+s['counts'].get('both',0)==1 for s in rows),events=dict(counter),aperture_mask=dict(mask),ended=sum(not s['alive'] for s in rows),eligible=sum(s['first_contact'] is not None for s in rows),germinated=sum(s['germination'] is not None for s in rows))
 for c in cases:c['summary']=summary(c['seeds']);c['banks']={str(k):summary([s for s in c['seeds'] if s['bank']==k]) for k in range(2)}
 groups={};allrows=[]
 for c in cases:
  allrows+=c['seeds']
  for k in ('mode','n','id','arm'):
   groups.setdefault(k+'='+str(c[k]),[]).extend(c['seeds'])
 out=dict(source='unchanged; isolated opportunity audit only',whole=summary(allrows),by_group={k:summary(v) for k,v in groups.items()},cases=cases,identities_are_world_scoped=True,age_modes_not_independent=True,identical_prior_outcomes=len(cases),equality_checkpoints=sum(c['equal_checkpoints'] for c in cases));write('summary.json',out)
 print('ALL',json.dumps(out['whole']),'PARITY',out['equality_checkpoints'])
 for c in cases:print(key(c),c['summary'])
