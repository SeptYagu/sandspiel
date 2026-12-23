from pathlib import Path
from hashlib import sha256
import json,os,sys
p,out=map(Path,sys.argv[1:]);C={300:('g300-s','w300-a'),450:('g450-u','w450-s')}
D=9600;END=28;CUT=21
native_guards=('five_arrivals_require_free_sites_and_conserve_material','arrivals_use_seeded_opportunities_and_do_not_replace_founders')
rows=[]
for size,cases in C.items():
 d=p/f'r217b-real-{size}'
 expected={'Cargo.lock','rustc.txt','source','allow','build.log','local-binary.sha256'}|{f'{x}.log' for x in native_guards}|{
  f'worlds/{k}/litter/{n}' for k in cases for n in ('opening.json','native.json','native.log')}
 seen={}
 for line in (d/'evidence.sha256').read_text().splitlines():
  h,n=line.split('  ./',1);assert n in expected and n not in seen and sha256((d/n).read_bytes()).hexdigest()==h;seen[n]=h
 assert set(seen)==expected and {x.relative_to(d).as_posix() for x in d.rglob('*') if x.is_file()}==expected|{'evidence.sha256'}
 assert seen['Cargo.lock']=='d9da96469540b2ca4a8849c567ef226e497addfd6c091976cdddef195b525dff'
 assert (d/'rustc.txt').read_text().strip()=='rustc 1.100.1 (20ddd0171 2026-11-25)'
 assert (d/'source').read_text().splitlines()[0]==os.environ['GITHUB_SHA']
 for n in native_guards:assert 'test result: ok. 1 passed; 0 failed' in (d/f'{n}.log').read_text()
 for k in cases:
  w=d/'worlds'/k/'litter';x=json.loads((w/'native.json').read_bytes());m=json.loads((w/'opening.json').read_bytes())
  assert 'test result: ok. 1 passed; 0 failed' in (w/'native.log').read_text()
  assert x['case']==k and x['arm']=='litter' and m==x['opening'] and m['n']==size
  assert x['normalAge'] and x['nativeStock'] and m['recipe']['noStartingSeeds']
  assert len(x['days'])==END+1
  assert all(v['tick']==m['openingTick']+j*D and v['day']==j and len(v['state'])==64 and
       [sum(v['water']),sum(v['minerals'])]==v['budget']==x['budget'] for j,v in enumerate(x['days']))
  ambient=set(x['rawAmbientSeedIds']);f={v[0]:v for v in x['actualOriginalPioneerPlants']}
  children={v[0]:v for v in x['actualDirectParentedSeeds']};plant={v[0]:v for v in x['trueDirectGerminatedChildren']}
  assert len(ambient)==x['days'][-1]['ambientOnly'][2]
  assert len(f)==len(x['actualOriginalPioneerPlants']) and len(children)==len(x['actualDirectParentedSeeds'])
  assert len(plant)==len(x['trueDirectGerminatedChildren']) and not ambient.intersection(children)
  assert len({v[1] for v in f.values()})==len(f)
  assert all(v[1] in ambient and v[2]>=m['openingTick'] for v in f.values())
  assert all(v[1] in f and f[v[1]][2]<=v[2]<=m['openingTick']+CUT*D and (f[v[1]][3] is None or v[2]<=f[v[1]][3][0]) for v in children.values())
  assert all(v[1] in children and children[v[1]][3]==[v[2],'Germinated'] and v[2]>=children[v[1]][2] for v in plant.values())
  def edible(group):
   ys=[]
   for v in group.values():
    if v[4] is not None:
     root,food,at=v[4];assert isinstance(root,bool) and isinstance(food,bool) and (not food or root)
     assert 7*D<=at-v[2]<8*D and at<=m['openingTick']+END*D
     if food:ys.append(v[0])
   return ys
  e1=edible(f);e2=edible(plant)
  rows.append(dict(case=k,size=size,daysCompared=END+1,ambientSeeds=len(ambient),actualIndependentPioneerPlants=len(f),
     pioneerAgeSevenRootedEdible=e1,trueDirectParentedGrains=len(children),actualIndependentSons=len(plant),ownAgeSevenRootedEdible=e2))
result=dict(status='R217B_CORRECTED_NATIVE_LINEAGES_AWAIT_CROSS_ARTIFACT_COMPARE',correctedObservationOnly=True,
  notStandaloneThreeArmScienceVerdict=True,noRelease=True,rows=rows)
out.write_text(json.dumps(result,indent=2,sort_keys=True)+'\n');print(result['status'])
