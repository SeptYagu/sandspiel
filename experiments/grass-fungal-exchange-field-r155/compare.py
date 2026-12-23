from pathlib import Path
from hashlib import sha256
from collections import Counter
import json, math, os,sys
src,out=map(Path,sys.argv[1:])
cases=('f0-g-s','f0-w-u','g300-s','w300-u','g450-a','w450-s')
D=9600;CUT=42;END=49
def parse(name,leaf):
 p=src/name; key={}
 for line in (p/'evidence.sha256').read_text().splitlines():
  h,k=line.split('  ./',1);assert k not in key and '/' not in k
  key[k]=h;assert sha256((p/k).read_bytes()).hexdigest()==h
 assert set(key)|{'evidence.sha256'}=={i.name for i in p.iterdir() if i.is_file()}
 assert (p/'source').read_text().splitlines()[0]==os.environ['GITHUB_SHA']
 assert key['Cargo.lock']=='d9da96469540b2ca4a8849c567ef226e497addfd6c091976cdddef195b525dff'
 if leaf=='guard.json':assert key[leaf]=='f524120bfdda0926c607ee0b7c4f9eb3f04434c10b096d04c54f582283e273dc'
 return json.loads((p/leaf).read_bytes())

g=parse('r155-guard','guard.json')
assert g['genuineOriginalIndependentSeedsStock']==0 and g['genuineNewIndependentSeedsAfterExchange']==26 and len(g['negativeExact'])==6
def lane(q):
 start=q['start']; w=q['days'][0]['budget'];days=q['days']
 assert len(days)==END+1 and q['normalAge'] is True
 assert all(x['day']==d and x['tick']==start+d*D and x['budget']==w and
       [sum(x['water']),sum(x['minerals'])]==w for d,x in enumerate(days))
 ix={u['grass']:[] for u in q['opportunitiesPerTruePair']}
 pair={(v['grass'],v['fungus']):v for v in q['opportunitiesPerTruePair']}
 assert len(pair)==len(q['opportunitiesPerTruePair'])
 assert sum(v['count'] for v in pair.values())==days[-1]['nativeOpportunities']
 for x in pair.values():
  assert x['first']<=x['last']<=days[-1]['tick']
  assert x['grassEnd'] is None or x['last']<=x['grassEnd']
  assert x['fungusEnd'] is None or x['last']<=x['fungusEnd']
  ix[x['grass']].append(x['first'])
 physical=q['actualTransfers'];assert len(physical)==days[-1]['nativePaidExchange']
 if q['arm']=='stock':assert not physical
 else:assert len(physical)==days[-1]['nativeOpportunities']
 meta=Counter()
 for r in physical:
  k=r['grass'],r['fungus']
  assert k in pair and pair[k]['first']<=r['tick']<=pair[k]['last'] and r['fungusCell']!=r['grassCell']
  assert r['fNBefore']-r['fNAfter']==r['gNAfter']==1 and r['fNAfter']>=1 and min(r['fW'],r['gW'])>=2
  assert r['fEAfter']-r['fEBefore']==r['gEBefore']-r['gEAfter']==6 and r['gEAfter']>=79 and r['fEAfter']<=100
  meta[k]+=1
 if q['arm']=='exchange':assert all(meta[k]==v['count'] for k,v in pair.items())
 seed=q['trueSeeds']; roots=q['durableActualRootsEdible7']; founders=q['trueFounderEnds']
 assert len({e[0] for e in seed})==len(seed)==days[CUT]['seed']
 assert len({e[0] for e in roots})==len(roots)
 children={sid:(parent,birth,root_t) for sid,parent,birth,root_t in seed}
 for lid,sid,grow,tick,edible,parent,born in roots:
    assert sid in children and children[sid][:2]==(parent,born) and born<=grow and 7*D<=tick-grow<8*D
 first_by_selected={k:min(ix[k]) for k in ix if any(v['grass']==k and v['originalSelectedGrass'] for v in pair.values())}
 mature_assoc=sum(parent in first_by_selected and first_by_selected[parent]<=tick for _,parent,tick,_ in seed)
 viable_assoc=sum(ed and parent in first_by_selected and first_by_selected[parent]<=born for _,_,_,_,ed,parent,born in roots)
 typed=[ [z-y for y,z in zip(days[a-1]['meals'],days[a+6]['meals'])] for a in (1,8,15,22,29,36)]
 if q['freshF0']:assert len(founders)==len({j for j,t,c in founders})==len(q['openingRoster'])==100
 return {"seeds":len(seed),"actualRoot1":len(q['rootsAtAge1']),"root7":len(roots),"edible7":sum(x[4] for x in roots),
      "nativeStockPossibleOrCandidateActual":sum(v['count'] for v in pair.values()),"nativeActualPaid":len(physical),
      "nativePartnerPairs":len(pair),"actualSelectedGrassWithExposure":len(first_by_selected),
      "sameEarlierPartnerLaterTrueSeed":mature_assoc,"sameEarlierPartnerLaterActualEdible":viable_assoc,
      "actualTypedMeals":typed,"earlyFoliage":sum(m['foliage'] for m in days[1:15]),
      "lateFoliage":sum(m['foliage'] for m in days[22:43]),"lateFungi":sum(m['fungi'] for m in days[22:43]),
      "lateMites":sum(m['mites'] for m in days[22:43]),"lateFertileSurface":sum(m['fertileSurface'] for m in days[22:43]),
      "nativeFungusBorn":days[CUT]['fungalChildren'],"nativeMiteBorn":days[CUT]['miteChildren'],
      "trueF0EarlyDeaths":sum(t<start+3*D for _,t,_ in founders),"trueF0NormalMeanDays":sum((t-start)/D for _,t,_ in founders)/len(founders) if founders else None,
      "originalGrassEdible12":len(q['same12EdibleOriginal'])}
def material(a,b):
    return a-b>max(1,math.floor(a*0.20))
v=[]
for c in cases:
 a=parse('r155-world-'+c+'-stock','native.json');b=parse('r155-world-'+c+'-exchange','native.json')
 assert a['label']==b['label']==c and a['arm']=='stock' and b['arm']=='exchange'
 assert a['initial']==b['initial'] and a['openingRoster']==b['openingRoster'] and a['start']==b['start']
 x,y=lane(a),lane(b)
 first=min((t['tick'] for t in b['actualTransfers']),default=float('inf'))
 for x0,y0 in zip(a['days'],b['days']):
  if x0['tick']<first: assert x0['state']==y0['state']
 breaks=[k for k in ('actualRoot1','root7','earlyFoliage','lateFoliage','lateFungi','lateMites','lateFertileSurface','nativeFungusBorn','nativeMiteBorn','originalGrassEdible12') if material(x[k],y[k])]
 if x['seeds']-y['seeds']>max(2,math.floor(x['seeds']*.10)):breaks+=['seeds']
 if y['edible7']<x['edible7']:breaks+=['edible7']
 if a['freshF0']:
  if y['trueF0NormalMeanDays']<0.95*x['trueF0NormalMeanDays']:breaks+=['originalNormalMean']
  if y['trueF0EarlyDeaths']>x['trueF0EarlyDeaths']+5:breaks+=['earlyOriginalDeaths']
 for week,(rst,obs) in enumerate(zip(x['actualTypedMeals'],y['actualTypedMeals']),1):
  for k in (0,1,2,5):
   if material(rst[k],obs[k]):breaks+=[f'week{week}-real-type{k}']
 meet_exposure=y['actualSelectedGrassWithExposure']>=5 and y['sameEarlierPartnerLaterTrueSeed']>=2
 real_positive=meet_exposure and y['edible7']>=x['edible7']+1 and y['sameEarlierPartnerLaterActualEdible']>=1
 if a['freshF0']:real_positive=real_positive and y['seeds']>=x['seeds']+10
 else:real_positive=real_positive and y['seeds']>=x['seeds']+5
 v.append({"case":c,"founder":a['freshF0'],"size":a['initial']['n'],"stock":x,"exchange":y,"actualExposure":meet_exposure,
           "positiveSameCondition":real_positive and not breaks,"relatedMaterialLosses":breaks})
sizes={j['size'] for j in v if not j['founder'] and j['actualExposure']}
positive_f0=any(j['founder'] and j['positiveSameCondition'] for j in v)
positive_field=any(not j['founder'] and j['positiveSameCondition'] for j in v)
ok=sizes=={300,450} and positive_f0 and positive_field and not any(j['relatedMaterialLosses'] for j in v)
r={"status":"R155_FIELD_ECOLOGY_ADVANCE_NOT_RELEASE" if ok else "R155_FIELD_NO_PRODUCTION_ADMISSION",
   "actual":v,"twoNaturalSizesHadActualExposure":sorted(sizes),"recordedLaterAssociationNotCausality":True,"nativeGuard":g,"release":False}
out.write_text(json.dumps(r,indent=2,sort_keys=True)+'\n')
print(r['status'])
sys.exit(0 if ok else 2)
