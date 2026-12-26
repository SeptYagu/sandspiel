from pathlib import Path
import hashlib,json,csv,re,sys,os,tomllib
P=Path('proof-formal');A=Path('prior-proof');D=Path('baseline-dist');F=Path('dist');N=Path('r370-native')
SRC='02926cb052325af87a1bdc889d65c571556c0e5c';TREE='0675d9dc2e81e20f4bc73becce4b09270dccd131';OLD='c8f95daf39529e4aff8b2fc4aff9372fa21c1f6c'
def sha(b):return hashlib.sha256(b).hexdigest()
def gitblob(b):return hashlib.sha1(b'blob '+str(len(b)).encode()+b'\x00'+b).hexdigest()
def files(p):return {str(n.relative_to(p)):sha(n.read_bytes())for n in p.rglob('*')if n.is_file()and not '.git' in n.parts}
def seal(p):
 for l in (p/'evidence.sha256').read_text().splitlines():
  h,n=l.split(None,1);assert sha((p/n.removeprefix('./')).read_bytes())==h
def read(p):return json.loads(p.read_bytes())
seal(A);seal(N)
assert sha((A/'evidence.sha256').read_bytes())=='b940baac5764b5a4c12aca2f003bf74b6c1d5893a0aac20a207cae8777f8e66e'
assert sha((N/'evidence.sha256').read_bytes())=='9b6fcae72535aee76d5a24292895cb3342f735254ffa3c8b3b6792cd31011bcf'
assert (P/'source').read_text().splitlines()==[os.environ['VERIFIED_WORKFLOW_HEAD'],SRC,TREE,OLD]
assert (A/'source').read_text().splitlines()[1:3]==[OLD,'06f9abc0af943b02e08a55f6c5d8065311787148']
assert (N/'source').read_text().splitlines()[0]=='0f77b6a44685b7afcfa47c7eb67c7d005d245744'
assert gitblob((P/'seed_packet_payment.rs').read_bytes())=='fc2c398f4074e5e261ee1dd0a1e8335cfcf4d381'
assert gitblob((P/'quarter_bridge.rs').read_bytes())=='484de42aa97b8c04c367e8069cc43dd704d50521'
assert gitblob((P/'base-seed_packet_payment.rs').read_bytes())=='51f63c786afc33378f0acbda4f9276fed72d8823'
assert gitblob((P/'base-quarter_bridge.rs').read_bytes())=='8142c9213775de9ab9aeeacbe45f52117baf84bb'
assert (P/'seed_packet_payment.rs').read_bytes()==(N/'seed_packet_payment.rs').read_bytes()
tail='    #[test]\n    fn r370_same_real_quarter_root_and_meal_paid_energy_only'
p=(P/'quarter_bridge.rs').read_text();n=(N/'quarter_bridge.rs').read_text()
assert p.count(tail)==n.count(tail)==1 and p[p.index(tail):]==n[n.index(tail):]
assert 'conserve_paid_head_energy:bool' in p and 'appetite_priority' not in p and 'root_energy_history' not in p
assert (P/'Cargo.toml').read_bytes()==(A/'Cargo.toml').read_bytes()
for k in ('rustc.txt','wasm-pack.txt','Cargo.lock','exact-original-release.yml'):assert (P/k).read_bytes()==(A/k).read_bytes()
assert gitblob((P/'exact-original-release.yml').read_bytes())=='26267c49aa72e5fab9d9df69f7fe6de040e46ea1'
assert (P/'actual-build-commit.txt').read_text().strip()==SRC and (D/'build-commit.txt').read_text().strip()==OLD
fresh=files(F);freshseal={n.removeprefix('./'):h for h,n in(l.split('  ',1)for l in(P/'actual-dist.sha256').read_text().splitlines())};assert fresh==freshseal and len(fresh)==55
ow=list(D.glob('*.module.wasm'));nw=list(F.glob('*.module.wasm'));assert len(ow)==len(nw)==1
assert sha(ow[0].read_bytes())=='0d6a07f334ad73fc70613e730d4c2c7c16840cb3973525dee647b8f201dbdbf7'
assert (A/'candidate.wasm').read_bytes()==ow[0].read_bytes()
assert (P/'candidate.wasm').read_bytes()==nw[0].read_bytes()
# Exact default executable bytes, no unknown relocation or exemption.
assert ow[0].read_bytes()==nw[0].read_bytes(), 'actual default WASM bytes differ; preserve genuine candidate, investigate exact source'
names=lambda p:set(re.findall(r'^test (\S+) \.\.\. ok$',p.read_text(),re.M))
a,b=names(A/'native-ecology.log'),names(P/'native-ecology.log')
assert len(a)==204 and len(b)==206 and b==a|{'botany::seed_packet_payment::tests::r370_same_admission_exact_paid_energy_surplus','botany::quarter_bridge::tests::r370_same_real_quarter_root_and_meal_paid_energy_only'}
assert [l for l in (A/'native-ecology.log').read_text().splitlines()if l.startswith('ENGINE_PARITY ')]==[l for l in (P/'native-ecology.log').read_text().splitlines()if l.startswith('ENGINE_PARITY ')]
for marker in ('R370_EXACT_ENERGY_ALLOCATION neutral=232 paidSurplus=480 denied=4944 total=5656','R370_NATIVE_PAIRED_PAID_ENERGY actualPackets=32 trueRootEnergyIncrease=32 sameActualMiteMeal=32 sameRngAndRealWaterMineral=true'):
 assert marker in (P/'native-ecology.log').read_text() and marker in (N/'appetite-native.log').read_text()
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
v={'actualExactFinalSource':SRC,'tree':TREE,'actualResearchWorkflowHead':os.environ['VERIFIED_WORKFLOW_HEAD'],'actualOriginalNativePassedCount':len(a),'actualCandidateNativePassedCount':len(b),'actualExactDefaultWasmByteIdentical':True,'actualDefaultWasmSHA':sha(nw[0].read_bytes()),'actualPriorSource':OLD,'actualSourcePaidAllocatorAndTruePairedRootTestsEqualR370':True,'actualExistingOriginalOfficialWorkflowSHA':gitblob((P/'exact-original-release.yml').read_bytes()),'actualExactFinal280PhysicalStates':n,'actualIdenticalExactFinalIndividualBirthLifeDeathMaterialRows':len(X)-1,'actualAllOriginalNonPublicationStepsSucceededBeforeProof':True,'actualNewDistFiles':len(fresh),'noProductionOrDistRefWriteOrDeployment':True,'notPublicValidation':True}
(P/'exact-final-proof.json').write_text(json.dumps(v,indent=2,sort_keys=True)+'\n')
