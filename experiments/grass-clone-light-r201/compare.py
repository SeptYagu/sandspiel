from pathlib import Path
import os,sys,json
from hashlib import sha256
from statistics import mean
D=9600
CUT=42
END=49
base,out=map(Path,sys.argv[1:])
sha=lambda b:sha256(b).hexdigest()
def load(case,arm):
 d=base/f'r201-world-{case}-{arm}'
 led={}
 assert (d/'source').read_text().splitlines()[0]==os.environ['GITHUB_SHA']
 for row in (d/'evidence.sha256').read_text().splitlines():
  h,n=row.split('  ./',1)
  assert n not in led and '/' not in n and sha((d/n).read_bytes())==h
  led[n]=h
 assert set(led)=={p.name for p in d.iterdir() if p.is_file()}-{'evidence.sha256'}
 assert led['Cargo.lock']=='d9da96469540b2ca4a8849c567ef226e497addfd6c091976cdddef195b525dff'
 a=json.loads((d/'native.json').read_bytes())
 assert a['case']==case and a['arm']==arm and a['normalAge'] and a['f0']==case.startswith('f0-')
 return a

def metrics(x):
 f0=x['f0'];ds=x['days'];start=ds[0]['tick'];r=set(x['roster'])
 assert len(ds)==END+1 and all(v['tick']==start+i*D and i==v['day'] for i,v in enumerate(ds))
 assert len(r)==len(x['roster'])==(100 if f0 else x['opening']['Seed'])
 assert all(v['budget']==x['budget'] and sum(v['water'])==x['budget'][0] and sum(v['minerals'])==x['budget'][1] for v in ds)
 p={t[0]:t for t in x['parents']}
 assert len(p)==len(x['parents'])==(100 if f0 else 0)
 assert not f0 or set(p)==r and all(start<=e<=start+CUT*D for _,e,_ in p.values())
 ids={v[0]:v for v in x['trueSeeds']};assert len(ids)==len(x['trueSeeds'])==ds[-1]['seeds']
 for i,q in ids.items():
  assert i>q[1] and start<=q[2]<=start+CUT*D and start<=q[3]<=q[2]
  if f0:assert q[1] in p and q[2]<=p[q[1]][1]
 life={row[0]:row[1:] for row in x['actualCohortLifetimes']}
 assert len(life)==len(x['actualCohortLifetimes'])
 assert not f0 or set(life)==r
 for _,(born,end) in life.items():
  assert start<=born<=start+END*D and (end is None or born<=end[0]<=start+END*D)
 for i,z in ids.items():
  t,e=life[z[1]]
  assert t==z[3]<=z[2]<= (e[0] if e else start+END*D)
 effects=x["actualBranchShade"];trace=effects["verifiedOwners"]
 assert effects["stockActuallyPaidShadedClone"]==sum(q["actualStockClone"] for q in trace)
 assert effects["actualDeferredShadedClone"]==sum(q["actualDeferral"] for q in trace)
 assert len(trace)==len({q["id"] for q in trace})
 known_original=set();later_mothers=set();later_seeds=set()
 for q in trace:
  i=q["id"];o=q["first"];z=q["firstDeferral"]
  assert o["owner"]==i and q["motherBorn"]<=o["tick"]<=start+END*D
  assert 0<=o["toLight"]<35<=o["fromLight"] and o["n"]>0 and o["e"]>=65 and o["targetWas"]=="Empty"
  assert bool(q["actualDeferral"])==bool(z) and q["actualStockClone"]+q["actualDeferral"]>0
  assert not(q["actualDeferral"] and q["actualStockClone"])
  if z:
   assert z==o
   if q["focalOriginal"]:known_original.add(i)
  for seed,t in q["subsequentTrueOwnSeeds"]:
   assert q["focalOriginal"] and z and seed in ids and z["tick"]<t and ids[seed][:2]==[i,t]
   later_mothers.add(i);later_seeds.add(seed)
 alive={z[0]:z for z in x['durable']}
 assert len(alive)==len(x['durable'])
 real={int(k):v for k,v in x['realGerms'].items()}
 for k,v in real.items():
  if k in ids:assert v[0]>k and ids[k][4]==[v[1],'Germinated']
 for child,(c,i,tick,sample,edible,mother,seed_birth) in alive.items():
  assert c==child and child>i and i in ids and mother==ids[i][1] and seed_birth==ids[i][2]
  assert seed_birth<=tick<=start+CUT*D and 7*D<=sample-tick<8*D and type(edible) is bool
  assert real[i]==[child,tick]
 late=[v for v in ds if 29<=v['day']<=42];early=[v for v in ds if 1<=v['day']<=14]
 values={'earlyFoliage':sum(v['foliage'] for v in early),'lateFoliage':sum(v['foliage'] for v in late),
  'earlyFungi':sum(v['fungi'] for v in early),'lateFungi':sum(v['fungi'] for v in late),
  'earlyMites':sum(v['mites'] for v in early),'lateMites':sum(v['mites'] for v in late),
  'latePredators':sum(v['predators'] for v in late),'lateWetFertile':sum(v['wetFertileSurface'] for v in late),
  'lateLiquidWater':sum(v['water'][0] for v in late),
  'lateFungalBirths':ds[42]['fungalBirths']-ds[28]['fungalBirths'],
  'lateMiteBirths':ds[42]['miteBirths']-ds[28]['miteBirths'],
  'latePredatorBirths':ds[42]['predatorBirths']-ds[28]['predatorBirths'],
  'lateLeafMeals':ds[42]['typedMeals'][0]-ds[28]['typedMeals'][0],
  'lateSeedMeals':ds[42]['typedMeals'][1]-ds[28]['typedMeals'][1],
  'lateFungusMeals':ds[42]['typedMeals'][2]-ds[28]['typedMeals'][2],
  'latePredatorMeals':ds[42]['typedMeals'][5]-ds[28]['typedMeals'][5],
  'seeds':len(ids),'rootsAt7':len(alive),'edibleAt7':sum(z[4] for z in alive.values()),
  'actualShadeEvents':sum(q["actualStockClone"]+q["actualDeferral"] for q in trace),
  'stockActuallyPaidShadedClone':effects["stockActuallyPaidShadedClone"],'actualDeferrals':effects["actualDeferredShadedClone"],
  'actualOriginalMothersWithDeferral':len(known_original),'actualSameMothersLaterTrueSeeds':len(later_mothers),'actualLaterTrueSeeds':len(later_seeds),
  'lateLeafMealEnergy':ds[42]['typedMealEnergy'][0]-ds[28]['typedMealEnergy'][0],
  'lateSeedMealEnergy':ds[42]['typedMealEnergy'][1]-ds[28]['typedMealEnergy'][1],
  'lateFungusMealEnergy':ds[42]['typedMealEnergy'][2]-ds[28]['typedMealEnergy'][2],
  'directGerms':sum(k in ids for k in real),'actualStandardCohortSize':len(life),
  'normalKnownEnds':sum(e is not None for _,e in life.values()),
  'normalF0MeanTicks':mean(e-start for _,e,_ in p.values()) if f0 else None}
 return values

ordinary={'w300-s','g300-a','w450-u','m450-a'}
labs=['w300-s','g300-a','w450-u','m450-a','f0-g-s','f0-g-a']
assert {p.name for p in base.iterdir()}=={f'r201-world-{n}-{arm}' for n in labs for arm in ('off','on')}
report=[]
for n in labs:
 o,c=[load(n,x) for x in ('off','on')]
 assert o['opening']==c['opening'] and o['budget']==c['budget'] and o['roster']==c['roster']
 assert o['days'][0]==c['days'][0] and o['actualBranchShade']['actualDeferredShadedClone']==0
 a=metrics(o);b=metrics(c)
 if b['actualDeferrals']==0:
  assert {k:v for k,v in o.items() if k!='arm'}=={k:v for k,v in c.items() if k!='arm'}
 regress=[]
 for name in a:
  if name in ('normalF0MeanTicks','actualShadeEvents','stockActuallyPaidShadedClone','actualDeferrals','actualOriginalMothersWithDeferral','actualSameMothersLaterTrueSeeds','actualLaterTrueSeeds','normalKnownEnds'):continue
  delta=1 if name in ('rootsAt7','edibleAt7') else 2 if 'Meal' in name or 'Births' in name or name=='seeds' else 5
  if 5*b[name]<4*a[name] and a[name]-b[name]>delta:regress.append(name)
 if b['edibleAt7']<a['edibleAt7'] and 'edibleAt7' not in regress:regress.append('edibleAt7')
 if n not in ordinary and b['normalF0MeanTicks']<0.95*a['normalF0MeanTicks'] and a['normalF0MeanTicks']-b['normalF0MeanTicks']>D/4:
  regress.append('normalF0MeanTicks')
 worthwhile=b["actualOriginalMothersWithDeferral"]>=3 and b["actualSameMothersLaterTrueSeeds"]>=2
 worthwhile=worthwhile and b["seeds"]>=a["seeds"]+max(5,(a["seeds"]+9)//10)
 positive=worthwhile and not regress and b["edibleAt7"]>=a["edibleAt7"]+1 and b["rootsAt7"]>=a["rootsAt7"] and (
      b["lateLeafMeals"]>=a["lateLeafMeals"] and b["lateLeafMeals"]>0 or b["lateFoliage"]>a["lateFoliage"] and b["seeds"]>=a["seeds"])
 report.append(dict(case=n,stock=a,deferredDarkClone=b,materialRegression=regress,sameActualMothersLaterBirthAndNetSeedCriterion=worthwhile,provenCropGain=positive,
   stockAndCandidateWindows=[a["actualShadeEvents"],b["actualShadeEvents"]],
   actualF0AtLeast1000=(a['seeds']>=1000,b['seeds']>=1000) if n not in ordinary else None))
proven={int(v['case'][1:4]) for v in report if v['provenCropGain'] and v['case'] in ordinary}
proven_f0=sum(v['provenCropGain'] and v['case'] not in ordinary for v in report)
bad=sum(bool(v['materialRegression']) for v in report)
qual=proven=={300,450} and bad==0
result=dict(status='R201_STABLE_SHADE_RESERVE_GAIN_REQUIRES_INDEPENDENT_RELEASE_GATE' if qual else 'R201_DARK_CLONE_DEFERRAL_NO_ADMISSION',
 positiveOrdinarySizes=sorted(proven),positiveActual100FounderCases=proven_f0,substantiveRegressions=bad,
 fieldOnly=True,noProductionAction=True,notFullREPRO10=True,notLIFE120=True,report=report)
out.write_text(json.dumps(result,sort_keys=True,indent=2)+"\n")
print(result['status'])
