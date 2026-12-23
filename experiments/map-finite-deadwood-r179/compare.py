from pathlib import Path
import os,sys,json
from hashlib import sha256
D=9600
CUT=42
END=49
base,O=map(Path,sys.argv[1:])
sha=lambda b:sha256(b).hexdigest()
def load(case,arm):
 d=base/f'r179-world-{case}-{arm}'
 led={}
 assert (d/'source').read_text().splitlines()[0]==os.environ['GITHUB_SHA']
 for row in (d/'evidence.sha256').read_text().splitlines():
  h,n=row.split('  ./',1)
  assert n not in led and '/' not in n and sha((d/n).read_bytes())==h
  led[n]=h
 assert set(led)=={p.name for p in d.iterdir() if p.is_file()}-{'evidence.sha256'}
 assert led['Cargo.lock']=='d9da96469540b2ca4a8849c567ef226e497addfd6c091976cdddef195b525dff'
 a=json.loads((d/'native.json').read_bytes())
 assert a['case']==case and a['arm']==arm and a['normalAge'] and not a['f0']
 if not a['f0']:assert a['opening']==json.loads((d/'opening.json').read_bytes())
 return a

def metrics(x):
 ds=x['days'];start=ds[0]['tick'];r=set(x['roster'])
 assert len(ds)==END+1 and all(v['tick']==start+i*D and i==v['day'] for i,v in enumerate(ds))
 assert all(len(v['actualMineralFlows'])==7 and v['actualMineralFlows'][:3]==[start,v['tick'],1] for v in ds)
 assert all(all(q>=p for p,q in zip(a['actualMineralFlows'][3:],b['actualMineralFlows'][3:])) for a,b in zip(ds,ds[1:]))
 assert len(r)==len(x['roster'])==x['opening']['Seed']
 assert all(v['budget']==x['budget'] and sum(v['water'])==x['budget'][0] and sum(v['minerals'])==x['budget'][1] for v in ds)
 p={t[0]:t for t in x['parents']}
 assert not p and not x['parents']
 ids={v[0]:v for v in x['trueSeeds']};assert len(ids)==len(x['trueSeeds'])==ds[-1]['seeds']
 for i,q in ids.items():
  assert i>q[1] and start<=q[2]<=start+CUT*D and start<=q[3]<=q[2]
 life={row[0]:row[1:] for row in x['actualCohortLifetimes']}
 assert len(life)==len(x['actualCohortLifetimes'])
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
 plan={p['i']:p for p in x['opening']['plan']}
 opening=x['opening'];n=opening['n']
 assert 4<=len(plan)==len(opening['plan'])<=(8 if n==300 else 12)
 entries={}
 sites=set();pay=set()
 for site,row in plan.items():
  assert row['s']==site+1 and site==row['x']*n+row['y'] and 3<=row['minDist']<=24
  assert all(abs(row['x']-other)>=(15 if n==300 else 19) for other in sites)
  sites.add(row['x'])
  assert [i for i,_ in row['donors']]==list(range(site+4,site+8))
  assert all(v>=2 and i not in pay and i not in plan for i,v in row['donors'])
  pay.update(i for i,_ in row['donors'])
 assert len(pay)==4*len(plan)
 for row in x['nativeWoodMeals']:
  owner,eater,site,tick,planned,born,arrival,end,wood_before,litter_at_payment=row
  assert start<=born<=tick<=start+END*D and (end is None or tick<=end[0]<=start+END*D)
  assert type(arrival) is bool and type(planned) is bool
  assert wood_before['species']=='Wood' and litter_at_payment['species']=='Organic' 
  assert type(eater) is int and type(site) is int and 0<=eater<n*n and 0<=site<n*n and eater!=site
  assert abs(eater//n-site//n)+abs(eater%n-site%n)==1
  assert planned==(x['arm']=='wood' and site in plan)
  if planned and tick<=start+CUT*D:
   if site not in entries:entries[site]=row
   else:assert entries[site][3]<=tick
 occupants=set(v[0] for v in entries.values())
 persisted={v[0] for v in entries.values() if (v[7][0] if v[7] else start+END*D)-v[3]>=D}
 late=[v for v in ds if 29<=v['day']<=42];early=[v for v in ds if 1<=v['day']<=14]
 values={'earlyFoliage':sum(v['foliage'] for v in early),'lateFoliage':sum(v['foliage'] for v in late),
  'lateTreeLeaves':sum(v['treeLeaves'] for v in late),'lateTreeSeeds':sum(v['treeSeeds'] for v in late),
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
  'lateTreeLeafMeals':ds[42]['typedMeals'][3]-ds[28]['typedMeals'][3],
  'lateTreeSeedMeals':ds[42]['typedMeals'][4]-ds[28]['typedMeals'][4],
  'latePredatorMeals':ds[42]['typedMeals'][5]-ds[28]['typedMeals'][5],
  'seeds':len(ids),'rootsAt7':len(alive),'edibleAt7':sum(z[4] for z in alive.values()),
  'directGerms':sum(k in ids for k in real),'actualStandardCohortSize':len(life),
  'normalKnownEnds':sum(e is not None for _,e in life.values()),
  'first7ActualGrossSoilPurchases':ds[7]['actualMineralFlows'][3]-ds[0]['actualMineralFlows'][3],
  'normalPlantMeanKnownTicks':sum(e[0]-b for b,e in life.values() if e is not None)/sum(e is not None for _,e in life.values()) if any(e is not None for _,e in life.values()) else None}
 return values,dict(actualNativeWoodMeals=len(x['nativeWoodMeals']), actualWoodMealSites=len({v[2] for v in x['nativeWoodMeals']}),
   actualPlannedSitesConsumed=len(entries),actualFungusOwnersAtPlannedSites=sorted(occupants),
   actualFungusOwnersAtPlannedSitesAliveNextDay=sorted(persisted),
   firstConsumptionAtPlannedSites=[entries[i] for i in sorted(entries)])

CASES=['g300-s','w300-a','g450-u','w450-w']
rows=[]
for case in CASES:
    a,b=load(case,'stock'),load(case,'wood')
    for k in ('roster','budget'):assert a[k]==b[k]
    am,bm=a['opening'],b['opening']
    skip={'arm','ShaCells'}
    assert {k:v for k,v in am.items() if k not in skip}=={k:v for k,v in bm.items() if k not in skip}
    assert am['ShaCells']==am['BaseShaCells'] and bm['ShaCells']==bm['WoodShaCells'] and am['ShaCells']!=bm['ShaCells']
    assert am['geometryOnlyNotEcologicalGain'] and bm['geometryOnlyNotEcologicalGain']
    ad,bd=a['days'][0],b['days'][0]
    for k in ('day','tick','budget','seeds','grass','foliage','seedsInStock','fungi','mites','predators','organic',
              'naturalArrivalsNotOffspring','typedMeals','actualMineralFlows','treeLeaves','treeSeeds'):
       assert ad[k]==bd[k]
    assert ad['state']!=bd['state'] and ad['water']==bd['water']
    assert ad['fungi']==ad['mites']==ad['predators']==ad['treeLeaves']==ad['treeSeeds']==ad['realWoodCells']==0
    assert bd['realWoodCells']==len(bm['plan'])
    before,p=metrics(a)
    after,q=metrics(b)
    adverse=[]
    for key,x in before.items():
        if key in ('normalKnownEnds','normalPlantMeanKnownTicks','first7ActualGrossSoilPurchases'):continue
        y=after[key]
        min_delta=1 if key in ('rootsAt7','edibleAt7') else 2 if 'Meals' in key or 'Births' in key or key=='seeds' else 5
        if 5*y<4*x and x-y>min_delta:adverse.append(key)
    positive=(q['actualPlannedSitesConsumed']>=2 and len(q['actualFungusOwnersAtPlannedSites'])>=2
      and len(q['actualFungusOwnersAtPlannedSitesAliveNextDay'])>=1
      and after['lateFungi']>=before['lateFungi']+max(5,(before['lateFungi']+9)//10)
      and (after['lateFungusMeals']>=before['lateFungusMeals']+2 or after['lateFungalBirths']>before['lateFungalBirths']))
    rows.append(dict(case=case,stock=before,wood=after,stockExposure=p,woodExposure=q,
                  majorRegression=adverse,trueMaterialGain=positive,paidRealWoodCells=len(bm['plan'])))
good={r['case'] for r in rows if r['trueMaterialGain']}
passed=any('300' in z for z in good) and any('450' in z for z in good) and not any(z['majorRegression'] for z in rows)
out=dict(status='R179_FIELD_GAIN_NEEDS_SEPARATE_VERSIONED_MAP_AND_RELEASE_GATE' if passed else 'R179_NO_ADMISSIBLE_FINITE_DEADWOOD_MAP_GAIN',
         fieldOnly=True,noProductionAction=True,admitted=sorted(good) if passed else [],results=rows)
O.write_text(json.dumps(out,indent=2,sort_keys=True)+chr(10))
print(out['status'])
sys.exit(0 if passed else 2)
