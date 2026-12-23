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
 d=base/f'r202-world-{case}-{arm}'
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
  'lateLeafMealEnergy':ds[42]['typedMealEnergy'][0]-ds[28]['typedMealEnergy'][0],
  'lateSeedMealEnergy':ds[42]['typedMealEnergy'][1]-ds[28]['typedMealEnergy'][1],
  'lateFungusMealEnergy':ds[42]['typedMealEnergy'][2]-ds[28]['typedMealEnergy'][2],
  'directGerms':sum(k in ids for k in real),'actualStandardCohortSize':len(life),
  'normalKnownEnds':sum(e is not None for _,e in life.values()),
  'normalF0MeanTicks':mean(e-start for _,e,_ in p.values()) if f0 else None}
 trace=x["twoLayerWater"]; assert len({q["id"] for q in trace})==len(trace)
 actual={};focal_window=set();focal_last=0;eligible_mothers=set();native_paid_mothers=set();picked_ground={}
 for q in trace:
  tag=q['id'];h=q['first'];m=q['mother'];p=q['actualPaid']
  assert h['id']==tag and q['eligible']>=1 and 0<=q['lastUnit']<=q['eligible']
  assert start<=q['born']<=h['tick']<=start+END*D
  assert h['surfaceN']>0 and h['surfaceW']==0 and 1<=h['lowerW']<=6 and h['surfaceTemp']>0 and h['lowerTemp']>0
  assert 0<=h['originalSeedN']<14
  if q['firstStockReady'] is not None: assert q['born']<=q['firstStockReady']<=start+END*D
  counted=q['actualFamily'] and tag in ids
  if counted:
   assert m==ids[tag][1] and q['born']==ids[tag][2]
   if h['tick']<=start+CUT*D:
    focal_window.add(tag);eligible_mothers.add(m);focal_last+=int(q['lastUnit']>0)
  if p is not None:
   z=p['trace'];assert z['id']==tag and h['tick']<=z['tick']<=start+END*D and z['surfaceW']==0
   assert (p['topNAfter'],p['topWAfter'],p['lowerWAfter'])==(z['surfaceN']-1,0,z['lowerW']-1)
   assert z['surfaceTemp']>0 and z['lowerTemp']>0 and p['child']>tag
   actual[tag]=p
   if counted:
    assert real[tag]==[p['child'],z['tick']] and ids[tag][4]==[z['tick'],'Germinated']
    if z['tick']<=start+CUT*D:
     native_paid_mothers.add(m);picked_ground[tag]=p['child']
 paidroot=[r for c,r in alive.items() if picked_ground.get(r[1])==c]
 values.update(qualifyingActualFirstFamilyGrains=len(focal_window),qualifiedMotherCount=len(eligible_mothers),
    familyTouchedLastActualLowerWater=focal_last,qualifyingTrialsAllGrains=sum(q['eligible'] for q in trace),
    actualPaidAll=len(actual),firstFamilyRealPaid=len(picked_ground),
    firstFamilyRealPaidMothers=len(native_paid_mothers),firstFamilyRealPaidRootAt7=len(paidroot),
    firstFamilyRealPaidFoodAt7=sum(r[4] for r in paidroot))
 return values

ordinary={'w300-s','g300-a','w450-u','m450-a'}
labs=['w300-s','g300-a','w450-u','m450-a','f0-g-s','f0-g-a']
assert {p.name for p in base.iterdir()}=={f'r202-world-{n}-{arm}' for n in labs for arm in ('off','on')}
report=[]
evidence_metrics={'qualifyingActualFirstFamilyGrains','qualifiedMotherCount','familyTouchedLastActualLowerWater',
  'qualifyingTrialsAllGrains','actualPaidAll','firstFamilyRealPaid','firstFamilyRealPaidMothers','firstFamilyRealPaidRootAt7','firstFamilyRealPaidFoodAt7'}
for label in labs:
 o,c=[load(label,k) for k in ('off','on')]
 assert o['opening']==c['opening'] and o['budget']==c['budget'] and o['roster']==c['roster']
 assert o['days'][0]==c['days'][0]
 a,b=metrics(o),metrics(c)
 assert a['actualPaidAll']==0
 if not b['qualifyingTrialsAllGrains']:
  assert {k:v for k,v in o.items() if k!='arm'}=={k:v for k,v in c.items() if k!='arm'}
 regress=[]
 for name in a:
  if name in evidence_metrics|{'normalF0MeanTicks','normalKnownEnds'}:continue
  delta=1 if name in ('rootsAt7','edibleAt7') else 2 if 'Meal' in name or 'Births' in name or name=='seeds' else 5
  if 5*b[name]<4*a[name] and a[name]-b[name]>delta:regress.append(name)
 if b['edibleAt7']<a['edibleAt7'] and 'edibleAt7' not in regress:regress.append('edibleAt7')
 if label not in ordinary and b['normalF0MeanTicks']<0.95*a['normalF0MeanTicks'] and a['normalF0MeanTicks']-b['normalF0MeanTicks']>D/4:
  regress.append('normalF0MeanTicks')
 same_paid=b['firstFamilyRealPaid']>=8 and b['firstFamilyRealPaidMothers']>=5 and b['firstFamilyRealPaidFoodAt7']>=1
 more_edible=b['edibleAt7']>=a['edibleAt7']+1 and b['rootsAt7']>=a['rootsAt7']
 late=(b['lateLeafMeals']>=a['lateLeafMeals'] and b['lateLeafMeals']>0) or (
     b['lateFoliage']>=a['lateFoliage']+max(5,(a['lateFoliage']+9)//10))
 pos=same_paid and more_edible and late and not regress and b['seeds']>=a['seeds']
 report.append(dict(case=label,stock=a,existingWaterSplit=b,provenCropGain=pos,materialRegression=regress,
   actualF0AtLeast1000=(a['seeds']>=1000,b['seeds']>=1000) if label not in ordinary else None))
sizes={int(x['case'][1:4]) for x in report if x['case'] in ordinary and x['provenCropGain']}
width=sum(x['provenCropGain'] and x['case'] in ordinary for x in report)
reg=sum(bool(x['materialRegression']) for x in report)
qual=sizes=={300,450} and not reg
status='R202_BROAD_GENUINE_SPLIT_WATER_GAIN_REQUIRES_RELEASE_GATE' if qual else 'R202_TWO_LAYER_SEED_FIELD_NO_ADMISSION'
result=dict(status=status,positiveOrdinaryMaps=width,ordinarySizes=sorted(sizes),substantiveRegressions=reg,
   noPublication=True,notLIFE120=True,notFullREPRO10=True,report=report)
out.write_text(json.dumps(result,sort_keys=True,indent=2)+"\n")
print(status)
