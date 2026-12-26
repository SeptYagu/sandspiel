import json,hashlib,sys
from pathlib import Path
r,o=map(Path,sys.argv[1:]);o.mkdir(exist_ok=True);rows=[]
for p in sorted(r.iterdir()):
 for l in (p/'evidence.sha256').read_text().splitlines():
  want,n=l.split(None,1);assert hashlib.sha256((p/n.removeprefix('./')).read_bytes()).hexdigest()==want
 x=json.loads((p/'result.json').read_text());assert x['samePhysicalAndLineageStateAsOriginalCandidateAll9'] and x['noOldBaselineRerun']
 assert len(x['actualEightDayExactFinalDefaultPhysicalTrajectory'])==9
 rows.append({'source':(p/'source').read_text().splitlines(),'binary':(p/'binary.sha256').read_text().strip(),'actual':x})
assert len(rows)==4 and {(r['actual']['actualEnvironment'],r['actual']['actualRecipe'])for r in rows}=={(e,s)for e in ('grassland','wetland')for s in ('default','seed-free')}
assert len({tuple(r['source'])for r in rows})==1 and len({r['binary']for r in rows})==1
assert rows[0]['source'][1]=='90e80063b939cf5e95f2aa19f6f16497f1e9bde8'
(o/'summary.json').write_text(json.dumps({'actualFourExactFinalCandidateTrajectories':rows,'actual36PhysicalIdentityCheckpointsExact':True,'noOriginalBaselineReruns':True,'notPublicValidation':True},sort_keys=True,indent=2)+'\n')
