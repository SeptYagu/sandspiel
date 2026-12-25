"""Verify actual final source build only, no publication or physical deployment."""
from pathlib import Path
import csv,hashlib,json,os,re,sys
def sha(b):return hashlib.sha256(b).hexdigest()
def read(p):return json.loads(p.read_bytes())
def gitblob(b):return hashlib.sha1(('blob '+str(len(b))+'\0').encode()+b).hexdigest()
def files(d):return {p.relative_to(d).as_posix():sha(p.read_bytes())for p in d.rglob('*')if p.is_file()}
def seal(d):
 m=files(d);o={n.removeprefix('./'):h for h,n in(l.split('  ',1)for l in(d/'evidence.sha256').read_text().splitlines())}
 assert {k:v for k,v in m.items()if k!='evidence.sha256'}==o
 return m
P=Path('proof-formal');A=Path('prior-off-proof');B=Path('prior-off-dist');M=Path('prior-exact-mode-summary');F=Path('dist')
SRC='26dbb6e1b7664ad53bda84ccddbb37ea78d86c88';TREE='7ddec4b1f0d2b08586db08db2508aea3efcfafde';BASE='12d2434678dbd2cefd65f52856a7c9ed2c05b459';OLD='fe87ae05f3628958dc3c56ad44ca286dbdfa5196'
assert (P/'source').read_text().splitlines()==[os.environ['VERIFIED_WORKFLOW_HEAD'],SRC,TREE,BASE]
assert os.environ['GITHUB_SHA']==SRC
for d in (A,M):seal(d)
assert sha((A/'evidence.sha256').read_bytes())=='b2636a156a990f602f10c97d44a632491d606ff6890990663a3464d1d7dd84be'
assert sha((M/'evidence.sha256').read_bytes())=='80d642b109ff1d127ddd58d4f4aa4656d49a15092272afd601f9979368c8dd18'
assert sha((M/'summary.json').read_bytes())=='70bab5affd4559575e7a1f80d154db45f538258c3e942be9b75b89747bacd3e8'
s=read(M/'summary.json');assert s['source']==SRC and s['tree']==TREE and s['originalRuntimeIdenticalFullPreflightSource']==OLD
assert s['actualRuntimeProjection']['existingRuntimeLinePositionsIdentical'] and s['actualONOriginalNativeOutcome']['actualTargetedOriginalNamedTestOFFPassed'] and s['actualONOriginalNativeOutcome']['actualTargetedOriginalNamedTestONPassed']
assert gitblob((P/'botany.rs').read_bytes())=='236900e953b72c26dba4600c33edc993f0211d03'
assert gitblob((A/'botany.rs').read_bytes())=='f06f9ca5e05ed6952e0b253743bb7cc60be8e47b'
assert sha((P/'botany.rs').read_bytes())==s['actualRuntimeProjection']['newBotanySHA256']
assert (P/'Cargo.toml').read_bytes()==(A/'Cargo.toml').read_bytes()
for f in ('Cargo.lock','rustc.txt','wasm-pack.txt','exact-original-release.yml'):assert (P/f).read_bytes()==(A/f).read_bytes()
assert gitblob((P/'exact-original-release.yml').read_bytes())=='26267c49aa72e5fab9d9df69f7fe6de040e46ea1'
assert (P/'actual-build-commit.txt').read_text().strip()==SRC and (A/'actual-build-commit.txt').read_text().strip()==OLD
orig=files(B);origseal={n.removeprefix('./'):h for h,n in(l.split('  ',1)for l in(A/'actual-dist.sha256').read_text().splitlines())};assert orig==origseal
fresh=files(F);freshseal={n.removeprefix('./'):h for h,n in(l.split('  ',1)for l in(P/'actual-dist.sha256').read_text().splitlines())};assert fresh==freshseal
ow=[q for q in orig if q.endswith('.module.wasm')];nw=[q for q in fresh if q.endswith('.module.wasm')];assert len(ow)==len(nw)==1
assert orig[ow[0]]=='83b50bae89f91656b9c867e6a4d955fb453499b0494dc5d91cba60e639e88323'
assert (B/ow[0]).read_bytes()==(F/nw[0]).read_bytes()
assert len((F/nw[0]).read_bytes())==207825
names=lambda p:set(re.findall(r'^test (\S+) \.\.\. ok$',p.read_text(),re.M))
a,b=names(A/'native-ecology.log'),names(P/'native-ecology.log')
assert len(a)==200 and a==b
assert 'botany::tests::mycelium_preserves_colony_age_and_dormancy_does_not_rejuvenate' in b
oldlife=Path('prior-off-life');newlife=Path(sys.argv[1]);assert set(files(oldlife))==set(files(newlife))
n=0
for world in sorted(d for d in oldlife.iterdir()if d.is_dir()):
 previous=[None,None]
 for j in range(7):
  f=world/f'{j}.json';g=newlife/world.name/f'{j}.json';x=read(f);y=read(g)
  assert x['run']['sha']==OLD and y['run']['sha']==SRC
  for k,(row,p)in enumerate(((x,f),(y,g))):
   if j==0:previous[k]=row['run']['initial']
   assert row['previous']==previous[k] and row['index']==j
   previous[k]=sha(p.read_bytes());assert previous[k]==p.with_suffix('.sha256').read_text().strip()
  assert {k:v for k,v in x['run'].items()if k!='sha'}=={k:v for k,v in y['run'].items()if k!='sha'} and x['state']==y['state']
  n+=1
 assert (world/'limits.json').read_bytes()==(newlife/world.name/'limits.json').read_bytes()
assert n==280 and (oldlife/'cohorts.csv').read_bytes()==(newlife/'cohorts.csv').read_bytes() and (oldlife/'timeline.csv').read_bytes()==(newlife/'timeline.csv').read_bytes()
X=list(csv.reader((oldlife/'individuals.csv').open()));Y=list(csv.reader((newlife/'individuals.csv').open()));assert len(X)==len(Y)==6856 and X[0]==Y[0] and X[0][0]=='sha' and X[0][-1]=='head'
for x,y in zip(X[1:],Y[1:]):
 assert x[0]==OLD and y[0]==SRC and x[1:-1]==y[1:-1]
 assert x[-1]==(oldlife/x[1]/'6.sha256').read_text().strip() and y[-1]==(newlife/y[1]/'6.sha256').read_text().strip()
v={'actualExactFinalSource':SRC,'tree':TREE,'actualResearchWorkflowHead':os.environ['VERIFIED_WORKFLOW_HEAD'],'actualOriginalSameNativeTests':len(b),
 'actualExactFinalDefaultOriginalNamedTestPassed':True,'actualExactFinalDefaultCompiledWasmSHA256':fresh[nw[0]],'actualExactFinalDefaultWasmIdenticalToPriorRuntimeIdenticalOriginalSource':True,
 'actualExactFinalDefaultWasmBytes':207825,'actualPriorSource':OLD,'actualExistingOriginalOfficialWorkflowSHA':gitblob((P/'exact-original-release.yml').read_bytes()),'actualExactFinal280PhysicalStates':n,
 'actualIdenticalExactFinalIndividualBirthLifeDeathMaterialRows':len(X)-1,'actualAllOriginalNonPublicationStepsSucceededBeforeProof':True,
 'actualPreviousIndependentExactModeProofVerified':True,'actualNewDistFiles':len(fresh),'noProductionOrDistRefWriteOrDeployment':True,'notPublicValidation':True}
(P/'exact-final-proof.json').write_text(json.dumps(v,indent=2,sort_keys=True)+'\n')
