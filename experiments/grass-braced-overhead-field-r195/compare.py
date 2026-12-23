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
 d=base/f'r195-world-{case}-{arm}'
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
 upper=x["actualBracedOverhead"];trace=upper["actualDistinct"]
 assert upper["contacts"]==sum(q["visits"] for q in trace)
 assert 0<=upper["totalPaidW"]<=upper["retained"]<=upper["contacts"]
 assert 0<=upper["totalPaidN"]<=upper["retained"]
 assert len(trace)==len({q["id"] for q in trace})
 actual_paid_ids=set();true_eligible_own7=set();ordinary_retained=set()
 for q in trace:
  i=q["id"]; initial=q["first"];ret=q["firstRetention"];pay=q["actualPaid"];own7=q["sameOwnerOrdinaryRootEdibleAt7"];end=q["originalIndependentEnd"]
  assert initial["realID"]==i and initial["source"]==initial["upper"]+1 and initial["actualUpperSoil"]["species"]=="Soil"
  assert initial["actualUpperSoil"]["ra"]>=1 and initial["actualUpperSoil"]["rb"]>=1 and initial["oldPhysicalCell"]["species"]=="Plant"
  assert q["trueBirth"]<=initial["tick"]<=start+END*D and q["visits"]>0
  if ret:
   assert ret[0]==initial["tick"] and ret[1:3]==[initial["source"],initial["upper"]] and all(v in (0,1) for v in ret[3:])
   ordinary_retained.add(i)
  if pay:
   assert ret and initial["tick"]<=pay[0]<=start+END*D and all(d in (0,1) for d in pay[3:]) and sum(pay[3:])>0
   actual_paid_ids.add(i)
  if own7 is not None:
   assert 7*D<=own7-q["trueBirth"]<8*D and (end is None or own7<end[0])
   if pay and q["fromActualSeed"] and not q["isNaturalArrival"] and q["trueBirth"]<=start+CUT*D and pay[0]<own7:
    true_eligible_own7.add(i)
  if q["actualWholeDetached"] is not None:
   assert end==[q["actualWholeDetached"],"Detached"] and initial["tick"]<=end[0]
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
  'actualSupportedEvents':upper["retained"],'realPaidParents':len(actual_paid_ids),
  'actualPaidThenOwn7Edible':len(true_eligible_own7),'actualAdmittedParentIDs':len(ordinary_retained),
  'actualStockEligibleContacts':upper["contacts"],
  'lateLeafMealEnergy':ds[42]['typedMealEnergy'][0]-ds[28]['typedMealEnergy'][0],
  'lateSeedMealEnergy':ds[42]['typedMealEnergy'][1]-ds[28]['typedMealEnergy'][1],
  'lateFungusMealEnergy':ds[42]['typedMealEnergy'][2]-ds[28]['typedMealEnergy'][2],
  'directGerms':sum(k in ids for k in real),'actualStandardCohortSize':len(life),
  'normalKnownEnds':sum(e is not None for _,e in life.values()),
  'normalF0MeanTicks':mean(e-start for _,e,_ in p.values()) if f0 else None}
 return values

ordinary={'m300-s','w300-u','m450-a','g450-w'}
labs=['m300-s','w300-u','m450-a','g450-w','f0-g-s','f0-g-a']
assert {p.name for p in base.iterdir()}=={f'r195-world-{n}-{arm}' for n in labs for arm in ('off','on')}
report=[]
for n in labs:
 o,c=[load(n,x) for x in ('off','on')]
 assert o['opening']==c['opening'] and o['budget']==c['budget'] and o['roster']==c['roster']
 assert o['days'][0]==c['days'][0] and o['actualBracedOverhead']['retained']==0
 a=metrics(o);b=metrics(c)
 if b['actualSupportedEvents']==0:
  assert {k:v for k,v in o.items() if k!='arm'}=={k:v for k,v in c.items() if k!='arm'}
 regress=[]
 for name in a:
  if name in ('normalF0MeanTicks','actualSupportedEvents','realPaidParents','actualPaidThenOwn7Edible','actualAdmittedParentIDs','actualStockEligibleContacts','normalKnownEnds'):continue
  delta=1 if name in ('rootsAt7','edibleAt7') else 2 if 'Meal' in name or 'Births' in name or name=='seeds' else 5
  if 5*b[name]<4*a[name] and a[name]-b[name]>delta:regress.append(name)
 if b['edibleAt7']<a['edibleAt7'] and 'edibleAt7' not in regress:regress.append('edibleAt7')
 if n not in ordinary and b['normalF0MeanTicks']<0.95*a['normalF0MeanTicks'] and a['normalF0MeanTicks']-b['normalF0MeanTicks']>D/4:
  regress.append('normalF0MeanTicks')
 worthwhile=b["actualPaidThenOwn7Edible"]>=2 and b["realPaidParents"]>=2
 positive=worthwhile and not regress and b["edibleAt7"]>=a["edibleAt7"]+1 and b["rootsAt7"]>=a["rootsAt7"] and (
      b["lateLeafMeals"]>=a["lateLeafMeals"] and b["lateLeafMeals"]>0 or b["lateFoliage"]>a["lateFoliage"] and b["seeds"]>=a["seeds"])
 report.append(dict(case=n,stock=a,braced=b,materialRegression=regress,realPaidAndOrdinaryEdibleAtSeven=worthwhile,provenCropGain=positive,
   realContactAndWholeDetached=[(z["actualBracedOverhead"]["contacts"],sum(q["actualWholeDetached"] is not None for q in z["actualBracedOverhead"]["actualDistinct"])) for z in (o,c)],
   actualF0AtLeast1000=(a['seeds']>=1000,b['seeds']>=1000) if n not in ordinary else None))
proven={int(v['case'][1:4]) for v in report if v['provenCropGain'] and v['case'] in ordinary}
proven_f0=sum(v['provenCropGain'] and v['case'] not in ordinary for v in report)
bad=sum(bool(v['materialRegression']) for v in report)
qual=proven=={300,450} and bad==0
result=dict(status='R195_ACTUAL_BRACED_SURVIVAL_GAIN_REQUIRES_INDEPENDENT_RELEASE_GATE' if qual else 'R195_BRACED_FIELD_NO_ADMISSION',
 positiveOrdinarySizes=sorted(proven),positiveActual100FounderCases=proven_f0,substantiveRegressions=bad,
 fieldOnly=True,noProductionAction=True,notFullREPRO10=True,notLIFE120=True,report=report)
out.write_text(json.dumps(result,sort_keys=True,indent=2)+"\n")
print(result['status'])
