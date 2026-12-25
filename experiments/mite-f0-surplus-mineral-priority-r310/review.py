"""Real surplus producer mineral choice and separable seed fallback."""
import json,sys,collections
from pathlib import Path
P=Path(__file__).resolve().parent;prev=P.parent/'mite-f0-mineral-priority-r308'/'review.py'
scope={'__file__':str(prev)}
code=prev.read_text().split("\nif sys.argv[1]=='summary':",1)[0]
# The previous source's new-arm parser is built from the immutable R307 parser.
code=code.replace("('control','crown','crown-wet','crown-wet-mineral')","('control','crown','crown-wet','crown-wet-mineral','surplus-foliage','surplus-cluster')").replace("('crown-wet','crown-wet-mineral')","('crown-wet','crown-wet-mineral','surplus-foliage','surplus-cluster')")
exec(compile(code,str(prev),'exec'),scope)
read=scope['read'];one=scope['one'];check_seal=scope['check_seal'];base_summary=scope['summary'];records=scope['records'];choices=scope['choices'];locks=read(P/'prior-r308.json')
def surplus(d):
 a=read(d/'window.json');pol={'surplus-foliage':1,'surplus-cluster':2}[a['arm']]
 x=choices(d);rows=a['actualMineralChoices'];seeds=[]
 for r in rows:
  assert r['policy']==pol
  if r['rank']==0:
   b=r['actualFoodAfter'];assert b['species']==r['newFood']['species'] and b['ra']>=46 and b['rb']>>4>=1 and r['actualPartial']
  if r['rank']==2:
   assert pol==2 and r['localActualSeeds']>=2
   f=r['actualFoodLineage'];assert f is not None and f['actualBornTick']<=r['tick']
   assert r['actualFoodBirthStamp']>0
   seeds.append({'actualF0':r['actualF0'],'actualFoodAge':r['tick']-f['actualBornTick'],'actualFoodParent':f['actualParent'],'actualFoodArrival':f['actualArrival'],'actualParentSpecies':f['actualParentSpecies'],'actualFoodId':f['id']})
 return {**x,'actualProducerSurplusKept':True,'actualSelectedSeedOrigins':seeds}
if sys.argv[1]=='summary':
 A,B=map(Path,sys.argv[2:]);rows=[]
 for env in ('grassland','wetland'):
  for arm in ('surplus-foliage','surplus-cluster'):
   d=A/f'r310-f0-{env}-{arm}';check_seal(d);r=read(d/'summary.json');assert r['environment']==env and r['arm']==arm
   q=one(d/'window.json');assert all(r[k]==v for k,v in q.items());assert all(r[k]==v for k,v in surplus(d).items());rows.append(r)
 (B/'summary.json').write_text(json.dumps({'actualFourNewMatchedOrdinaryF0Fields':rows,'actualNoProduction':True,'actualSource':'5cb81060dec156b9c3192f00fdd579b1a1d6621c'},indent=2,sort_keys=True)+'\n')
else:
 old,prior,prev,new=map(Path,sys.argv[1:]);r=base_summary(old,prior,new);env=r['environment']
 assert check_seal(prev)==locks[env]['members']
 assert records(prev,'MITE_F0_START')==records(new,'MITE_F0_START')and records(prev,'MITE_F0_PLACED')==records(new,'MITE_F0_PLACED')
 assert (prev/'opening.json').read_bytes()==(new/'opening.json').read_bytes()
 assert (prev/'source').read_text().splitlines()[1:]==(new/'source').read_text().splitlines()[1:]
 earlier=read(prev/'summary.json');assert earlier['arm']=='crown-wet-mineral'
 q=one(prev/'window.json');assert all(earlier[k]==v for k,v in q.items());assert all(earlier[k]==v for k,v in choices(prev).items())
 # This is the true original previous candidate, not a synthetic surrogate.
 r['actualPreviousR308MineralPriority']=earlier
 r.update(surplus(new));(new/'summary.json').write_text(json.dumps(r,indent=2,sort_keys=True)+'\n')
