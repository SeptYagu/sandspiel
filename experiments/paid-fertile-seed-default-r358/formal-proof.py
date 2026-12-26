"""Extra exact final source receipt, intentional ecological change is measured rather than forced equal."""
from pathlib import Path
import csv,hashlib,json,os,re,sys
def sha(b):return hashlib.sha256(b).hexdigest()
def read(p):return json.loads(p.read_bytes())
def gitblob(b):return hashlib.sha1(('blob '+str(len(b))+'\0').encode()+b).hexdigest()
def files(d):return {p.relative_to(d).as_posix():sha(p.read_bytes())for p in d.rglob('*')if p.is_file()}
def seal(d):
 m=files(d);o={n.removeprefix('./'):h for h,n in(l.split('  ',1)for l in(d/'evidence.sha256').read_text().splitlines())}
 assert {k:v for k,v in m.items()if k!='evidence.sha256'}==o;return m
P=Path('proof-formal');A=Path('prior-proof');F=Path('dist')
SRC='90e80063b939cf5e95f2aa19f6f16497f1e9bde8';TREE='51eeb67980ed35cc649139d29fdb610363377f13';OLD='25501d760297072fd4c5821b811e2c76031cff00'
assert (P/'source').read_text().splitlines()==[os.environ['VERIFIED_WORKFLOW_HEAD'],SRC,TREE,OLD] and os.environ['GITHUB_SHA']==SRC
seal(A);assert sha((A/'evidence.sha256').read_bytes())=='00a828a20f8701fd00588eab2bc9ced8bdb514863a887437cb358b04360d75f3'
assert (A/'source').read_text().splitlines()[1]==OLD and (A/'actual-build-commit.txt').read_text().strip()==OLD
assert gitblob((P/'base-colonization.rs').read_bytes())=='fe1e4afc340211536d0ad83f1bb0b01859df5853' and gitblob((P/'colonization.rs').read_bytes())=='2c5b49aeacd7c960232734ddda1e6ea7d8694c04'
assert (P/'Cargo.toml').read_bytes()==(P/'base-Cargo.toml').read_bytes()==(A/'Cargo.toml').read_bytes()
for n in ('rustc.txt','wasm-pack.txt','Cargo.lock','exact-original-release.yml'):assert (P/n).read_bytes()==(A/n).read_bytes()
assert gitblob((P/'exact-original-release.yml').read_bytes())=='26267c49aa72e5fab9d9df69f7fe6de040e46ea1'
assert (P/'actual-build-commit.txt').read_text().strip()==SRC
fresh=files(F);freshseal={n.removeprefix('./'):h for h,n in(l.split('  ',1)for l in(P/'actual-dist.sha256').read_text().splitlines())};assert fresh==freshseal
orig={n.removeprefix('./'):h for h,n in(l.split('  ',1)for l in(A/'actual-dist.sha256').read_text().splitlines())}
ow=[q for q in orig if q.endswith('.module.wasm')];nw=[q for q in fresh if q.endswith('.module.wasm')];assert len(ow)==len(nw)==1
assert orig[ow[0]]=='b9dc618ebb23bacce04722002bb4d0d91bc725eda0827cf0e61a29e91cbfff95'
names=lambda p:set(re.findall(r'^test (\S+) \.\.\. ok$',p.read_text(),re.M))
a,b=names(A/'native-ecology.log'),names(P/'native-ecology.log')
assert len(a)==200 and b==a|{'colonization::r357_fertile_seed_arrival_paid_default_boundaries'}
assert 'R357_PAID_DEFAULT_FERTILE_ARRIVAL fixtures=384 paid_fertile=64 prior_paid_litter=32 unchanged=288 structural_mineral_no_birth_no_rng=true' in (P/'native-ecology.log').read_text()
oldlife=Path('prior-life');newlife=Path(sys.argv[1]);assert set(files(oldlife))==set(files(newlife))
n=0;changed=[];opening_different=[]
for world in sorted(d for d in oldlife.iterdir()if d.is_dir()):
 previous=[None,None]
 for j in range(7):
  f=world/f'{j}.json';g=newlife/world.name/f'{j}.json';x=read(f);y=read(g)
  assert x['run']['sha']==OLD and y['run']['sha']==SRC
  for k,(row,p) in enumerate(((x,f),(y,g))):
   if j==0:previous[k]=row['run']['initial']
   assert row['previous']==previous[k] and row['index']==j
   previous[k]=sha(p.read_bytes());assert previous[k]==p.with_suffix('.sha256').read_text().strip()
  assert {k:v for k,v in x['run'].items()if k!='sha'}=={k:v for k,v in y['run'].items()if k!='sha'}
  if x['state']!=y['state']:
   changed.append([world.name,j])
   if j==0:opening_different.append(world.name)
  n+=1
 assert (world/'limits.json').read_bytes()==(newlife/world.name/'limits.json').read_bytes()
assert n==280
X=list(csv.reader((oldlife/'individuals.csv').open()));Y=list(csv.reader((newlife/'individuals.csv').open()))
assert len(X)>1 and len(Y)>1 and X[0]==Y[0] and X[0][0]=='sha' and X[0][-1]=='head'
for rows,d,source in [(X,oldlife,OLD),(Y,newlife,SRC)]:
 for row in rows[1:]:
  assert row[0]==source and row[-1]==(d/row[1]/'6.sha256').read_text().strip()
def relevant(p):
 return {tuple(row[k]for k in ('season','arm','species','cohort')):row for row in csv.DictReader(p.open()) if row['season']=='all' and row['species'] in ['Plant','Seed','Mite','Predator','Fungus']}
R,S=relevant(oldlife/'cohorts.csv'),relevant(newlife/'cohorts.csv')
keys=sorted(set(R)|set(S));cohorts=[]
for key in keys:
 cols=['n','alive','dead','total','days','ratio','causes']
 cohorts.append({'key':key,'old':{k:R[key][k] for k in cols}if key in R else None,'candidate':{k:S[key][k] for k in cols}if key in S else None})
v={'actualExactFinalSource':SRC,'tree':TREE,'actualResearchWorkflowHead':os.environ['VERIFIED_WORKFLOW_HEAD'],'actualOriginalNativeNamesRetained':len(a),'actualCandidateNativeNames':len(b),'actualOriginalOfficialWorkflowSHA':gitblob((P/'exact-original-release.yml').read_bytes()),'actualPriorSource':OLD,'actualOriginalAndNewChecksummedLifeSnapshots':n,'actualChangedLifePhysicalStates':changed,'actualIndexZeroChangedStatesObserved':opening_different,'actualOriginalAndNewIndividualIdentityRows':[len(X)-1,len(Y)-1],'actualMeasuredCohortComparisonNotGlobalAcceptance':cohorts,'actualOldWasmSHA':orig[ow[0]],'actualNewWasmSHA':fresh[nw[0]],'actualAllOriginalNonPublicationStepsSucceededBeforeProof':True,'actualNewDistFiles':len(fresh),'noProductionOrDistRefWriteOrDeployment':True,'notPublicValidation':True}
(P/'exact-final-proof.json').write_text(json.dumps(v,indent=2,sort_keys=True)+'\n')
