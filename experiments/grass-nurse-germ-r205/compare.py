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
 d=base/f'r205-world-{case}-{arm}'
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
 trace=x["nursing"];assert len({q["id"] for q in trace})==len(trace)
 actual={};seen=set();actual_same={};same_parents=set();all_parents=set();nurse_foils=0
 for q in trace:
  tag=q['id'];m=q['mother'];s=q['first'];p=q['actualPaid']
  assert s['id']==tag and s['actualMother']==m and s['fromOwnMother']==(m==s['hostOwner'])
  assert q['eligible']>=1 and start<=q['born']==s['seedBorn']<=s['tick']<=start+END*D
  assert s['host']==s['i']+1 and s['rootKind'] in ('Soil','Organic') and s['rootTemp']>0 and 1<=s['visited']<=64
  assert 2<=s['hostW']<=6 and 1<=s['hostN']<=14 and s['hostE']>0 and 0<=s['seedW']<6 and 0<=s['seedN']<14
  counted=q['actualFamily'] and tag in ids
  if counted:
   assert m==ids[tag][1] and q['born']==ids[tag][2]
   if s['tick']<=start+CUT*D:
    seen.add(tag);all_parents.add(m)
  if p is not None:
   z=p['trace'];assert z['id']==tag and q['born']==z['seedBorn'] and s['tick']<=z['tick']<=start+END*D
   assert z['host']==z['i']+1 and z['actualMother']==m and z['fromOwnMother']==(m==z['hostOwner'])
   assert z['rootKind'] in ('Soil','Organic') and z['rootTemp']>0 and 1<=z['visited']<=64
   assert (p['hostWAfter'],p['hostNAfter'],p['hostEAfter'])==(z['hostW']-1,z['hostN']-1,z['hostE'])
   assert p['hostWAfter']>=1 and p['hostNAfter']>=0 and p['child']>tag
   actual[tag]=p
   if counted:
    assert ids[tag][4]==[z['tick'],'Germinated'] and real[tag]==[p['child'],z['tick']]
    if z['tick']<=start+CUT*D:
     if z['fromOwnMother']:
      actual_same[tag]=p['child'];same_parents.add(m)
     else:nurse_foils+=1
 actual_roots=[r for v,r in alive.items() if actual_same.get(r[1])==v]
 values.update(actualFirstFamilyPossible=len(seen),possibleMothers=len(all_parents),
   qualifyingTrialsAllGrains=sum(r['eligible'] for r in trace),actualPaidAll=len(actual),
   actualSameMotherFirstFamilyPaid=len(actual_same),actualSameMotherPaidDistinctMothers=len(same_parents),
   actualOtherNurseOriginPaid=nurse_foils,actualSameMotherOwnRootsAt7=len(actual_roots),actualSameMotherOwnFoodAt7=sum(z[4] for z in actual_roots))
 return values

ordinary={'w300-s','g300-a','w450-u','m450-a'}
labs=['w300-s','g300-a','w450-u','m450-a','f0-g-s','f0-g-a']
assert {p.name for p in base.iterdir()}=={f'r205-world-{n}-{a}' for n in labs for a in ('off','on')}
report=[]
evidence={'actualFirstFamilyPossible','possibleMothers','qualifyingTrialsAllGrains','actualPaidAll','actualSameMotherFirstFamilyPaid',
  'actualSameMotherPaidDistinctMothers','actualOtherNurseOriginPaid','actualSameMotherOwnRootsAt7','actualSameMotherOwnFoodAt7'}
for n in labs:
 a0,b0=[load(n,k) for k in ('off','on')]
 assert a0['opening']==b0['opening'] and a0['budget']==b0['budget'] and a0['roster']==b0['roster']
 assert a0['days'][0]==b0['days'][0]
 a,b=metrics(a0),metrics(b0);assert a['actualPaidAll']==0
 if not b['qualifyingTrialsAllGrains']:
  assert {k:v for k,v in a0.items() if k!='arm'}=={k:v for k,v in b0.items() if k!='arm'}
 reg=[]
 for name in a:
  if name in evidence|{'normalF0MeanTicks','normalKnownEnds'}:continue
  delta=1 if name in ('rootsAt7','edibleAt7') else 2 if 'Meal' in name or 'Births' in name or name=='seeds' else 5
  if 5*b[name]<4*a[name] and a[name]-b[name]>delta:reg.append(name)
 if b['edibleAt7']<a['edibleAt7'] and 'edibleAt7' not in reg:reg.append('edibleAt7')
 if n not in ordinary and b['normalF0MeanTicks']<0.95*a['normalF0MeanTicks'] and a['normalF0MeanTicks']-b['normalF0MeanTicks']>D/4:
  reg.append('normalF0MeanTicks')
 age_guard=b['actualSameMotherFirstFamilyPaid']>=8 and b['actualSameMotherPaidDistinctMothers']>=5 and b['actualSameMotherOwnFoodAt7']>=1
 ownfood=b['edibleAt7']>=a['edibleAt7']+1 and b['rootsAt7']>=a['rootsAt7']
 late=(b['lateLeafMeals']>=a['lateLeafMeals'] and b['lateLeafMeals']>0) or (
   b['lateFoliage']>=a['lateFoliage']+max(5,(a['lateFoliage']+9)//10))
 pos=not reg and age_guard and ownfood and late and b['seeds']>=a['seeds']
 report.append(dict(case=n,stock=a,rootedLiveNurse=b,groundedOwnFoodProof=pos,materialRegression=reg,
  actualF0AtLeast1000=(a['seeds']>=1000,b['seeds']>=1000) if n not in ordinary else None))
sizes={int(z['case'][1:4]) for z in report if z['case'] in ordinary and z['groundedOwnFoodProof']}
bad=sum(bool(z['materialRegression']) for z in report)
qual=sizes=={300,450} and not bad
status='R205_NURSING_OWN_ROOT_GAIN_REQUIRES_RELEASE_GATE' if qual else 'R205_ROOTED_LIVE_NURSE_NO_ADMISSION'
d=dict(status=status,positiveOrdinarySizes=sorted(sizes),substantiveRegressions=bad,noPublication=True,
  notLIFE120=True,notFullRepro10=True,report=report)
out.write_text(json.dumps(d,sort_keys=True,indent=2)+"\n")
print(status)
