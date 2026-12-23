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
 d=base/f'r200-world-{case}-{arm}'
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
 moves=x["actualDrySoilCarry"];trace=moves["actualBodies"]
 assert moves["wholeYoungCropWindows"]==sum(q["windows"] for q in trace)
 assert moves["wholePlantMoves"]==sum(q["actualCarry"] is not None for q in trace)
 assert len(trace)==len({q["id"] for q in trace})
 paid_own7=set();mothers=set();carried=set()
 for q in trace:
  i=q["id"];o=q["oldOpportunity"];z=q["actualCarry"];food=q["actualOwnedFoodAt7"]
  assert o["wholePlant"]==i and o["paidSeed"]==q["seed"]<i
  assert q["nativePlantBorn"]==o["nativePlantBorn"]<=o["tick"]<o["nativePlantBorn"]+D
  assert o["dx"] in (-1,1) and o["body"]+1==o["soil"] and o["bodyTo"]+1==o["soilTo"]
  assert o["bodyBefore"]["species"]=="Plant" and o["soilBefore"]["species"]=="Soil" and o["soilBefore"]["rb"]==0
  assert o["trueSoilHeatBefore"]>0 and 3<=o["trueBodyHeatBefore"]<=42 and q["windows"]>=1
  if z:
   assert all(z[k]==o[k] for k in ("wholePlant","paidSeed","tick","body","bodyTo","soil","soilTo","dx","nativeBirthStamp"))
   assert z["soilNow"]["species"]=="Soil" and z["bodyNow"]["species"]=="Plant"
   assert (o["trueBodyHeatBefore"],o["trueSoilHeatBefore"])==(z["trueBodyHeatAfter"],z["trueSoilHeatAfter"])
   assert all(o["bodyBefore"][k]==z["bodyNow"][k] and o["soilBefore"][k]==z["soilNow"][k] for k in ("ra","rb"))
   carried.add(i)
  if food is not None:
   assert food[:3]==[i,q["seed"],q["nativePlantBorn"]] and 7*D<=food[3]-q["nativePlantBorn"]<8*D
   if z and q["eligibleFirstFamily"] and q["seed"] in ids and q["nativePlantBorn"]<=start+CUT*D:
    paid_own7.add(i);mothers.add(q["seedMother"])
 alive={z[0]:z for z in x['durable']}
 assert len(alive)==len(x['durable'])
 real={int(k):v for k,v in x['realGerms'].items()}
 for k,v in real.items():
  if k in ids:assert v[0]>k and ids[k][4]==[v[1],'Germinated']
 for child,(c,i,tick,sample,edible,mother,seed_birth) in alive.items():
  assert c==child and child>i and i in ids and mother==ids[i][1] and seed_birth==ids[i][2]
  assert seed_birth<=tick<=start+CUT*D and 7*D<=sample-tick<8*D and type(edible) is bool
  assert real[i]==[child,tick]
 assert paid_own7<=set(alive)
 for i in paid_own7:assert alive[i][4]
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
  'actualDrySoilWindows':moves["wholeYoungCropWindows"],'actualWholePlantMoves':moves["wholePlantMoves"],
  'distinctActualCarriedPlants':len(carried),'actualCarriedDirectFoodAt7':len(paid_own7),'actualTrueMothersWithCarriedFoodAt7':len(mothers),
  'lateLeafMealEnergy':ds[42]['typedMealEnergy'][0]-ds[28]['typedMealEnergy'][0],
  'lateSeedMealEnergy':ds[42]['typedMealEnergy'][1]-ds[28]['typedMealEnergy'][1],
  'lateFungusMealEnergy':ds[42]['typedMealEnergy'][2]-ds[28]['typedMealEnergy'][2],
  'directGerms':sum(k in ids for k in real),'actualStandardCohortSize':len(life),
  'normalKnownEnds':sum(e is not None for _,e in life.values()),
  'normalF0MeanTicks':mean(e-start for _,e,_ in p.values()) if f0 else None}
 return values

ordinary={'w300-s','g300-a','w450-u','m450-a'}
labs=['w300-s','g300-a','w450-u','m450-a','f0-g-s','f0-g-a']
assert {p.name for p in base.iterdir()}=={f'r200-world-{n}-{arm}' for n in labs for arm in ('off','on')}
report=[]
for n in labs:
 o,c=[load(n,x) for x in ('off','on')]
 assert o['opening']==c['opening'] and o['budget']==c['budget'] and o['roster']==c['roster']
 assert o['days'][0]==c['days'][0] and o['actualDrySoilCarry']['wholePlantMoves']==0
 a=metrics(o);b=metrics(c)
 if b['actualWholePlantMoves']==0:
  assert {k:v for k,v in o.items() if k!='arm'}=={k:v for k,v in c.items() if k!='arm'}
 regress=[]
 for name in a:
  if name in ('normalF0MeanTicks','actualDrySoilWindows','actualWholePlantMoves','distinctActualCarriedPlants','actualCarriedDirectFoodAt7','actualTrueMothersWithCarriedFoodAt7','normalKnownEnds'):continue
  delta=1 if name in ('rootsAt7','edibleAt7') else 2 if 'Meal' in name or 'Births' in name or name=='seeds' else 5
  if 5*b[name]<4*a[name] and a[name]-b[name]>delta:regress.append(name)
 if b['edibleAt7']<a['edibleAt7'] and 'edibleAt7' not in regress:regress.append('edibleAt7')
 if n not in ordinary and b['normalF0MeanTicks']<0.95*a['normalF0MeanTicks'] and a['normalF0MeanTicks']-b['normalF0MeanTicks']>D/4:
  regress.append('normalF0MeanTicks')
 worthwhile=b["actualCarriedDirectFoodAt7"]>=2 and b["actualTrueMothersWithCarriedFoodAt7"]>=2
 positive=worthwhile and not regress and b["edibleAt7"]>=a["edibleAt7"]+1 and b["rootsAt7"]>=a["rootsAt7"] and (
      b["lateLeafMeals"]>=a["lateLeafMeals"] and b["lateLeafMeals"]>0 or b["lateFoliage"]>a["lateFoliage"] and b["seeds"]>=a["seeds"])
 report.append(dict(case=n,stock=a,drySoilCarry=b,materialRegression=regress,actualMatchedNewEdibleSeedDescendants=worthwhile,provenCropGain=positive,
   stockAndCandidateWindows=[z["actualDrySoilCarry"]["wholeYoungCropWindows"] for z in (o,c)],
   actualF0AtLeast1000=(a['seeds']>=1000,b['seeds']>=1000) if n not in ordinary else None))
proven={int(v['case'][1:4]) for v in report if v['provenCropGain'] and v['case'] in ordinary}
proven_f0=sum(v['provenCropGain'] and v['case'] not in ordinary for v in report)
bad=sum(bool(v['materialRegression']) for v in report)
qual=proven=={300,450} and bad==0
result=dict(status='R200_ACTUAL_CARRIED_GRASS_GAIN_REQUIRES_INDEPENDENT_RELEASE_GATE' if qual else 'R200_DRY_SOIL_CARRY_FIELD_NO_ADMISSION',
 positiveOrdinarySizes=sorted(proven),positiveActual100FounderCases=proven_f0,substantiveRegressions=bad,
 fieldOnly=True,noProductionAction=True,notFullREPRO10=True,notLIFE120=True,report=report)
out.write_text(json.dumps(result,sort_keys=True,indent=2)+"\n")
print(result['status'])
