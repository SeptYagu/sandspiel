from pathlib import Path
import collections,hashlib,json,statistics,sys
dec=json.JSONDecoder(); prefix="BASIN_WINTER_LITTER "
D0=[dec.raw_decode(l[len(prefix):])[0] for l in Path(sys.argv[1]).read_text().splitlines() if l.startswith(prefix)]
key=lambda r:(r['season'],r['seed'],r['off'],r['arm'],r['gate'])
D={key(r):r for r in D0}
seeds=[257,263,269,271,277,281]
assert len(D)==len(D0)==192 and set(D)=={(s,k,o,a,g) for s in range(4) for k in seeds for o in (False,True) for a in (0,2) for g in (False,True)}
controls=[{k:v for k,v in D[x].items() if k!='gate'} for x in sorted(D) if not x[-1]]
sha=hashlib.sha256(json.dumps(controls,sort_keys=True,separators=(',',':')).encode()).hexdigest()
assert sha=='512c6401320e78b9b0b62d1e505b16755051247cc68b463dbad2950feae7a07f',sha
print(json.dumps({'controls':sha,'worlds':len(D)}))
for (s,seed,off,a,g),r in D.items():
 b=D[s,seed,off,0,False]
 same=D[s,seed,off,a,False]
 assert r['initial']==b['initial'] and r['half']==b['half']
 assert r['pre_transfer']==(b['half'] if a else None)
 assert r['transfer']==same['transfer'] and len(r['transfer'])==(4 if a else 0)
 assert [f['id'] for f in r['fungi']+r['animals']]==[f['id'] for f in b['fungi']+b['animals']]
 assert len(r['fungi'])==4 and len(r['animals'])==5
 for c,d,z in zip(r['contact'],r['days'],r['peak_gap_with_tail']):
  assert len(c['relaxed_visits'])==len(c['reached_litter'])==len(d)==len(c['masks'])==18
  for m,visit,reach,e,l in zip(c['masks'],c['relaxed_visits'],c['reached_litter'],d,c['litter_eligible']):
   assert sum(m)==e[0] and 0<=visit<=e[1] and 0<=reach<=e[12]<=l
   assert visit>=0
   assert reach==0
for s in range(4):
 for off in (False,True):
  for arm,gate in ((0,False),(2,False),(0,True),(2,True)):
   rs=[D[(s,k,off,arm,gate)] for k in seeds]
   bs=[D[(s,k,off,arm,False)] for k in seeds]
   normal=[D[(s,k,False,arm,gate)] for k in seeds]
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
   print(json.dumps({'season':s,'expiry_off':off,'arm':arm,'gate':gate,'wet_food_visits_later':sum(sum(v for m,v in enumerate(mask) if m&2 and m&12) for raw in c for mask in raw['masks'][1:]),'relaxed_visits':[sum(x['relaxed_visits'][0] for x in c),sum(sum(x['relaxed_visits'][1:]) for x in c)],
      'reached_litter':[sum(x['reached_litter'][0] for x in c),sum(sum(x['reached_litter'][1:]) for x in c)],
      'transfer':dict(collections.Counter(o for r in rs for o in r['transfer'])),
      'joint_later':sum(sum(x['joint_ticks'][1:])>0 for x in c),'wood_eaten_later':sum(sum(d[10] for d in f[1:]) for r in rs for f in r['days']),'litter_digested_later':sum(sum(d[12] for d in f[1:]) for r in rs for f in r['days']),'fed_later':sum(v[1] is not None and v[1]>9600 for v in feeds),
      'coexist_days_5_10_18':[sum(r['coexist'][d] for r in rs) for d in range(3)],
      'founders':{sp:species(sp) for sp in ['Fungus','Mite','Predator']}},sort_keys=True))
