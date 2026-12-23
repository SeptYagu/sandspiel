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
 d=base/f'r206-world-{case}-{arm}'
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
 trace=x["lastWaterWindows"];assert len({q["id"] for q in trace})==len(trace)
 known={q["id"]:q for q in trace}
 for q in trace:
  f=q["first"]
  assert start<=f["tick"]<=start+END*D and q["affectedPasses"]>=1
  assert f["rootKind"] in ("Soil","Organic") and f["rootTemp"]>0 and f["light"]>=35
  assert f["w"]==1 and f["n"]>0 and f["i"]!=f["target"]
  assert 0<=f["raw"]<=76 and f["stock"]==max(f["raw"],min(f["raw"]+8,56))
  assert f["stock"]<f["hypothetical"]==min(f["raw"]+8,77)<=q["maxPossibleE"]<=77
  if q["actualFamily"]:assert q["id"] in life
 paid=x["actualPaidBranches"];positive={}
 for e in paid:
  m=e["owner"];z=e["child"];t=e["tick"]
  assert m in known and e["actualFamily"]==known[m]["actualFamily"]
  assert start<=known[m]["first"]["tick"]<=t<=start+END*D
  assert e["root"]!=e["j"] and e["i"]!=e["j"] and 65<=e["before"]<=77
  assert 0<=e["stock"]<e["before"] and e["motherAfter"][:1]==[0] and e["daughter"]==[1,0,30]
  assert type(e["seed"]) is bool and 0<=e["motherAfter"][1]<14 and e["motherAfter"][2]==e["before"]-30
  assert e["ordinaryGrowthGateWasClosed"]==(e["stock"]<65)
  assert e["ordinarySeedEnergyGateWasClosed"]==(e["seed"] and e["stock"]<77)
  if e["seed"]:assert z>m and e["before"]==77
  else:assert z==m
  if e["actualFamily"] and e["ordinarySeedEnergyGateWasClosed"] and t<=start+CUT*D:
   assert z not in positive and ids[z][1:3]==[m,t];positive[z]=m
 values.update(actualPaidBranchesAll=len(paid),actualCapWindowOwners=len(known),
  actualCapWindowPrimaryMothers=sum(x["actualFamily"] for x in trace),
  actualCapQualifiedDirectNewSeeds=len(positive),actualCapQualifiedDirectMothers=len(set(positive.values())),
  actualCapQualifiedSeedRootsAt7=sum(r[1] in positive for r in alive.values()),
  actualCapQualifiedSeedFoodAt7=sum(r[1] in positive and r[4] for r in alive.values()))
 return values

ordinary={'w300-s','g300-a','w450-u','m450-a'}
labs=['w300-s','g300-a','w450-u','m450-a','f0-g-s','f0-g-a']
assert {p.name for p in base.iterdir()}=={f'r206-world-{n}-{a}' for n in labs for a in ('off','on')}
report=[]
evidence={'actualPaidBranchesAll','actualCapWindowOwners','actualCapWindowPrimaryMothers',
 'actualCapQualifiedDirectNewSeeds','actualCapQualifiedDirectMothers','actualCapQualifiedSeedRootsAt7','actualCapQualifiedSeedFoodAt7'}
for n in labs:
 a0,b0=[load(n,k) for k in ('off','on')]
 assert a0['opening']==b0['opening'] and a0['budget']==b0['budget'] and a0['roster']==b0['roster']
 assert a0['days'][0]==b0['days'][0]
 a,b=metrics(a0),metrics(b0);assert a['actualPaidBranchesAll']==0
 if not b['actualCapWindowOwners']:
  assert {k:v for k,v in a0.items() if k!='arm'}=={k:v for k,v in b0.items() if k!='arm'}
 reg=[]
 for name in a:
  if name in evidence|{'normalF0MeanTicks','normalKnownEnds'}:continue
  delta=1 if name in ('rootsAt7','edibleAt7') else 2 if 'Meal' in name or 'Births' in name or name=='seeds' else 5
  if 5*b[name]<4*a[name] and a[name]-b[name]>delta:reg.append(name)
 if b['edibleAt7']<a['edibleAt7'] and 'edibleAt7' not in reg:reg.append('edibleAt7')
 if n not in ordinary and b['normalF0MeanTicks']<0.95*a['normalF0MeanTicks'] and a['normalF0MeanTicks']-b['normalF0MeanTicks']>D/4:
  reg.append('normalF0MeanTicks')
 recurring=b['actualCapQualifiedDirectNewSeeds']>=8 and b['actualCapQualifiedDirectMothers']>=5 and b['actualCapQualifiedSeedFoodAt7']>=1
 ownfood=b['edibleAt7']>=a['edibleAt7']+1 and b['rootsAt7']>=a['rootsAt7']
 late=(b['lateLeafMeals']>=a['lateLeafMeals'] and b['lateLeafMeals']>0) or (
   b['lateFoliage']>=a['lateFoliage']+max(5,(a['lateFoliage']+9)//10))
 gain=b['seeds']>=a['seeds']+max(5,(a['seeds']+9)//10)
 pos=not reg and recurring and ownfood and late and gain
 report.append(dict(case=n,stock=a,lastWaterCap=b,confirmedGroundedFoodAndDirectBirthGain=pos,
  materialRegression=reg,actualF0AtLeast1000=(a['seeds']>=1000,b['seeds']>=1000) if n not in ordinary else None))
sizes={int(z['case'][1:4]) for z in report if z['case'] in ordinary and z['confirmedGroundedFoodAndDirectBirthGain']}
bad=sum(bool(z['materialRegression']) for z in report)
qual=sizes=={300,450} and not bad
status='R206_LAST_WATER_REAL_GAIN_REQUIRES_NEXT_RELEASE_GATE' if qual else 'R206_LAST_WATER_CEILING_NO_ADMISSION'
d=dict(status=status,positiveOrdinarySizes=sorted(sizes),substantiveRegressions=bad,noPublication=True,
  notLIFE120=True,notFullRepro10=True,report=report)
out.write_text(json.dumps(d,sort_keys=True,indent=2)+"\n")
print(status)
