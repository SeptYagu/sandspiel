import json,statistics as st,sys,os
from pathlib import Path
from hashlib import sha256
p=Path(sys.argv[1]);out=Path(sys.argv[2]);names=['grass300','wet450','active300','active450','interrupted450','empty300','dense450']
def read(x):return json.loads(x.read_bytes())
def median(pairs):
 assert len(pairs)==9 and all(len(r)==2 and min(r)>0 for r in pairs)
 return dict(ratio=st.median(b/a for a,b in pairs),wins=sum(b<a for a,b in pairs),pairs=pairs)
def manifest(d):
 m={}
 for row in (d/'evidence.sha256').read_text().splitlines():
  h,n=row.split('  ./',1);q=d/n;assert n not in m and q.resolve().is_relative_to(d.resolve()) and q.is_file() and sha256(q.read_bytes()).hexdigest()==h
  m[n]=h
 return m
rows=[];opens=[]
for n in names:
 d=p/('r223-'+n);man=manifest(d)
 assert {'source','native.json','local-binary.sha256','layout.json','Cargo.lock','rustc.txt'}<=man.keys()
 assert (d/'source').read_text().splitlines()[0]==os.environ['GITHUB_SHA'];opens.append((d/'layout.json').read_bytes())
 x=read(d/'native.json');assert x['case']==n and x['bytePredicateChecks']==93344
 exact=x['parity'];assert exact['case']==n and exact['steps']==4800 and exact['checks']==276 and exact['stateExact']
 modes={r['profile']:r for r in x['timings']};assert len(modes)==2
 states=[]
 for a in modes.values():
  assert a['stepsPerPairArm']==1024 and len(a['stateHashesEqual'])==9 and all(len(h)==64 for h in a['stateHashesEqual'])
  states+=a['stateHashesEqual']
 assert len(set(states))==1,'actual measured workload final state must equal across all repeats and modes'
 whole=median(modes[False]['pairsNs']);assert modes[False]['actualWetGroupProfiles']==[]
 prof=median(modes[True]['pairsNs']);z=modes[True]['actualWetGroupProfiles'];assert len(z)==9
 for a,b in z:
  assert len(a)==len(b)==4 and a[:3]==b[:3] and a[1]<=a[0] and a[2]==16*a[0]
 if n=='empty300':assert all(a[0]==b[0]==0 for a,b in z)
 if n in ('active300','active450'):
  assert exact['sawGrass'] and exact['sawTreeRoot'] and sum(a[1]>=1000 for a,b in z)>=7,'actual wet soil settled groups required'
 reset=median([[a[3],b[3]] for a,b in z]) if all(a[3]>0 and b[3]>0 for a,b in z) else None
 rows.append(dict(case=n,nativeParity=exact,identicalTimedState=states[0],wholeNative=whole,profiledWhole=prof,wetPredicate=reset,profiles=z,rawEvidenceSha=man['native.json']))
assert len(set(opens))==1
primary=[x for x in rows if x['case'] in ('active300','active450')]
local=all(x['wetPredicate'] and x['wetPredicate']['ratio']<=.95 and x['wetPredicate']['wins']>=7 for x in primary)
whole=all(x['wholeNative']['ratio']<=.995 and x['wholeNative']['wins']>=7 for x in primary)
noRegress=all(x['wholeNative']['ratio']<=1.03 for x in rows)
status='ADVANCE_INDEPENDENT_WASM_AND_HARDWARE' if local and whole and noRegress else ('LOCAL_WET_PREDICATE_ONLY_NOT_ADMITTED' if local else 'NO_STABLE_WHOLE_NATIVE_ADMISSION')
out.write_text(json.dumps(dict(source=os.environ['GITHUB_SHA'],status=status,localWetPredicatePass=local,wholeNativePass=whole,noWholeRegression=noRegress,rows=rows,notHardware=True,notTimeScaleAcceptance=True,noDeployment=True),indent=2)+'\n')
print(status)
