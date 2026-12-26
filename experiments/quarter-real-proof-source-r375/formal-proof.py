from pathlib import Path
import hashlib,json,csv,re,sys,os,tomllib
P=Path('proof-formal');A=Path('prior-proof');D=Path('baseline-dist');F=Path('dist');R=Path('r372-native');S=Path('r373-native');N=Path('r374b-native')
SRC='cff14109b3c0dc704f497b7913755d85b59e3a1f';TREE='e24d64eb6386f3b01caa86d45c24faeff8e183a9';OLD='02926cb052325af87a1bdc889d65c571556c0e5c'
def sha(b):return hashlib.sha256(b).hexdigest()
def gitblob(b):return hashlib.sha1(b'blob '+str(len(b)).encode()+b'\x00'+b).hexdigest()
def files(p):return {str(n.relative_to(p)):sha(n.read_bytes())for n in p.rglob('*')if n.is_file()and not '.git' in n.parts}
def seal(p):
 for l in (p/'evidence.sha256').read_text().splitlines():
  h,n=l.split(None,1);assert sha((p/n.removeprefix('./')).read_bytes())==h
def read(p):return json.loads(p.read_bytes())
for p,h in [(A,'be9dd7ec1e4b09efbd99707ea0f8c92d835ab0c2b301fcfa4e5081f10e9f0884'),(R,'a902c79da6e40a2ab9f263b10914c051edb509227ae1ec86da6c75f3dd2f4521'),(S,'e16e21c7cca48bf389d5bdcfa071e87e26a16949aa5165043e96a9080c399b90'),(N,'09e590f0a600affc6f071c9398ac60020a2c4cdb8154d5cfcc347a199651c18d')]:
 seal(p);assert sha((p/'evidence.sha256').read_bytes())==h
assert (P/'source').read_text().splitlines()==[os.environ['VERIFIED_WORKFLOW_HEAD'],SRC,TREE,OLD]
assert (A/'source').read_text().splitlines()[1:3]==[OLD,'0675d9dc2e81e20f4bc73becce4b09270dccd131']
assert (R/'source').read_text().splitlines()[0]=='309c88902ec303aebc068f2d0d710721f0ad613c'
assert (S/'source').read_text().splitlines()[0]=='4f4312a8cb0594fb2555ca1cac79525e1932c69f'
assert (N/'source').read_text().splitlines()[0]=='74d4cece744225589babe5d3b1eca1f10e82229d'
blobs={'seed_packet_payment.rs':('fc2c398f4074e5e261ee1dd0a1e8335cfcf4d381','9e3c2ef8afc21acc7acbfb00c69624b5c5195869'),'quarter_bridge.rs':('484de42aa97b8c04c367e8069cc43dd704d50521','d62abe55412b5a337481f3cd8787ee5530b66ff2'),'lifetime.rs':('bc3e020a00f501543970995650772cb7c1d61884','3f3074c5a5dc0f242667b65c838c7b9c07847d71'),'shared_bed.rs':('42a6e3e1c1093708a7b7bac5e0a485023cbd2f82','f6948af6f76a33abc39d04a5ad2b8678fc558d2a')}
for name,(old,new)in blobs.items():
 assert gitblob((P/('base-'+name)).read_bytes())==old and gitblob((P/name).read_bytes())==new
assert (P/'seed_packet_payment.rs').read_bytes()==(N/'seed_packet_payment.rs').read_bytes()
assert (P/'lifetime.rs').read_text()==(S/'lifetime.rs').read_text().replace('mod r364_appetite_field;\n','',1)
prefix=(S/'shared_bed.rs').read_text()
for declaration in ['fn pop(u:&mut Universe,i:usize)->Claim {','fn put(u:&mut Universe,i:usize,c:Claim){']:
 prefix=prefix.replace(declaration+'\n    #[cfg(test)] if let Some(t)=&mut u.life_trial{t.r373_invalidate_direct_vertical(i);}',declaration+' #[cfg(test)] if let Some(t)=&mut u.life_trial{t.r373_invalidate_direct_vertical(i);}',1)
assert (P/'shared_bed.rs').read_text()==prefix
candidate=(P/'quarter_bridge.rs').read_text();prior=(N/'quarter_bridge.rs').read_text();r372=(R/'quarter_bridge.rs').read_text()
a='    fn fixture(seed:u32';bnew='\n    #[test]\n    fn actual_paid_packet_current_terminal_bridge_and_neutrals';bprior='\n    #[test]\n    fn r366_actual_same_stamp_is_not_owner_identity'
assert candidate[candidate.index(a):candidate.index(bnew)]==prior[prior.index(a):prior.index(bprior)]
def test_block(s,name):
 i=s.index('    #[test]\n    fn '+name);j=s.find('\n    #[test]',i+8)
 return s[i:j if j!=-1 else s.rfind('\n}')]
assert test_block(candidate,'r372_actual_upper_and_lower_root_tradeoff_same_paid_packet')==test_block(r372,'r372_actual_upper_and_lower_root_tradeoff_same_paid_packet')
assert 'r374_require_operation_edge:bool' in candidate and 'r374_prefer_wet_upper_one:bool' in candidate and 'prefer_upper_paid_head_energy:bool' in candidate
assert all(flag+'=true' not in candidate[:candidate.index('#[cfg(test)]\nmod tests{')]for flag in ('r374_require_operation_edge','r374_prefer_wet_upper_one','prefer_upper_paid_head_energy'))
assert 'appetite_priority' not in candidate and 'root_energy_history' not in candidate and 'r364_appetite_field' not in (P/'lifetime.rs').read_text()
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
assert ow[0].read_bytes()==nw[0].read_bytes(),'actual default WASM bytes differ; preserve genuine candidate, investigate exact source'
names=lambda p:set(re.findall(r'^test (\S+) \.\.\. ok$',p.read_text(),re.M))
a,b=names(A/'native-ecology.log'),names(P/'native-ecology.log')
expected={'botany::seed_packet_payment::tests::r372_same_paid_upper_slot_surplus_without_lower_below_legacy','botany::seed_packet_payment::tests::r374_real_paid_upper_wet_one_allocation','botany::quarter_bridge::tests::r372_actual_upper_and_lower_root_tradeoff_same_paid_packet','botany::quarter_bridge::tests::r374_operation_proof_admits_real_paid_packet_or_true_coarse_fallback','botany::quarter_bridge::tests::r374_actual_wet_upper_one_paid_root_and_meal','lifetime::r373_actual_direct_vertical_growth_and_replacement_transfer','shared_bed::r373_actual_shared_projection_prunes_conservative_edge_without_material_change'}
assert len(a)==206 and len(b)==213 and b==a|expected
assert [l for l in (A/'native-ecology.log').read_text().splitlines()if l.startswith('ENGINE_PARITY ')]==[l for l in (P/'native-ecology.log').read_text().splitlines()if l.startswith('ENGINE_PARITY ')]
markers=[(R/'appetite-native.log','R372_REAL_UPPER_PAID_ALLOCATION neutral=232 paidUpper=480 denied=4944 total=5656'),(R/'appetite-native.log','R372_PAIRED_PAID_UPPER packets=64 actualUpperRootHigherThanEven=32 actualLowerRootLowerThanEvenButLegacy19=32 identicalActualMiteMeals=64 sameRngWaterMineral=true'),(S/'appetite-native.log','R373_BLOCKED_BRUSH actualNoopPreserved=32'),(S/'appetite-native.log','R373_ACTUAL_OPERATION_EDGE parityContexts=96 trueVertical=32 sameStampIndependentBrushCleared=32 sameSpeciesSameStampSwapCleared=32 noPhysicalOrRngChange=true'),(S/'appetite-native.log','R373_SHARED_PROJECTION actualProjectionPrimitivePairs=32 sameOwnerPreservedButProofConservativelyCleared=32'),(N/'previous-r374-native.log','R374_WET_ONE neutral=620 paidMixedOne=92 denied=4944 total=5656'),(N/'proof-native.log','R374_ACTUAL_PROOF_GATE paidMarked=32 unmarkedTrueDenied=32 independentSameStampDenied=32 actualCoarseFallback=64 actualUnknownAgeYoungNoSeed=32'),(N/'wet-native.log','R374_ACTUAL_WET_ONE actualMixedPackets=32 paidRootEplus1=32 identicalActualMiteMeals=32 totalPairs=96')]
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
