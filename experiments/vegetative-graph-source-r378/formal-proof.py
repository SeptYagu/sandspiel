from pathlib import Path
import hashlib,json,csv,re,sys,os,tomllib
P=Path('proof-formal');A=Path('prior-proof');D=Path('baseline-dist');F=Path('dist');R=Path('r376-native');S=Path('r377-native')
SRC='7785737819c4df3d0ac164e7c6e971bc114be69f';TREE='a2cf3b7d0cbc84e2a7eeb6ab7aad953ca1910e39';OLD='cff14109b3c0dc704f497b7913755d85b59e3a1f'
def sha(b):return hashlib.sha256(b).hexdigest()
def gitblob(b):return hashlib.sha1(b'blob '+str(len(b)).encode()+b'\x00'+b).hexdigest()
def files(p):return {str(n.relative_to(p)):sha(n.read_bytes())for n in p.rglob('*')if n.is_file()and not '.git' in n.parts}
def seal(p):
 for l in (p/'evidence.sha256').read_text().splitlines():
  h,n=l.split(None,1);assert sha((p/n.removeprefix('./')).read_bytes())==h
def read(p):return json.loads(p.read_bytes())
for p,h in [(A,'22a2ea65639085c20f52938e70cdad6926f125b59339f3d1c80a2fd3f9b7b750'),(R,'b3cf0fbea0cee8f215e219e044d1746a0286de61c678f6133d136af50a27d6d0'),(S,'60f78bf1af078844e724f0bda754139780014c3ba645be49731c2d02b5331d2e')]:
 seal(p);assert sha((p/'evidence.sha256').read_bytes())==h
assert (P/'source').read_text().splitlines()==[os.environ['VERIFIED_WORKFLOW_HEAD'],SRC,TREE,OLD]
assert (A/'source').read_text().splitlines()[1:3]==[OLD,'e24d64eb6386f3b01caa86d45c24faeff8e183a9']
assert (R/'source').read_text().splitlines()[0]=='52e8c2d461a6e3125f12deeb1d8883cb078740d1'
assert (S/'source').read_text().splitlines()[0]=='a541ed990119244ee8bc1319bf2fd6b142adb18f'
blobs={'quarter_bridge.rs':('d62abe55412b5a337481f3cd8787ee5530b66ff2','e959601a554e68d31096a74614cbb78de7c258ee'),'lifetime.rs':('3f3074c5a5dc0f242667b65c838c7b9c07847d71','da3f318f7717edf11690fb30ae1b90594504962a'),'shared_bed.rs':('f6948af6f76a33abc39d04a5ad2b8678fc558d2a','4b9a1cdae6081dca3c8350a4a36f294c410bc9ca')}
for name,(old,new)in blobs.items():
 assert gitblob((P/('base-'+name)).read_bytes())==old and gitblob((P/name).read_bytes())==new
assert (P/'seed_packet_payment.rs').read_bytes()==(A/'seed_packet_payment.rs').read_bytes()
assert (P/'lifetime.rs').read_text()==(S/'lifetime.rs').read_text().replace('mod r364_appetite_field;\n','',1)
# Exact R376 test-only hooks and test retained; original non-test line locations
# preserved. No hidden runtime mechanism.
normalize=lambda v:re.sub(r'\s+','',re.sub(r'//[^\n]*','',v))
assert normalize((P/'shared_bed.rs').read_text())==normalize((S/'shared_bed.rs').read_text())
assert (S/'shared_bed.rs').read_bytes()==(R/'shared_bed.rs').read_bytes()
candidate=(P/'quarter_bridge.rs').read_text();base=(P/'base-quarter_bridge.rs').read_text();prior=(S/'quarter_bridge.rs').read_text()
assert 'pub(crate) fn autonomous_bite(u:&mut Universe,i:usize,j:usize)->bool' in candidate
assert 'appetite_priority' not in candidate and 'root_energy_history' not in candidate
assert 'if mark!=Some(true)&&graph.is_none(){return false;}' in candidate and 'if mark!=Some(true)&&graph.is_none(){return false;}' in prior
for v in ['let graph=if mark==Some(true){None}else{u.life_trial.as_ref().unwrap().r377_graph_path(i)};','assert!(parent.is_some()&&owners.iter().all(|&o|o==parent),"actual operation graph falsely joined independent owner");','let ids=crate::lifetime::r361_allocate_quarters(u,i,parent);']:
 assert v in candidate and v in prior
start=candidate.index('pub(crate) fn autonomous_bite');stop=base.index('pub(crate) fn autonomous_bite');assert candidate[start:]==base[stop:]
assert all(flag+'=true' not in candidate[:candidate.index('#[cfg(test)]\nmod tests{')]for flag in ('r374_require_operation_edge','r374_prefer_wet_upper_one','prefer_upper_paid_head_energy'))
assert 'graph_enabled:false' in (P/'lifetime.rs').read_text() and 'restore_atomic_host:false' in (P/'lifetime.rs').read_text()
assert (P/'Cargo.toml').read_bytes()==(A/'Cargo.toml').read_bytes()
assert tomllib.loads((P/'Cargo.toml').read_text())['features']['default']==['console_error_panic_hook']
for k in ('rustc.txt','wasm-pack.txt','Cargo.lock','exact-original-release.yml'):assert (P/k).read_bytes()==(A/k).read_bytes()
assert gitblob((P/'exact-original-release.yml').read_bytes())=='26267c49aa72e5fab9d9df69f7fe6de040e46ea1'
assert (P/'actual-build-commit.txt').read_text().strip()==SRC and (D/'build-commit.txt').read_text().strip()==OLD
fresh=files(F);freshseal={n.removeprefix('./'):h for h,n in(l.split('  ',1)for l in(P/'actual-dist.sha256').read_text().splitlines())};assert fresh==freshseal and len(fresh)==55
ow=list(D.glob('*.module.wasm'));nw=list(F.glob('*.module.wasm'));assert len(ow)==len(nw)==1
assert sha(ow[0].read_bytes())=='0d6a07f334ad73fc70613e730d4c2c7c16840cb3973525dee647b8f201dbdbf7'
assert (A/'candidate.wasm').read_bytes()==ow[0].read_bytes()
assert (P/'candidate.wasm').read_bytes()==nw[0].read_bytes()
assert ow[0].read_bytes()==nw[0].read_bytes(),'actual default WASM bytes differ; preserve exact artifact and diagnose'
names=lambda p:set(re.findall(r'^test (\S+) \.\.\. ok$',p.read_text(),re.M))
a,b=names(A/'native-ecology.log'),names(P/'native-ecology.log')
expected={'shared_bed::r376_actual_atomic_host_roundtrips_and_true_neighbor_replacement','lifetime::r377_actual_vegetative_graph_square_paths_and_neighbor_replacement'}
assert len(a)==213 and len(b)==215 and b==a|expected
assert [l for l in (A/'native-ecology.log').read_text().splitlines()if l.startswith('ENGINE_PARITY ')]==[l for l in (P/'native-ecology.log').read_text().splitlines()if l.startswith('ENGINE_PARITY ')]
markers=[(R/'native.log','R376_ACTUAL_ATOMIC_HOST parkedMiteConsumption=32 actualHazardProjection=32 actualDetachmentProjection=32 trueNeighborReplacementRejected=32 identicalPhysicalIdentityAndRng=true'),(S/'native.log','R377_ACTUAL_VEGETATIVE_GRAPH squarePaths=32 realIntermediateReplacementNoProof=32 independentSameStampNoProof=32 samePhysicalIdentityAndRng=true')]
for p,marker in markers:assert marker in p.read_text() and marker in (P/'native-ecology.log').read_text()
oldlife=Path('prior-life');newlife=Path(sys.argv[1]);assert set(files(oldlife))==set(files(newlife));n=0
for world in sorted(d for d in oldlife.iterdir()if d.is_dir()):
 previous=[None,None]
 for j in range(7):
  f=world/f'{j}.json';g=newlife/world.name/f'{j}.json';x=read(f);y=read(g)
  assert x['run']['sha']==OLD and y['run']['sha']==SRC
  for k,(row,p) in enumerate(((x,f),(y,g))):
   if j==0:previous[k]=row['run']['initial']
   assert row['previous']==previous[k] and row['index']==j
   previous[k]=sha(p.read_bytes());assert previous[k]==p.with_suffix('.sha256').read_text().strip()
  assert {k:v for k,v in x['run'].items()if k!='sha'}=={k:v for k,v in y['run'].items()if k!='sha'} and x['state']==y['state'];n+=1
 assert (world/'limits.json').read_bytes()==(newlife/world.name/'limits.json').read_bytes()
assert n==280 and (oldlife/'cohorts.csv').read_bytes()==(newlife/'cohorts.csv').read_bytes() and (oldlife/'timeline.csv').read_bytes()==(newlife/'timeline.csv').read_bytes()
X=list(csv.reader((oldlife/'individuals.csv').open()));Y=list(csv.reader((newlife/'individuals.csv').open()))
assert len(X)==len(Y)==7168 and X[0]==Y[0] and X[0][0]=='sha' and X[0][-1]=='head'
for x,y in zip(X[1:],Y[1:]):
 assert x[0]==OLD and y[0]==SRC and x[1:-1]==y[1:-1]
 assert x[-1]==(oldlife/x[1]/'6.sha256').read_text().strip() and y[-1]==(newlife/y[1]/'6.sha256').read_text().strip()

v={'actualExactFinalSource':SRC,'tree':TREE,'actualResearchWorkflowHead':os.environ['VERIFIED_WORKFLOW_HEAD'],'actualOriginalNativePassedCount':len(a),'actualCandidateNativePassedCount':len(b),'actualExactDefaultWasmByteIdentical':True,'actualDefaultWasmSHA':sha(nw[0].read_bytes()),'actualPriorSource':OLD,'actualRetainedProofAndPaymentControlsMatchPriorActualSources':True,'actualQuarterBridgeTestOnlyAndAllNewOptionsDefaultFalse':True,'actualExistingOriginalOfficialWorkflowSHA':gitblob((P/'exact-original-release.yml').read_bytes()),'actualExactFinal280PhysicalStates':n,'actualIdenticalExactFinalIndividualBirthLifeDeathMaterialRows':len(X)-1,'actualAllOriginalNonPublicationStepsSucceededBeforeProof':True,'actualNewDistFiles':len(fresh),'noProductionOrDistRefWriteOrDeployment':True,'notPublicValidation':True}
(P/'exact-final-proof.json').write_text(json.dumps(v,indent=2,sort_keys=True)+'\n')
