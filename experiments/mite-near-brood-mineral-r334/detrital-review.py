"""Independent passive observer; not a gate on R334's physical result."""
from pathlib import Path
import json,hashlib,sys,os
read=lambda p:json.loads(p.read_bytes())
dig=lambda p:hashlib.sha256(p.read_bytes()).hexdigest()
raw,out=map(Path,sys.argv[1:]);results=[]
for env in ('grassland','wetland'):
 d=raw/('r334-f0-'+env)
 files={p.relative_to(d).as_posix():dig(p)for p in d.rglob('*')if p.is_file()}
 seal={p.removeprefix('./'):h for h,p in(l.split('  ',1)for l in(d/'evidence.sha256').read_text().splitlines())}
 assert seal=={p:h for p,h in files.items()if p!='evidence.sha256'}
 assert (d/'source').read_text().splitlines()==[os.environ['GITHUB_SHA'],'5cb81060dec156b9c3192f00fdd579b1a1d6621c','826e480b79b182483c8b572a928661675d4957f6']
 b=read(d/'window.json');assert b['environment']==env and b['normalAge'] and len(b['founders'])==100
 assert 'MITE_WINDOW_NEUTRAL' in(d/'neutral.log').read_text()
 z=b['actualDetritalAlternativeExposureNotMeals'];assert z['actualGroups']==['F0','otherGenerationsAndResidents']
 assert len(z['actualCounterNames'])==12 and len(z['actualRepeatedOpportunityCountsNotMeals'])==2
 for g,c in enumerate(z['actualRepeatedOpportunityCountsNotMeals']):
  assert len(c)==12 and all(0<=y<=c[0]for y in c) and c[5]+c[6]==c[4] and c[7]<=min(c[4],c[2]) and all(c[k]<=c[4]for k in range(8,12))
  q=z['actualDistinctMiteIds'][g];n=z['actualDistinctOwnerExistingBroodIntervals'][g];sites=z['actualDistinctPhysicalOrganicSites'][g];w=z['actualFirstRealAdjacentUnconsumedWitness'][g]
  assert 0<=q<=n<=c[4] and 0<=sites<=8*c[4] and (w is None)==(c[4]==0)
  if w:
   assert w['actualF0']==(g==0) and (w['actualMite']in {x['id']for x in b['founders']})==(g==0)
   assert w['actualMiteBeforeMealChoice']['species']=='Mite' and w['actualMiteBeforeMealChoice']['ra']<=79
   size=read(d/'opening.json')['size'];i=w['actualMitePosition'];assert w['actualFullFourDecayCapacityAdjacentOrganicBefore']
   for j,cell,t in w['actualFullFourDecayCapacityAdjacentOrganicBefore']:
    assert i!=j and max(abs(i//size-j//size),abs(i%size-j%size))<=1 and cell['species']=='Organic' and cell['rb']<=92 and t>0
 results.append({'environment':env,'actualObservationOnly':z,'actualNeutralControlSHA':files['neutral.log'],'actualRawSHA':files['window.json']})
out.mkdir(parents=True,exist_ok=True)
(out/'summary.json').write_text(json.dumps({'actualSource':os.environ['GITHUB_SHA'],'independentPhysicalResearchResultsNotGatedByThisObserver':True,'noMealOrResourceTransferClaim':True,'actualPassiveOpportunityResults':results},indent=2,sort_keys=True)+'\n')
