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
 d=base/f'r189-world-{case}-{arm}'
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
 droplet=x['nativeFallingLiquid']
 eligible=droplet['actualEligibleFallingRolls']; kept=droplet['actualRetainedLiquid']
 assert 0<=droplet['distinctActualSoilSites']<=kept<=eligible<=droplet['allActualNativeFallingVaporRolls']
 assert 0<=droplet['distinctActualDryRootOwners']<=kept
 assert (droplet['firstOpportunity'] is not None)==(eligible>0)
 assert (droplet['firstHold'] is not None)==(kept>0)
 if droplet['firstHold'] is not None:
  hold=droplet['firstHold'];height=hold['h']
  assert 2<=hold['soil']-hold['source']<=4 and hold['soil']//height==hold['source']//height
  assert abs(hold['root']-hold['soil'])==height and hold['soilTemp']>0
  assert hold['sourceCell']['species']=='Water' and hold['soilCell']['species']=='Soil'
  assert hold['soilCell']['rb']<=1 and hold['soilCell']['ra']>0 and hold['rootBefore']['species']=='Plant'
  assert (hold['rootBefore']['rb'] & 15)<=1 and 6<=hold['sourceTemp']<100
  assert hold==droplet['firstOpportunity']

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
  'actualHeldLiquid':kept,'actualDryRootOwners':droplet['distinctActualDryRootOwners'],
  'realReceiverSites':droplet['distinctActualSoilSites'],
  'lateLeafMealEnergy':ds[42]['typedMealEnergy'][0]-ds[28]['typedMealEnergy'][0],
  'lateSeedMealEnergy':ds[42]['typedMealEnergy'][1]-ds[28]['typedMealEnergy'][1],
  'lateFungusMealEnergy':ds[42]['typedMealEnergy'][2]-ds[28]['typedMealEnergy'][2],
  'directGerms':sum(k in ids for k in real),'actualStandardCohortSize':len(life),
  'normalKnownEnds':sum(e is not None for _,e in life.values()),
  'normalF0MeanTicks':mean(e-start for _,e,_ in p.values()) if f0 else None}
 return values

ordinary={'g300-s','w300-u','g450-a','w450-w'}
labs=['g300-s','w300-u','g450-a','w450-w','f0-g-s','f0-g-a']
assert {p.name for p in base.iterdir()}=={f'r189-world-{n}-{arm}' for n in labs for arm in ('off','on')}
report=[]
for n in labs:
 o,c=[load(n,x) for x in ('off','on')]
 assert o['opening']==c['opening'] and o['budget']==c['budget'] and o['roster']==c['roster']
 assert o['days'][0]==c['days'][0] and o['nativeFallingLiquid']['actualRetainedLiquid']==0
 assert o['nativeFallingLiquid']['firstOpportunity']==c['nativeFallingLiquid']['firstOpportunity']
 a=metrics(o);b=metrics(c)
 if b['actualHeldLiquid']==0:
  assert {k:v for k,v in o.items() if k!='arm'}=={k:v for k,v in c.items() if k!='arm'}
 regress=[]
 for name in a:
  if name in ('normalF0MeanTicks','actualHeldLiquid','actualDryRootOwners','realReceiverSites','normalKnownEnds'):continue
  delta=1 if name in ('rootsAt7','edibleAt7') else 2 if 'Meal' in name or 'Births' in name or name=='seeds' else 5
  if 5*b[name]<4*a[name] and a[name]-b[name]>delta:regress.append(name)
 if b['edibleAt7']<a['edibleAt7'] and 'edibleAt7' not in regress:regress.append('edibleAt7')
 if n not in ordinary and b['normalF0MeanTicks']<0.95*a['normalF0MeanTicks'] and a['normalF0MeanTicks']-b['normalF0MeanTicks']>D/4:
  regress.append('normalF0MeanTicks')
 worthwhile=b['actualHeldLiquid']>=8 and b['actualDryRootOwners']>=3 and b['realReceiverSites']>=3
 positive=worthwhile and not regress and b['seeds']>=a['seeds']+max(5,(a['seeds']+9)//10) and b['edibleAt7']>=a['edibleAt7']+1 and b['rootsAt7']>=a['rootsAt7'] and (b['lateFoliage']>a['lateFoliage'] or b['lateLeafMeals']>a['lateLeafMeals'])
 report.append(dict(case=n,stock=a,liquid=b,materialRegression=regress,realRootFacingLiquidHeld=worthwhile,provenCropGain=positive,
   actualOldFallingAndRootGeometry=[[z['nativeFallingLiquid'][k] for k in ('allActualNativeFallingVaporRolls','actualEligibleFallingRolls','actualRetainedLiquid','distinctActualSoilSites','distinctActualDryRootOwners')] for z in (o,c)],
   actualF0AtLeast1000=(a['seeds']>=1000,b['seeds']>=1000) if n not in ordinary else None))
proven={int(v['case'][1:4]) for v in report if v['provenCropGain'] and v['case'] in ordinary}
proven_f0=sum(v['provenCropGain'] and v['case'] not in ordinary for v in report)
bad=sum(bool(v['materialRegression']) for v in report)
qual=proven=={300,450} and proven_f0>=1 and bad==0
result=dict(status='R189_FIELD_NET_GAIN_REQUIRES_INDEPENDENT_RELEASE_GATE' if qual else 'R189_FALLING_LIQUID_NO_ADMISSION',
 positiveOrdinarySizes=sorted(proven),positiveActual100FounderCases=proven_f0,substantiveRegressions=bad,
 fieldOnly=True,noProductionAction=True,notFullREPRO10=True,notLIFE120=True,report=report)
out.write_text(json.dumps(result,sort_keys=True,indent=2)+"\n")
print(result['status'])
