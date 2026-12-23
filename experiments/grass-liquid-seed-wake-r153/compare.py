from hashlib import sha256
from pathlib import Path
from collections import Counter
import json,os,re,sys
src,out=map(Path,sys.argv[1:])
cases=('w300-s','w300-u','w450-u','w450-a')
D=9600
def valid(folder,name):
 p=src/folder;m=p/'evidence.sha256'; known={}
 for line in m.read_text().splitlines():
  h,n=line.split('  ./',1)
  assert re.fullmatch('[0-9a-f]{64}',h) and re.fullmatch('[.A-Za-z0-9_-]+',n) and n not in known
  assert sha256((p/n).read_bytes()).hexdigest()==h;known[n]=h
 assert {j.name for j in p.iterdir() if j.is_file()}==set(known)|{'evidence.sha256'}
 assert (p/'source').read_text().splitlines()[0]==os.environ['GITHUB_SHA']
 assert known['Cargo.lock']=='d9da96469540b2ca4a8849c567ef226e497addfd6c091976cdddef195b525dff'
 return json.loads((p/name).read_bytes())
g=valid('r153-guard','guard.json')
assert g['native'] and len(g['checks'])==5 and all(x['physicalObserverSame'] for x in g['checks'])
assert [(x['dx'],x['dry'],x['covered'],x['actualNativeWaterAndSeed'],x['strictBank'])
        for x in g['checks']]==[(2,False,False,1,1),(-1,False,False,1,1),(2,True,False,1,0),(2,False,True,1,0),(2,False,False,0,0)]
assert [x['seedSpecies'] for x in g['checks'][:4]]==[19]*4 and g['checks'][4]['seedSpecies']!=19
all_worlds=[]
for c in cases:
 on=valid('r153-world-'+c+'-on','native.json'); off=valid('r153-world-'+c+'-off','native.json')
 assert on['case']==off['case']==c and on['arm']=='on' and off['arm']=='off'
 assert on['opening']==off['opening'] and on['checks']==off['checks'] and len(on['checks'])==36
 assert on['normalAge']==off['normalAge'] is True and off['trace'] is None
 start=on['opening']['openingTick']; end=on['checks'][-1][1]
 assert all(t==start+day*D and day==i and w==on['checks'][0][-1] for i,(day,t,h,r,w) in enumerate(on['checks']))
 assert end==start+35*D
 r=on['trace']; first=r['firstSameSeedActualSurface']; entries=r['bankSameSeedFate']; nb=len(entries)
 assert len(first)<=r['boardRealParentSeeds'] and nb<=len(first) and nb<=r['strictBankEvents']<=r['allActualMovingWaterEvents']
 assert len({x['trueSeed'] for x in entries})==nb
 fate=Counter(); owners=set(); coords=set(); origin=0
 for x in entries:
  seed,owner,rec,raw=x['trueSeed'],x['trueParent'],x['strictBank'],x['priorSurface']
  assert first[str(seed)]==raw and raw['seed']==rec['seed']==seed and rec['bed'] is not None and rec['stored_water']>0 and rec['stored_mineral']>0
  assert rec['dx'] in (-2,-1,1,2) and x['trueBorn']<=raw['at']<=rec['at']<start+28*D and rec['at']+7*D<=end
  owners.add(owner);coords.add(rec['bed']);origin+=int(rec['from_initial_plant'])
  k=x['seedEndpoint']
  if k and k[0]<=rec['at']+7*D:
   assert k[0]>=rec['at']
   if k[1]=='Germinated':assert x['actualOlderStockGerm'] and x['actualOlderStockGerm'][1]==k[0]
   fate[k[1]]+=1
  else:fate['AliveAtWindowOrLaterEnd']+=1
 lost=sum(v for k,v in fate.items() if k not in ('Germinated','AliveAtWindowOrLaterEnd'))
 passed=nb>=8 and lost>=3
 all_worlds.append({"case":c,"worldSize":on['opening']['n'],"stage":"untreated-stock",
    "realParentGreenSeeds":r['boardRealParentSeeds'],"actualSeedSurfaceEvents":r['allActualMovingWaterEvents'],
    "strictBankEvents":r['strictBankEvents'],"distinctActuallyExposedTrueSeeds":len(first),
    "strictDistinctSeeds":nb,"strictOriginalSeedFamily":origin,"distinctTrueSourceParents":len(owners),"distinctBankCoords":len(coords),
    "datedOriginalStockFate7":dict(fate),"nonGerminatedKnownTerminalBy7":lost,"qualifiesFutureConsideration":passed})
qualify=sorted({j['worldSize'] for j in all_worlds if j['qualifiesFutureConsideration']})
ok=(qualify==[300,450])
result={"status":"R153_AMBIENT_EVIDENCE_FOR_CAUSAL_SEED_TEST" if ok else "R153_EXPOSURE_NOT_SUPPORTED",
    "nativePhysicalGuards":g,"worlds":all_worlds,"notSeedMovementOrNewBirth":True,"noTreatment":True,"noProduction":True}
out.write_text(json.dumps(result,sort_keys=True,indent=2)+'\n')
print(result["status"]);sys.exit(0 if ok else 2)
