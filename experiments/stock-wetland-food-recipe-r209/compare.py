from pathlib import Path
from hashlib import sha256
import json,os,sys
D=9600
base,out=map(Path,sys.argv[1:])
cases=('w300-a','w450-u')
arms=('default','holdout1','holdout2','holdout3')
expected={f'r209-world-{c}-{a}' for c in cases for a in arms}
assert expected=={p.name for p in base.iterdir()}
def sha(b):return sha256(b).hexdigest()
def read(c,arm):
 p=base/f'r209-world-{c}-{arm}';manifest={}
 for line in (p/'evidence.sha256').read_text().splitlines():
  h,n=line.split('  ./',1)
  assert n not in manifest and '/' not in n and sha((p/n).read_bytes())==h
  manifest[n]=h
 assert set(manifest)=={x.name for x in p.iterdir() if x.is_file()}-{'evidence.sha256'}
 assert (p/'source').read_text().splitlines()[0]==os.environ['GITHUB_SHA']
 assert manifest['Cargo.lock']=='d9da96469540b2ca4a8849c567ef226e497addfd6c091976cdddef195b525dff'
 v=json.loads((p/'native.json').read_bytes());r=v['opening'];ds=v['days']
 assert v['normalAge'] and v['untreated'] and v['case']==r['label']==c and v['arm']==r['arm']==arm
 assert json.loads((p/'opening.json').read_bytes())==r
 assert r['n']==int(c[1:4]) and r['env']=='wetland'
 seed_check=r['automaticEvolution'] if arm=='default' else int.from_bytes(sha256(f"R209-independent-stock-holdout|{c}|{arm}".encode()).digest()[:4],'little')
 assert r['evolution']==r['recipe']['simulationSeed']==seed_check
 assert r['recipe']==dict(kind='sandspiel-map-recipe',version=2,size=r['n'],environment=r['env'],seed=r['seed'],startSeason=r['season'],simulationSeed=r['evolution'])
 assert v['budget']==[r['W'],r['N']] and r['Water']>=r['largestLiquidPool']>=r['deepestLiquidColumn']>0
 assert len(v['roster'])==len(set(v['roster']))==r['Seed']
 assert len(ds)==57 and all(k['day']==i and k['tick']==r['openingTick']+i*D for i,k in enumerate(ds))
 assert all(len(k['state'])==64 and k['budget']==v['budget'] and sum(k['water'])==r['W'] and sum(k['minerals'])==r['N'] for k in ds)
 seeds=v['exactFirstLineageDirectNewGrassSeeds'];assert len(seeds)==len({n[0] for n in seeds})==ds[-1]['seeds']
 assert all(id>parent and r['openingTick']<t<=ds[-1]['tick'] for id,parent,t in seeds)
 for a,b in zip(ds,ds[1:]):
  assert all(b[f]>=a[f] for f in ('seeds','miteBirths','fungusBirths','predatorBirths'))
  assert len(a['typedMeals'])==len(b['typedMeals'])==6 and all(y>=x for x,y in zip(a['typedMeals'],b['typedMeals']))
 return v
def measure(v):
 r=v['opening'];d=v['days']
 def joint(row):return row['mites']>0 and row['foliage']>0
 def stretch(q):
  n=m=0
  for x in q:
   n=0 if joint(x) else n+1;m=max(n,m)
  return m
 def slice_result(a,b):
  m1=d[a-1];m2=d[b];q=d[a:b+1]
  return dict(samples=len(q),joint=sum(joint(x) for x in q),longestJointGap=stretch(q),
     actualMiteOffspring=m2['miteBirths']-m1['miteBirths'],
     actualFungalOffspring=m2['fungusBirths']-m1['fungusBirths'],
     actualGrassLeafMeals=m2['typedMeals'][0]-m1['typedMeals'][0],actualGrassSeedMeals=m2['typedMeals'][1]-m1['typedMeals'][1],
     actualFungusMeals=m2['typedMeals'][2]-m1['typedMeals'][2],
     liquidMin=min(x['water'][0] for x in q),finalMites=m2['mites'],finalAccessibleRootedFoliage=m2['foliage'],
     finalFungi=m2['fungi'],jointWithFungi=sum(joint(x) and x['fungi']>0 for x in q),
     minAccessibleRootedFoliage=min(x['foliage'] for x in q))
 short=slice_result(29,49);late=slice_result(50,56)
 available=r['largestLiquidPool']>=32 and r['deepestLiquidColumn']>=4
 plausible=available and short['joint']>=17 and short['longestJointGap']<=2 and short['actualMiteOffspring']>=10 and short['liquidMin']>=128
 plausible &= short['actualGrassLeafMeals']+short['actualGrassSeedMeals']>=25
 stable=bool(plausible and late['joint']>=4 and late['finalMites']>0 and late['finalAccessibleRootedFoliage']>0 and late['actualMiteOffspring']>=1
     and late['actualGrassLeafMeals']+late['actualGrassSeedMeals']>=1 and late['liquidMin']>=128)
 return dict(arm=v['arm'],recipe=r['recipe'],automaticEvolution=r['automaticEvolution'],openingSeedCount=r['Seed'],
   realPoolLargest=r['largestLiquidPool'],realPoolDepth=r['deepestLiquidColumn'],engineNeverChanged=True,
   originalFamilyGrassNewSeeds=d[-1]['seeds'],sample29to49=short,sample50to56=late,
   intermediateNaturalWindowEvidence=bool(plausible),qualifiesExactRecipe=stable,
   finalNaturalArrivalCountsNotOffspring=d[-1]['arrivalsNotBirths'])
results=[]
for c in cases:
 lane=[read(c,a) for a in arms];r=lane[0]['opening']
 for b in lane[1:]:
  for k in ('label','n','env','season','seed','openingTick','automaticEvolution','ShaCells','ShaHeat','W','N','Seed','Water','largestLiquidPool','deepestLiquidColumn'):
   assert r[k]==b['opening'][k]
  assert lane[0]['roster']==b['roster']
 assert len({b['opening']['evolution'] for b in lane})==4
 y=[measure(x) for x in lane];q=[v['arm'] for v in y if v['qualifiesExactRecipe']]
 robust='default' in q and len(q)>=3
 results.append(dict(case=c,holdouts=y,qualifiedExactRecipes=q,repeatedAcrossEvolutionSeeds=robust))
status='R209_ACTUAL_STOCK_RECIPES_QUALIFIED' if any(r['qualifiedExactRecipes'] for r in results) else 'R209_NO_EXACT_LONG_STOCK_RECIPE'
out.write_text(json.dumps(dict(status=status,observationOnly=True,notRelease=True,notRepro10=True,notLife120=True,
    results=results),sort_keys=True,indent=2)+'\n')
print(status)
