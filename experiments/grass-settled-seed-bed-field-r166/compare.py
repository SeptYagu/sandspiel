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
 d=base/f'r166-world-{case}-{arm}'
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
 alive={z[0]:z for z in x['durable']}
 assert len(alive)==len(x['durable'])
 for child,(c,i,tick,sample,edible,mother,seed_birth,first_move) in alive.items():
  assert c==child and child>i and i in ids and mother==ids[i][1] and seed_birth==ids[i][2]
  assert seed_birth<=tick<=start+CUT*D and 7*D<=sample-tick<8*D and type(edible) is bool
  assert first_move is None or first_move>=tick
 observed={v['seed']:v for v in x['actualFirstLineageDeferred']}
 assert len(observed)==len(x['actualFirstLineageDeferred'])<=x['actualAllDefers']
 for seed,f in observed.items():
  b=f['firstRealDefer']; c=f['actualChildAndBirth']
  assert seed in ids and f['mother']==ids[seed][1]
  assert f['seedBorn']==ids[seed][2] and f['seedBorn']<=b['tick'] and seed==b['stillTrueSeedOwner'] and b['paidNothing']
  assert b['seed']+1==b['realOrganic'] and b['realOrganic']+1==b['oldDescendTarget']
  assert f['actualSeedTerminal']==ids[seed][4]
  if f['actualSeedTerminal'] is not None:assert f['actualSeedTerminal'][0]>=b['tick']
  if c is not None:
   assert c[0]>seed and c[1]>=b['tick'] and f['actualSeedTerminal']==[c[1],'Germinated']
 edible_deferred=sum(1 for child,v in alive.items() if v[4] and v[1] in observed and v[7] is not None and v[7]<=v[2]
    and observed[v[1]]['actualChildAndBirth']==[child,v[2]])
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
  'actualDeferredAttempts':x['actualAllDefers'],'distinctTrueDirectDeferredSeeds':len(observed),'deferredEdibleAt7':edible_deferred,
  'normalF0MeanTicks':mean(e-start for _,e,_ in p.values()) if f0 else None}
 return values

ordinary={'g300-s','w300-u','g450-a','w450-w'}
labs=['g300-s','w300-u','g450-a','w450-w','f0-g-s','f0-g-a']
report=[]
for n in labs:
 o,c=[load(n,x) for x in ('control','settle')]
 assert o['opening']==c['opening'] and o['budget']==c['budget'] and o['roster']==c['roster']
 assert o['days'][0]==c['days'][0] and o['actualAllDefers']==0
 a=metrics(o);b=metrics(c)
 if b['actualDeferredAttempts']==0:
  assert {k:v for k,v in o.items() if k!='arm'}=={k:v for k,v in c.items() if k!='arm'}
 regress=[]
 for name in a:
  if name in ('normalF0MeanTicks','actualDeferredAttempts','distinctTrueDirectDeferredSeeds','deferredEdibleAt7'):continue
  delta=1 if name in ('rootsAt7','edibleAt7') else 2 if 'Meals' in name or 'Births' in name or name=='seeds' else 5
  if 5*b[name]<4*a[name] and a[name]-b[name]>delta:regress.append(name)
 if n not in ordinary and b['normalF0MeanTicks']<0.95*a['normalF0MeanTicks'] and a['normalF0MeanTicks']-b['normalF0MeanTicks']>D/4:
  regress.append('normalF0MeanTicks')
 positive=n in ordinary and b['distinctTrueDirectDeferredSeeds']>=3 and b['deferredEdibleAt7']>=1 and b['edibleAt7']>=a['edibleAt7']+2 and b['rootsAt7']>=a['rootsAt7']+1
 report.append(dict(case=n,stock=a,settle=b,materialRegression=regress,ordinaryPhysicalAndEdibleGain=positive,
   actualF0AtLeast1000=(a['seeds']>=1000,b['seeds']>=1000) if n not in ordinary else None))
positives=sum(v['ordinaryPhysicalAndEdibleGain'] for v in report)
bad=sum(bool(v['materialRegression']) for v in report)
qual=positives>=2 and bad==0
result=dict(status='R166_FIELD_NET_GAIN_REQUIRES_INDEPENDENT_RELEASE_GATE' if qual else 'R166_NO_RELEASE_FROM_FIELD_SCREEN',
 positiveOrdinaryCases=positives,substantiveRegressions=bad,fieldOnly=True,noProductionAction=True,report=report)
out.write_text(json.dumps(result,sort_keys=True,indent=2)+'\n')
print(result['status'])
sys.exit(0 if qual else 2)
