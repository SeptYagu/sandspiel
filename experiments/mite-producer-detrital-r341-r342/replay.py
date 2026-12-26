"""Read-only correction of the R341/R342 original Python variable shadow; no native execution."""
from pathlib import Path
import hashlib,json,os
from review import pair,read,seal,digest
head=os.environ['GITHUB_SHA'];old='ac2b0af975c8f711f2262b961b7391d7e9bba2fc';os.environ['GITHUB_SHA']=old
A=Path('prior');B=Path('current');P=Path('previous');O=Path('result');O.mkdir(exist_ok=True)
assert digest(P/'summary.json')=='4ef4f5c892c16194568abe66be392dccb14fb0d4d60d2cde4b2c1c51864dfa48';hist=read(P/'summary.json')
seals={('grassland','energy'):'0ab1ee807ba86085346ab28db8a48b7b5cde1549e196606e36689a2141e6f024',('grassland','energy-mineral'):'b8feb6405f1c90ab0d02b8fbbe847464196e1d2ed814936b86e35e057448cff6',('wetland','energy'):'6c9424179102d459c40b939cb445d68cc105d47d08b7f1ba5900e585b4982079',('wetland','energy-mineral'):'690040465350bce76db5fe68d0f8ff5b946ed0ad050d5f6b19db2d6dc441ddb9'}
original_status={('grassland','energy'):'failure',('grassland','energy-mineral'):'failure',('wetland','energy'):'failure',('wetland','energy-mineral'):'success'}
results=[]
for env in ('grassland','wetland'):
 for mode,k in [('energy','actualEnergyOnly'),('energy-mineral','actualEnergyAndSpareMineral')]:
  a=A/('r339-f0-'+env+'-'+mode);b=B/('r341-r342-f0-'+env+'-'+mode);before=seal(b)
  assert digest(b/'evidence.sha256')==seals[env,mode];assert (b/'source').read_text().splitlines()[0]==old and (b/'binary.sha256').read_text().strip()=='bafaec87a78ad92268b4caef531fc12bb6fadd05794d41206d71c2428788ed40'
  r=pair(a,b);assert r['actualGenuineMaterialAndF0IdentityClosed'] and r['actualR339Prior']==next(v for v in hist['actualFourNormal100F0Fields']if v['environment']==env)[k]['actualNewPaidDetrital'];assert before==seal(b)
  success=original_status[env,mode]=='success';assert (b/'comparison.json').exists()==success
  if success:assert read(b/'comparison.json')==r
  r['actualOriginalFieldJobConclusion']=original_status[env,mode];r['actualOriginalSuccessfulComparisonExact']=success
  results.append(r)
assert sum(v['actualOriginalSuccessfulComparisonExact']for v in results)==1
summary={'actualSource':old,'actualEvidenceReplayWorkflowHead':head,'actualNativeBinary':'bafaec87a78ad92268b4caef531fc12bb6fadd05794d41206d71c2428788ed40','actualFourOriginalNativeWorldsAndComparison':results,'actualFourOriginalWorldsReuseNoRerun':True,'actualOriginalThreePythonCheckerFailuresPreserved':True,'actualOriginalSuccessfulComparisonByteSemanticsUnchanged':True,'noCompileOrPublish':True}
(O/'summary.json').write_text(json.dumps(summary,indent=2,sort_keys=True)+'\n');print('R341b actual four exact immutable original native world checks; three variable correction actual, one original exact same comparison; no build/world rerun.')
