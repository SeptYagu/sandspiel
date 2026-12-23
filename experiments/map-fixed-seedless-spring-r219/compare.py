from pathlib import Path
from hashlib import sha256
import json,os,sys
p,out=map(Path,sys.argv[1:])
plans={'spring-a':719027731,'spring-b':2166136261,'spring-c':3947001123}
arms=('bare','soil','litter')
guards=('five_arrivals_require_free_sites_and_conserve_material','arrivals_use_seeded_opportunities_and_do_not_replace_founders')
D=9600;END=42
results=[];common=None
for k,rng in plans.items():
 d=p/f'r219-real-{k}'
 def route(a):return f'worlds/{k}/{a}/'
 names={'Cargo.lock','rustc.txt','source','allow','build.log','local-binary.sha256'}|{f'{x}.log' for x in guards}|{
  route(a)+v for a in arms for v in ('opening.json','native.json','native.log')}
 found={}
 for entry in (d/'evidence.sha256').read_text().splitlines():
  h,n=entry.split('  ./',1)
  assert n in names and n not in found and sha256((d/n).read_bytes()).hexdigest()==h
  found[n]=h
 assert set(found)==names
 assert {v.relative_to(d).as_posix() for v in d.rglob('*') if v.is_file()}==names|{'evidence.sha256'}
 assert found['Cargo.lock']=='d9da96469540b2ca4a8849c567ef226e497addfd6c091976cdddef195b525dff'
 assert (d/'rustc.txt').read_text().strip()=='rustc 1.100.1 (20ddd0171 2026-11-25)'
 assert (d/'source').read_text().splitlines()[0]==os.environ['GITHUB_SHA']
 for q in guards:assert 'test result: ok. 1 passed; 0 failed' in (d/f'{q}.log').read_text()
 records={}
 for a in arms:
  w=d/route(a)
  x=json.loads((w/'native.json').read_bytes())
  assert x['case']==k and x['arm']==a and x['opening']==json.loads((w/'opening.json').read_bytes())
  assert 'test result: ok. 1 passed; 0 failed' in (w/'native.log').read_text()
  z=x['opening']
  assert x['normalAge'] and x['nativeStock'] and z['n']==450 and z['recipe']['noStartingSeeds']
  assert z['seed']=='R217-paid-seedless-spring-banks' and z['recipe']['version']==3
  assert z['evolution']==z['recipe']['simulationSeed']==rng
  assert z['env']=='wetland' and z['season']=='spring' and z['openingTick']==0
  assert z['Water']==z['connectedLiteralWater']>=2600
  assert len(x['days'])==END+1 and all(v['day']==j and v['tick']==j*D and len(v['state'])==64
   and v['budget']==x['budget'] and sum(v['water'])==x['budget'][0] and sum(v['minerals'])==x['budget'][1]
   for j,v in enumerate(x['days']))
  assert [z['W'],z['N']]==x['budget']
  assert not any(x['days'][0][f] for f in ('livingSeed','grass','fungi','mites','predators'))
  records[a]=x
 ref,soil,litter=(records[a] for a in arms)
 def metadata(z):
  return {n:v for n,v in z['opening'].items() if n not in ('arm','ShaCells','Organic','budgetWAndN')}
 assert metadata(ref)==metadata(soil)==metadata(litter)
 N=len(litter['opening']['plan']);assert N==12 and ref['opening']['ShaCells']==ref['opening']['originalBare']
 assert [x['opening']['Organic'] for x in (ref,soil,litter)]==[0,0,N]
 assert [x['opening']['budgetWAndN'] for x in (ref,soil,litter)]==[[0,0],[2*N,3*N],[2*N,3*N]]
 fixed=([x['opening']['ShaCells'] for x in (ref,soil,litter)],ref['opening']['ShaHeat'],ref['opening']['plan'],litter['budget'])
 assert len(set(fixed[0]))==3
 if common is None:common=fixed
 assert fixed==common,'same fixed terrain/heat/stock, only evolution seed may differ'
 def validate(x):
  amb=set(x['rawAmbientSeedIds'])
  fs={r[0]:r for r in x['actualOriginalPioneerPlants']}
  ss={r[0]:r for r in x['actualDirectParentedSeeds']}
  cs={r[0]:r for r in x['trueDirectGerminatedChildren']}
  assert len(amb)==len(x['rawAmbientSeedIds'])
  assert len(fs)==len(x['actualOriginalPioneerPlants']) and len(ss)==len(x['actualDirectParentedSeeds']) and len(cs)==len(x['trueDirectGerminatedChildren'])
  assert amb.isdisjoint(ss) and amb.isdisjoint(fs) and ss.keys().isdisjoint(fs) and fs.keys().isdisjoint(cs)
  assert all(r[1] in amb and r[2]>=0 for r in fs.values())
  assert all(r[1] in fs and fs[r[1]][2]<=r[2]<=35*D and (fs[r[1]][3] is None or fs[r[1]][3][0]>=r[2]) for r in ss.values())
  assert all(r[1] in ss and ss[r[1]][2]<=r[2] and ss[r[1]][3]==[r[2],'Germinated'] for r in cs.values())
  for row in list(fs.values())+list(cs.values()):
   if row[4] is None:continue
   rooted,edible,t=row[4]
   assert type(rooted) is bool and type(edible) is bool and (not edible or rooted) and 7*D<=t-row[2]<8*D
  return amb,fs,ss,cs
 def window(x,baseline,cut,end,lo,hi):
  amb,fs,ss,cs=baseline
  first=[r[0] for r in fs.values() if r[4] is not None and r[4][1] and r[4][2]<=end*D]
  sc={r[0] for r in ss.values() if r[2]<=cut*D}
  own=[r[0] for r in cs.values() if r[1] in sc and r[4] is not None and r[4][1] and r[4][2]<=end*D]
  left,right=x['days'][lo-1],x['days'][hi]
  meals=sum(right['realMeals'][:2])-sum(left['realMeals'][:2])
  mites=right['trueMiteBirths']-left['trueMiteBirths']
  joint=sum(v['foliage']>0 and v['mites']>0 for v in x['days'][lo:hi+1])
  return dict(immigrantTotal=len(amb),trueOriginalPioneerTotal=len(fs),ownDay7EdibleInitialIds=first,
    directGrainCount=len(sc),ownDay7EdibleChildIds=own,jointDays=joint,actualGrassMeals=meals,trueMiteOffspring=mites)
 windows={}
 for a,x in records.items():
  lineage=validate(x)
  windows[a]={'original':window(x,lineage,21,28,15,28),'extended':window(x,lineage,35,42,29,42)}
 def admit(h):
  return len(h['ownDay7EdibleInitialIds'])>=2 and h['directGrainCount']>=5 and len(h['ownDay7EdibleChildIds'])>=1 and h['jointDays']>=4 and h['actualGrassMeals']>=2 and h['trueMiteOffspring']>=1
 def delta(w):
  ctl=[windows[a][w] for a in ('bare','soil')];h=windows['litter'][w]
  return all(h['directGrainCount']>o['directGrainCount'] and h['actualGrassMeals']>o['actualGrassMeals']
    and h['jointDays']>=o['jointDays'] and h['trueMiteOffspring']>=o['trueMiteOffspring'] for o in ctl)
 warnings=[]
 for met,lo,hi in (('literalWater',1,7),('literalWater',15,28),('literalWater',29,42),('warmFertileSurface',15,28),('warmFertileSurface',29,42)):
  def value(a):return sum(x[met] for x in a['days'][lo:hi+1])
  u=value(litter)
  for a in ('bare','soil'):
   v=value(records[a])
   if 5*u<4*v and v-u>32:warnings.append([a,met,lo,hi,v,u])
 wins={w:admit(h) and delta(w) for w,h in windows['litter'].items()}
 results.append(dict(case=k,evolution=rng,connectedLiquidAtOpening=ref['opening']['Water'],windows=windows,wins=wins,warnings=warnings,allWindowsPass=all(wins.values())))
ok=sum(x['allWindowsPass'] for x in results)>=2 and not any(x['warnings'] for x in results)
summary=dict(status='R219_FIXED_PROFILE_ELIGIBLE_FOR_PREVIEW_ONLY' if ok else 'R219_FIXED_PROFILE_NOT_ADMITTED',
             result=results,stockPhysics=True,noProductChange=True,notREPRO10=True,notLIFE120=True)
out.write_text(json.dumps(summary,indent=2,sort_keys=True)+'\n');print(summary['status'])
