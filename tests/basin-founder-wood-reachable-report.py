from pathlib import Path
import collections,hashlib,json,statistics,sys
dec=json.JSONDecoder(); prefix="BASIN_WOOD_REACHABLE "
D0=[dec.raw_decode(l[len(prefix):])[0] for l in Path(sys.argv[1]).read_text().splitlines() if l.startswith(prefix)]
key=lambda r:(r['season'],r['seed'],r['off'],r['arm'])
D={key(r):r for r in D0}
seeds=[257,263,269,271,277,281]
assert len(D)==len(D0)==192 and set(D)=={(s,k,o,a) for s in range(4) for k in seeds for o in (False,True) for a in range(4)}
def canonical(r): return {k:v for k,v in r.items() if k not in {'half','one','pre_transfer','transfer'}}
def old(r):
 return dict(canonical(r),contact=[{k:v for k,v in rec.items() if k not in {'relaxed_visits','reached_litter'}} for rec in r['contact']])
base=[old(D[k]) for k in sorted(D) if k[-1]==0]
sha=hashlib.sha256(json.dumps(base,sort_keys=True,separators=(',',':')).encode()).hexdigest()
expected='4aec71b6d167770e28b247f066621152af3f7337f37d0a6076bf790f1037e454'
assert sha==expected,(sha,expected)
immediate=[canonical(D[k]) for k in sorted(D) if k[-1]==1]
imsha=hashlib.sha256(json.dumps(immediate,sort_keys=True,separators=(',',':')).encode()).hexdigest()
assert imsha=='b91a7feddebc9f929d2862545fdb6fded20e0d308b812ebfdf99332f8cc2602e',imsha
print(json.dumps({'baseline':sha,'immediate':imsha,'worlds':len(D)}))
for k,r in D.items():
 b=D[k[:3]+(0,)]
 arm=k[-1]
 assert (r['initial']==b['initial'])==(arm!=1)
 if arm in (2,3):
  assert r['half']==b['half']
  if arm==3: assert r['one']==b['one']
 assert r['pre_transfer']==[None,b['initial'],b['half'],b['one']][arm]
 assert len(r['transfer'])==(4 if arm else 0)
 assert set(r['transfer'])<={'moved','no_founder','donor_gone','target_filled'}
 if arm==1: assert r['transfer']==['moved']*4
 assert [f['id'] for f in r['fungi']+r['animals']]==[f['id'] for f in b['fungi']+b['animals']]
 assert len(r['fungi'])==4 and len(r['animals'])==5
 for c,d,z in zip(r['contact'],r['days'],r['peak_gap_with_tail']):
  assert len(c['relaxed_visits'])==len(c['reached_litter'])==len(d)==len(c['masks'])==18
  for m,visit,reach,e,l in zip(c['masks'],c['relaxed_visits'],c['reached_litter'],d,c['litter_eligible']):
   assert sum(m)==e[0] and 0<=visit<=e[1] and 0<=reach<=e[12]<=l
   assert visit==0
   assert reach==0
for s in range(4):
 for off in (False,True):
  for arm in range(4):
   rs=[D[(s,k,off,arm)] for k in seeds]
   bs=[D[(s,k,off,0)] for k in seeds]
   normal=[D[(s,k,False,arm)] for k in seeds]
   by=lambda rows,spp:[f for r in rows for f in r['fungi']+r['animals'] if f['species']==spp]
   def species(sp):
    ff=by(rs,sp);bb=by(bs,sp);nn=by(normal,sp)
    dif=[f['ticks']-b['ticks'] for f,b in zip(ff,bb)]
    assert [f['id'] for f in ff]==[b['id'] for b in bb]==[n['id'] for n in nn]
    mean=statistics.mean(f['ticks'] for f in ff)/9600
    ref=statistics.mean(f['ticks'] for f in nn)/9600
    return {'n':len(ff),'days_or_lower':mean,'same_arm_normal_days_or_lower':ref,
       'relative_if_uncensored':mean/ref if all(f['cause']!='censored' for f in ff+nn) and ref>0 else None,
       'paired_improved':sum(x>0 for x in dif),'paired_regressed':sum(x<0 for x in dif),'paired_delta_days_or_lower_difference':statistics.mean(dif)/9600,
       'causes':dict(collections.Counter(f['cause'] for f in ff))}
   c=[v for r in rs for v in r['contact']]
   feeds=[v for r in rs for v in r['first_last_feed']]
   print(json.dumps({'season':s,'expiry_off':off,'arm':arm,'relaxed_visits':[sum(x['relaxed_visits'][0] for x in c),sum(sum(x['relaxed_visits'][1:]) for x in c)],
      'reached_litter':[sum(x['reached_litter'][0] for x in c),sum(sum(x['reached_litter'][1:]) for x in c)],
      'transfer':dict(collections.Counter(o for r in rs for o in r['transfer'])),
      'joint_later':sum(sum(x['joint_ticks'][1:])>0 for x in c),'fed_later':sum(v[1] is not None and v[1]>9600 for v in feeds),
      'coexist_days_5_10_18':[sum(r['coexist'][d] for r in rs) for d in range(3)],
      'founders':{sp:species(sp) for sp in ['Fungus','Mite','Predator']}},sort_keys=True))
