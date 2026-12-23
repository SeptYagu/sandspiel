from pathlib import Path
from hashlib import sha256
import json,os,sys
p,out=map(Path,sys.argv[1:])
C={300:('g300-s','w300-a'),450:('g450-u','w450-s')}
A=('bare','soil','litter')
D=9600;END=28;CUT=21
native_guards=('five_arrivals_require_free_sites_and_conserve_material','arrivals_use_seeded_opportunities_and_do_not_replace_founders')
result=[]
for size,cases in C.items():
 d=p/f'r217-real-{size}'
 route=lambda s,a:f'worlds/{s}/{a}/'
 names={'Cargo.lock','rustc.txt','source','allow','build.log','local-binary.sha256'}|{f'{x}.log' for x in native_guards}|{
  route(k,a)+v for k in cases for a in A for v in ('opening.json','native.json','native.log')}
 found={}
 for entry in (d/'evidence.sha256').read_text().splitlines():
  h,n=entry.split('  ./',1);assert n in names and n not in found and sha256((d/n).read_bytes()).hexdigest()==h
  found[n]=h
 assert set(found)==names
 assert {v.relative_to(d).as_posix() for v in d.rglob('*') if v.is_file()}==names|{'evidence.sha256'}
 assert found['Cargo.lock']=='d9da96469540b2ca4a8849c567ef226e497addfd6c091976cdddef195b525dff'
 assert (d/'rustc.txt').read_text().strip()=='rustc 1.100.1 (20ddd0171 2026-11-25)'
 assert (d/'source').read_text().splitlines()[0]==os.environ['GITHUB_SHA']
 for a in native_guards:assert 'test result: ok. 1 passed; 0 failed' in (d/f'{a}.log').read_text()
 for k in cases:
  records={}
  for a in A:
   w=d/route(k,a);x=json.loads((w/'native.json').read_bytes())
   assert x['case']==k and x['arm']==a and x['opening']==json.loads((w/'opening.json').read_bytes())
   assert 'test result: ok. 1 passed; 0 failed' in (w/'native.log').read_text()
   assert x['normalAge'] and x['nativeStock'] and x['opening']['n']==size and x['opening']['recipe']['noStartingSeeds']
   assert len(x['days'])==END+1
   assert all(v['day']==j and v['tick']==x['opening']['openingTick']+j*D and v['budget']==x['budget'] and len(v['state'])==64
     and sum(v['water'])==x['budget'][0] and sum(v['minerals'])==x['budget'][1] for j,v in enumerate(x['days']))
   assert [x['opening']['W'],x['opening']['N']]==x['budget']
   assert not any(x['days'][0][f] for f in ('livingSeed','grass','fungi','mites','predators'))
   records[a]=x
  ref,soil,litter=(records[a] for a in A)
  metadata=lambda z:{n:v for n,v in z['opening'].items() if n not in ('arm','ShaCells','Organic','budgetWAndN')}
  assert metadata(ref)==metadata(soil)==metadata(litter)
  sites=litter['opening']['plan'];N=len(sites)
  assert N%3==0 and N>=9 and ref['opening']['ShaCells']==ref['opening']['originalBare']
  assert [x['opening']['Organic'] for x in (ref,soil,litter)]==[0,0,N]
  assert [x['opening']['budgetWAndN'] for x in (ref,soil,litter)]==[[0,0],[2*N,3*N],[2*N,3*N]]
  assert len({x['opening']['ShaCells'] for x in (ref,soil,litter)})==3
  for x in (ref,soil):
   assert not x['rawAmbientSeedIds'] and not x['actualOriginalPioneerPlants'] and not x['actualDirectParentedSeeds']
   assert not any(sum(q['ambientOnly'][2:]) or sum(q['realMeals']) or q['foliage'] for q in x['days'])
  f={x[0]:x for x in litter['actualOriginalPioneerPlants']}
  s={x[0]:x for x in litter['actualDirectParentedSeeds']}
  t={x[0]:x for x in litter['trueDirectGerminatedChildren']}
  ambient=set(litter['rawAmbientSeedIds'])
  assert len(f)==len(litter['actualOriginalPioneerPlants']) and len(s)==len(litter['actualDirectParentedSeeds'])
  assert len(t)==len(litter['trueDirectGerminatedChildren']) and not ambient.intersection(s)
  start=litter['opening']['openingTick']
  assert all(row[1] in ambient and row[2]>=start for row in f.values())
  assert all(row[1] in f and f[row[1]][2]<=row[2]<=start+CUT*D and (f[row[1]][3] is None or f[row[1]][3][0]>=row[2]) for row in s.values())
  assert all(row[1] in s and s[row[1]][2]<=row[2] and s[row[1]][3]==[row[2],'Germinated'] for row in t.values())
  def hardy(l):
   yes=[]
   for q in l:
    if q[4] is None:continue
    rooted,edible,at=q[4];assert type(rooted) is type(edible) is bool and (not edible or rooted) and 7*D<=at-q[2]<8*D
    if edible:yes.append(q[0])
   return yes
  good=hardy(f.values());following=hardy(t.values())
  first,latest=litter['days'][14],litter['days'][28]
  later=[v for v in litter['days'] if 15<=v['day']<=28]
  lateMeals=sum(latest['realMeals'][:2])-sum(first['realMeals'][:2])
  lateYoung=latest['trueMiteBirths']-first['trueMiteBirths']
  joint=sum(x['foliage']>0 and x['mites']>0 for x in later)
  warnings=[]
  metrics=(('literalWater',1,7),('literalWater',15,28),('warmFertileSurface',15,28))
  for m,lo,hi in metrics:
   scalar=lambda a:sum(t[m] for t in a['days'][lo:hi+1])
   u=scalar(litter)
   for ctr in (ref,soil):
    v=scalar(ctr)
    if 5*u<4*v and v-u>32:warnings.append([ctr['arm'],m,lo,hi,v,u])
  admitted=len(good)>=2 and len(s)>=5 and len(following)>=1 and joint>=4 and lateMeals>=2 and lateYoung>=1
  result.append(dict(case=k,size=size,initialWater=litter['opening']['Water'],terrainIsUnchangedOutsideExactPaidOverlay=True,
    trueAmbientSeedIds=len(ambient),trueNaturallyGerminatedParents=len(f),actuallyRootedEdibleFirstAtAge7=good,
    trueDirectNewGrains=len(s),trueIndependentDescendantsWithAge7Edible=following,lateJoint=joint,lateActualGrassMeals=lateMeals,
    trueLateMiteOffspring=lateYoung,nonlivingControlsRemainedBare=True,warnings=warnings,biologicalAdmit=admitted))
admit=not any(r['warnings'] for r in result) and {r['size'] for r in result if r['biologicalAdmit']}=={300,450}
sol='R217_ACTUAL_STOCK_HABITAT_ELIGIBLE_FOR_HELDOUT' if admit else 'R217_NO_OPTIONAL_SEEDLESS_HABITAT_ADMISSION'
out.write_text(json.dumps(dict(status=sol,unchangedEcologyRules=True,notDirect100To1000=True,notLife120=True,noRelease=True,result=result),indent=2,sort_keys=True)+'\n')
print(sol)
