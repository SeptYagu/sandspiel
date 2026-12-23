from pathlib import Path
import os,sys,json
from hashlib import sha256
from statistics import mean
D=9600
CUT=42
END=49
base,O=map(Path,sys.argv[1:])
sha=lambda b:sha256(b).hexdigest()
def load(case,arm):
 d=base/f'r178-world-{case}-{arm}'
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
 if not a['f0']:assert a['opening']==json.loads((d/'opening.json').read_bytes())
 return a

def metrics(x):
 f0=x['f0'];ds=x['days'];start=ds[0]['tick'];r=set(x['roster'])
 assert len(ds)==END+1 and all(v['tick']==start+i*D and i==v['day'] for i,v in enumerate(ds))
 assert all(len(v['actualMineralFlows'])==7 and v['actualMineralFlows'][:3]==[start,v['tick'],1] for v in ds)
 assert all(all(q>=p for p,q in zip(a['actualMineralFlows'][3:],b['actualMineralFlows'][3:])) for a,b in zip(ds,ds[1:]))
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
 founders=x['fungalFounders']
 assert len(founders)==len({r[0] for r in founders})==(4 if f0 else 0)
 assert all(p is not None and start<=p[0]<=start+END*D for _,p in founders)
 wood,litter,complete,clipped,potential=x['digestionCounts']
 assert 0<=potential<=clipped<=wood+complete<=wood+litter
 receipts={}
 for row in x['overflowRecipients']:
  u,b,arr,parent,finish,count,units,first,later=row
  assert u not in receipts and start<=b<=start+END*D and count>=1 and count<=units<=26*count
  assert finish is None or b<=finish[0]<=start+END*D
  t,donor,food,site,who,e,q,overflow,e0,e1,gift,same,temp,wet,full=first
  assert (same==(who==u)) and len({donor,food,site})==3 and start<t<=start+END*D and b<=t
  assert finish is None or t<=finish[0]
  assert 3<=temp<=42 and wet>=1 and 1<=e0<=20 and e0<e1<=44 and e1-e0==gift and full
  assert 0<gift<=overflow==e+q-100 and q in (8,26)
  if later:
   vent,where,source,g,actual_full=later
   assert t<vent<=(finish[0] if finish else start+END*D) and where==site and where!=source and g in (8,26)
  receipts[u]=row
 assert sum(v[5] for v in receipts.values())<=potential
 if x['arm']=='stock':assert not receipts
 triggered=[v for v in receipts.values() if v[7][0]<=start+CUT*D]
 sustained=[v for v in triggered if (v[4][0] if v[4] else start+END*D)-v[7][0]>=D]
 later_meals=[v[0] for v in sustained if v[8] is not None]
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
  'directGerms':sum(k in ids for k in real),'actualStandardCohortSize':len(life),
  'normalKnownEnds':sum(e is not None for _,e in life.values()),
  'first7ActualGrossSoilPurchases':ds[7]['actualMineralFlows'][3]-ds[0]['actualMineralFlows'][3],
  'normalF0MeanTicks':mean(e-start for _,e,_ in p.values()) if f0 else None}
 return values,dict(
  actualWoodMeals=wood,actualLitterMeals=litter,fullLitterMeals=complete,actualClippedMeals=clipped,
  trulyEligiblePhysicalRecipientEvents=potential,actualRecipients=[q[0] for q in triggered],
  recipientsObservedAliveAfterOneDay=[v[0] for v in sustained],sameRecipientAtSameSiteLaterMeal=later_meals,
  actualRecoveredEnergy=sum(v[6] for v in receipts.values()),
  normalOriginalFungiMeanTicks=(mean(p[0]-start for _,p in founders) if founders else None))

ORDINARY={'g300-s','w300-a','g450-u','w450-w'}
CASES=['g300-s','w300-a','g450-u','w450-w','f0-g-s','f0-g-a']
rows=[]
for case in CASES:
    a,b=load(case,'stock'),load(case,'share')
    for k in ('opening','roster','budget'):assert a[k]==b[k]
    assert a['days'][0]==b['days'][0]
    before,p=metrics(a)
    after,q=metrics(b)
    adverse=[]
    for key,x in before.items():
        if key in ('normalKnownEnds','normalF0MeanTicks','first7ActualGrossSoilPurchases'):continue
        y=after[key]
        min_delta=1 if key in ('rootsAt7','edibleAt7') else 2 if 'Meals' in key or 'Births' in key or key=='seeds' else 5
        if 5*y<4*x and x-y>min_delta:adverse.append(key)
    if case not in ORDINARY:
        x=before['normalF0MeanTicks'];y=after['normalF0MeanTicks']
        if y<0.95*x and x-y>D/4:adverse.append('normalF0MeanTicks')
    if not q['actualRecoveredEnergy']:assert a['days']==b['days'] and a['trueSeeds']==b['trueSeeds']
    positive=(len(q['actualRecipients'])>=3 and len(q['recipientsObservedAliveAfterOneDay'])>=2
        and len(q['sameRecipientAtSameSiteLaterMeal'])>=1
        and after['lateFungi']>=before['lateFungi']+max(5,(before['lateFungi']+9)//10)
        and (after['lateFungusMeals']>=before['lateFungusMeals']+2 or after['lateFungalBirths']>before['lateFungalBirths']))
    if case not in ORDINARY:
        x=p['normalOriginalFungiMeanTicks'];y=q['normalOriginalFungiMeanTicks']
        if y<0.9*x and x-y>D/8:adverse.append('normalOriginalFungiMeanTicks')
    rows.append(dict(case=case,stock=before,share=after,stockExposure=p,shareExposure=q,
                     majorRegression=adverse,trueMaterialGain=positive,
                     actual100To1000=None if case in ORDINARY else [before['seeds']>=1000,after['seeds']>=1000]))
good={r['case'] for r in rows if r['trueMaterialGain']}
passed=any(z.startswith('f0-') for z in good) and any('300' in z for z in good) and any('450' in z for z in good) and not any(z['majorRegression'] for z in rows)
out=dict(status='R178_FIELD_GAIN_NEEDS_INDEPENDENT_RELEASE_GATE' if passed else 'R178_NO_BROAD_NO_REGRESSION_RELEASE',
         fieldOnly=True,noProductionAction=True,admitted=sorted(good) if passed else [],results=rows)
O.write_text(json.dumps(out,indent=2,sort_keys=True)+chr(10))
print(out['status'])
sys.exit(0 if passed else 2)
