#!/usr/bin/env python3
"""Verify existing sealed actual candidate bytes and exact prior qualification evidence only."""
from pathlib import Path
import hashlib,json,csv,re,struct,os
P=Path('original-r365');B=Path('recaptured-r365b');A=Path('prior-proof');R=Path('prior-r361-native');S=Path('prior-r361-summary');OLD_L=Path('prior-life');NEW_L=Path('candidate-life');D=Path('baseline-dist');E=Path('evidence')
E.mkdir(exist_ok=True)
def sha(b):return hashlib.sha256(b).hexdigest()
def blob(b):return hashlib.sha1(('blob '+str(len(b))+'\0').encode()+b).hexdigest()
def files(d):return {p.relative_to(d).as_posix():sha(p.read_bytes())for p in d.rglob('*')if p.is_file()}
def read(p):return json.loads(p.read_bytes())
def seal(d,expected):
 m=files(d);assert m['evidence.sha256']==expected
 o={n.removeprefix('./'):h for h,n in(l.split('  ',1)for l in(d/'evidence.sha256').read_text().splitlines())}
 assert {k:v for k,v in m.items()if k!='evidence.sha256'}==o
 return m
OLD='487829c2306577b865e9ca0add3657da7ddad113';SRC='876c2b07183b7ec603aeaa2df254afd6cce87a31';TREE='20bafaf431f5ed95394b76344680b51128e7e05f'
pm=seal(P,'f37c8b177dad282cd1938ca27d3931c2f1a15eda017e436d1013dd02e61fd85a')
bm=seal(B,'597f3f6f51926af2a3cf24c8d5f6362537b52c256e8a30b9f29b5cff0d2f6418')
seal(A,'0926f6268f19f19f01c18a80cfbd66038efc33b06312e465399dec078fd8f24b')
seal(R,'fa7f5b04d4f8bd4209131bb2d31496103e84c8d077bb55f0eb60edc30984291d')
assert sha((S/'summary.json').read_bytes())=='59d279ca85bfa1028f5ba576b8c606de46b63a473cf18a11aa5766ef3fc54226'
assert (P/'source').read_text().splitlines()==['125ef763c231d641005156e8d460c12a9b7a186f',SRC,TREE,OLD]
assert (B/'source').read_text().splitlines()==['315be1166251cf39603557d5ff53987eb318bd9f',SRC,TREE,OLD]
assert 'exact-final-proof.json' not in pm and 'strict-comparator.json' not in bm
recap=read(B/'recapture.json');failure=read(B/'strict-comparator-failure.json')
assert recap['actualCapturedWasmIsOriginalExact'] and recap['actualCapturedWasmSHA']==recap['actualOriginalSealedWasmSHA']=='efca471c9e8e618c78f1d09e3b5e0fed035561fe467ffebc24b147f06dc2b9c8'
assert failure['actualOriginalStrictComparatorFailed'] and "'unclassifiedDataByteOffsets': [3796, 3800], 'count': 2, 'segment': 1048576" in failure['actualError']
assert (D/'build-commit.txt').read_text().strip()==(A/'actual-build-commit.txt').read_text().strip()==OLD
exact={'lib.rs':'447d431697786f8ea43892fb9fe13acd1435f5d4','botany.rs':'08ce1bf17f11e753e3e129266396d8f5dca47437','fauna.rs':'ffadd368e42c3583b48396cffe624b318435f372','lifetime.rs':'bc3e020a00f501543970995650772cb7c1d61884','quarter_bridge.rs':'8142c9213775de9ab9aeeacbe45f52117baf84bb','r361_quarter_field.rs':'1ed0ded27315057cae38d097a3ef39d1acc8eb85'}
for n,g in exact.items():assert (P/n).read_bytes()==(R/n).read_bytes() and blob((P/n).read_bytes())==g
for n in ('Cargo.toml','Cargo.lock','rustc.txt','wasm-pack.txt','exact-original-release.yml'):assert (P/n).read_bytes()==(A/n).read_bytes()
for n in ('Cargo.lock','rustc.txt','wasm-pack.txt'):assert (P/n).read_bytes()==(B/n).read_bytes()
assert blob((P/'exact-original-release.yml').read_bytes())=='26267c49aa72e5fab9d9df69f7fe6de040e46ea1'
assert (P/'actual-build-commit.txt').read_text().strip()==SRC
native=lambda p:set(re.findall(r'^test (\S+) \.\.\. ok$',p.read_text(),re.M))
oldnames=native(A/'native-ecology.log');newnames=native(P/'native-ecology.log')
assert len(oldnames)==201 and len(newnames)==203 and newnames==native(R/'native-full.log')==oldnames|{'botany::quarter_bridge::tests::actual_paid_packet_current_terminal_bridge_and_neutrals','botany::quarter_bridge::tests::actual_paid_quarter_collision_food_root_and_husk_material'}
rows=lambda p:[l for l in p.read_text().splitlines()if l.startswith('ENGINE_PARITY ')]
assert len(rows(P/'native-ecology.log'))==104 and rows(P/'native-ecology.log')==rows(A/'native-ecology.log')
q=read(S/'summary.json');f=q['actualFourNewCandidateFields'];assert q['actualOriginalR360DefaultRawNotRerun'] and q['actualIndependentQuarterPhysicsResearchNotPublic']
assert len(f)==4 and all(v['actualWithinNormalDirectF0Target'] and v['actualSource'][1]==OLD and v['actualTrueOpening100F0Identical']for v in f)
assert sorted(v['actualPriorDefaultCandidateMetrics']['actualTrueFounderDirectGrassSeedsWithinNormalAssignedLife'][1]for v in f)==[1003,1032,1091,1099]
assert set(files(OLD_L))==set(files(NEW_L)) and len(files(OLD_L))==603
n=0
for w in sorted(d for d in OLD_L.iterdir()if d.is_dir()):
 previous=None
 for j in range(7):
  p=w/f'{j}.json';v=NEW_L/w.name/f'{j}.json';a=read(p);b=read(v)
  assert a['run'].pop('sha')==OLD and b['run'].pop('sha')==SRC and a['run']==b['run'] and a['state']==b['state']
  if j==0:previous=[a['run']['initial'],b['run']['initial']]
  assert [a['previous'],b['previous']]==previous and a['index']==b['index']==j
  previous=[sha(p.read_bytes()),sha(v.read_bytes())]
  assert previous==[p.with_suffix('.sha256').read_text().strip(),v.with_suffix('.sha256').read_text().strip()];n+=1
 assert (w/'limits.json').read_bytes()==(NEW_L/w.name/'limits.json').read_bytes()
assert n==280 and (OLD_L/'cohorts.csv').read_bytes()==(NEW_L/'cohorts.csv').read_bytes() and (OLD_L/'timeline.csv').read_bytes()==(NEW_L/'timeline.csv').read_bytes()
X=list(csv.reader((OLD_L/'individuals.csv').open()));Y=list(csv.reader((NEW_L/'individuals.csv').open()))
assert len(X)==len(Y)==7168 and X[0]==Y[0]
for x,y in zip(X[1:],Y[1:]):
 assert x[0]==OLD and y[0]==SRC and x[1:-1]==y[1:-1]
 assert x[-1]==(OLD_L/x[1]/'6.sha256').read_text().strip() and y[-1]==(NEW_L/y[1]/'6.sha256').read_text().strip()
raw_manifest={n.removeprefix('./'):h for h,n in(l.split('  ',1)for l in(P/'actual-dist.sha256').read_text().splitlines())}
oldpaths=list(D.glob('*.module.wasm'));assert len(oldpaths)==1
old=oldpaths[0].read_bytes();new=(B/'candidate.wasm').read_bytes()
assert sha(old)=='4bad9c8fdeeb3671c3654930b1e31a5ce281176f2e36eff1ceedcec4ec652376' and sha(new)==recap['actualOriginalSealedWasmSHA']
assert [h for n,h in raw_manifest.items()if n.endswith('.module.wasm')]==[sha(new)]
src=Path('experiments/quarter-bridge-source-r365/formal-proof.py').read_bytes()
assert blob(src)=='522fd348acff723847019a465240fa0eb3f1413d'
prefix=src.decode().split("P=Path('proof-formal');",1);assert len(prefix)==2;ns={}
exec(compile(prefix[0],'original-sealed-diagnostic-functions','exec'),ns)
sources={('src/'+n).encode():((P/('base-'+n)).read_text(),(P/n).read_text())for n in ['lib.rs','botany.rs','fauna.rs','lifetime.rs']}
a,b=ns['sections'](old),ns['sections'](new);assert set(a)==set(b) and all(a[k]==b[k]for k in a if k!=11)
m,n=ns['segments'](a[11]),ns['segments'](b[11])
assert len(m)==len(n) and [(i,len(x))for i,x in m]==[(j,len(y))for j,y in n]
addr,x=m[0];na,y=n[0];assert addr==na==1048576
at=3788;xx=struct.unpack_from('<IIII',x,at);yy=struct.unpack_from('<IIII',y,at)
assert xx==(1049010,13,566,90) and yy==(1049010,13,570,31) and x[at:at+8]==y[at:at+8]
def get(mem,p,l):
 for start,seg in mem:
  if start<=p and p+l<=start+len(seg):return seg[p-start:p-start+l]
assert get(m,xx[0],xx[1])==get(n,yy[0],yy[1])==b'src/botany.rs'
oldline,newline=[s.splitlines()[i-1]for s,i in zip(sources[b'src/botany.rs'],[xx[2],yy[2]])]
assert oldline[xx[3]-1:xx[3]+2]==newline[yy[3]-1:yy[3]+2]=='[j]'
assert oldline.strip()=='let target=[ns[3],ns[1],ns[2]].iter().flatten().copied().find(|&j|u.cells[j].species==Species::Empty);'
assert newline.strip()=='if u.cells[j].species!=Species::Empty{return false;}'
assert sources[b'src/botany.rs'][1].splitlines()[570:573]==['                    #[cfg(test)] if quarter_bridge::blocks_whole(u,j){return false;}','                    true','                });']
payload=b[11];assert new.count(payload)==1 and payload.count(y)==1;sidx=new.find(payload)+payload.find(y)+at
assert new[sidx:sidx+16]==y[at:at+16]
# Derived in-memory comparator input only. Actual immutable source binaries
# stay untouched; classify precisely the two already identified diagnostic
# coordinate bytes, then use the exact original strict comparator on ALL
# other bytes without weakening or broad source/address exceptions.
derived=new[:sidx+8]+x[at+8:at+16]+new[sidx+16:]
changed=[i for i,(u,v)in enumerate(zip(derived,new))if u!=v];assert changed==[198103,198107] and changed==[sidx+8,sidx+12] and len(derived)==len(new)
strict=ns['diagnose_multi'](old,derived,sources)
assert strict['changedDataBytes']==114 and len(strict['mappedLocations'])==111 and strict['executableSectionCodeSHA']=='4d44a30e2adfcfb3ab93a512af3a117313a32cb8ce111baeed196db2e3c813c7'
total=sum(sum(u!=v for u,v in zip(x,y))for (_,x),(_,y)in zip(m,n))
assert total==116==strict['changedDataBytes']+len(changed)
v={'actualExactFinalSource':SRC,'tree':TREE,'actualOriginalReferenceSource':OLD,'actualResearchWorkflowHead':os.environ['GITHUB_SHA'],'actualOriginalR365JobRef':160590480048,'actualOriginalR365bJobRef':160604014997,'originalStrictFailuresRetained':True,'actualActualCandidateWasmSHA':sha(new),'actualPriorWasmSHA':sha(old),'actualCandidateWasmExactlyOriginalSealedHash':True,'actualAllNonDataStandardSectionsExact':True,'actualExecutableCodeSHA':sha(a[10]),'actualAllDataSegmentAddressesAndLengthsEqual':True,'actualTotalChangedDataBytesAllClassifiedDiagnostics':total,'actualSpecialDiagnosticLocation':{'actualRawByteOffsets':changed,'memoryAddress':addr+at,'path':'src/botany.rs','oldLine':xx[2],'oldColumn':xx[3],'newLine':yy[2],'newColumn':yy[3],'actualSameToken':'[j]','oldSourceLine':oldline,'newSourceLine':newline},'actualDerivedMemoryOnlyStrictRemainder':strict,'actualDerivedHashNotCandidate':True,'actualOriginalNativePassed201AndCandidate203AndAll104NativeReplayRowsIdentical':True,'actualExact6MeasuredTestOnlySourceBlobs':exact,'actualIndependent280LifeStatesAnd7167Rows':True,'actualFourPriorR361TrueSeedFieldsRetainedNotPublic':q,'actualPriorFullOriginalGateArtifactsVerifiedNoReexecution':True,'actualOriginalFormerDistManifestEntryCount':len(raw_manifest),'actualOnlyOriginalCandidateWasmBinaryRecapturedNotFullDist':True,'noBuildNoReplayNoPublication':True}
(E/'complete-proof.json').write_text(json.dumps(v,sort_keys=True,indent=2)+'\n')
print('R365C actual exact candidate, all116 changed data bytes diagnosis; exact original strict remainder114; original failures retained, 280/7167, prior 4 seed fields.')
