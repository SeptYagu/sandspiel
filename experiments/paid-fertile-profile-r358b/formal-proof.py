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
SRC='487829c2306577b865e9ca0add3657da7ddad113';TREE='d2a11a3681add01af0df8e35a6458ed5f7cf8156';OLD='25501d760297072fd4c5821b811e2c76031cff00'
assert (P/'source').read_text().splitlines()==[os.environ['VERIFIED_WORKFLOW_HEAD'],SRC,TREE,OLD] and os.environ['GITHUB_SHA']==SRC
seal(A);assert sha((A/'evidence.sha256').read_bytes())=='00a828a20f8701fd00588eab2bc9ced8bdb514863a887437cb358b04360d75f3'
assert (A/'source').read_text().splitlines()[1]==OLD and (A/'actual-build-commit.txt').read_text().strip()==OLD
assert gitblob((P/'base-colonization.rs').read_bytes())=='fe1e4afc340211536d0ad83f1bb0b01859df5853' and gitblob((P/'colonization.rs').read_bytes())=='695fe9506cf8ba3e4e8432a974dd84552d6eec7e'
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
assert 'R358B_PAID_CURRENT_FERTILE_ARRIVAL fixtures_per_profile=384 old_fertile=0 old_litter=32 old_neutral=352 current_fertile=64 current_litter=32 current_neutral=288 structural_mineral_no_birth_no_rng=true' in (P/'native-ecology.log').read_text()
# Preserve both failures and the actually verified exact candidate-only physical outcomes.
Q=Path('prior-failed');T=Path('prior-physical')
seal(Q)
assert sha((Q/'evidence.sha256').read_bytes())=='cff9c9b8544f1724ef843e72dda087487b1c85a6902c9c3d852566a74f6fa7d8'
assert (Q/'source').read_text().splitlines()[:2]==['79dbdc5c25659795611eeb6b040b5a65df6c7a0e','90e80063b939cf5e95f2aa19f6f16497f1e9bde8']
assert 'soil::tests::rainfall_and_groundwater_long_run_mass_balance ... FAILED' in (Q/'native-ecology.log').read_text()
assert gitblob((Q/'colonization.rs').read_bytes())=='2c5b49aeacd7c960232734ddda1e6ea7d8694c04'
assert gitblob((P/'lib.rs').read_bytes())=='28eb8e2a7c4b2f9fff2b55ad94d6393591e25407'
lib=(P/'lib.rs').read_text()
assert 'pub(crate) fn generous_ecology(&self) -> bool {\n        #[cfg(test)]\n        {self.test_generous_ecology}\n        #[cfg(not(test))]\n        {true}\n    }' in lib and 'test_generous_ecology:true,' in lib
old=(Q/'colonization.rs').read_text().split('#[cfg(test)]\nmod tests {',1)[0]
new=(P/'colonization.rs').read_text().split('#[cfg(test)]\nmod tests {',1)[0]
line='let p=patch(u,(i/h) as i32,y as i32,ground&&roll%4==0);'
replacement='// Keep the historical test-only original profile as an actual comparator.\n    // Gameplay always uses generous_ecology(); no new gameplay setting.\n    let p=patch(u,(i/h) as i32,y as i32,ground&&roll%4==0&&u.generous_ecology());'
assert old.count(line)==1 and new==old.replace(line,replacement)
assert gitblob((P/'soil.rs').read_bytes())=='da2ab7b80f44cd7769d1e86d970dcaf735cbb035'
assert gitblob((P/'base-soil.rs').read_bytes())=='a696b5b4fed72cf0a3914321f3e878316d02c4b6'
tag='    #[test]\n    fn rainfall_and_groundwater_long_run_mass_balance() {'
assert (P/'base-soil.rs').read_text().split(tag,1)[0]==(P/'soil.rs').read_text().split(tag,1)[0]
assert sha((T/'summary.json').read_bytes())=='7b742f998739d179598a9fa33b6a8956d85a215a3514f128892bc66b480ec139'
prior=read(T/'summary.json');assert prior['actual36PhysicalIdentityCheckpointsExact'] and prior['noOriginalBaselineReruns']
assert all(row['source'][1]=='90e80063b939cf5e95f2aa19f6f16497f1e9bde8' for row in prior['actualFourExactFinalCandidateTrajectories'])
# Actual current branch is unchanged; the legacy profile is an old test-only arm.
# Compare all real rows, not merely the old failed threshold or favorable new metrics.
E=read(Path(__file__).parent/'profile-expectations.json')
actual={'false':{},'true':{}}
for l in (P/'generous-profile.log').read_text().splitlines():
 m=re.search(r'PLAYABLE_PROFILE seed=(\d+) generous=(\w+) \[grass,seed,fungus,tree_leaf,mite,predator\] (\[\[.*\]\])',l)
 if m:actual[m[2]].setdefault(m[1],{})['counts']=json.loads(m[3])
 m=re.search(r'PROFILE_STRESS seed=(\d+) generous=(\w+) shaded_leaves_d3=(\d+) leaf_steps=(\d+) fasting_predator_d1=(\d+)',l)
 if m:actual[m[2]].setdefault(m[1],{})['stress']=list(map(int,m.groups()[2:]))
assert actual['false']==E['oldLegacyExact'] and actual['true']==E['measuredCurrentExact'],actual
(P/'actual-profile-comparison.json').write_text(json.dumps({'oldActualOfficialReceipts':E,'finalCurrentActual':actual},indent=2,sort_keys=True)+'\n')
lines=(P/'native-ecology.log').read_text()
assert 'R358B_HYDROLOGY isolated_original_1600_ticks_match_total=384' in lines
m=re.search(r'R358B_HYDROLOGY actual_first_biological_tick=(\d+) original_partial=(\d+) full=(\d+) compartments=(\[.*?\]) natural_arrivals=(\[.*?\])',lines)
assert m, 'actual original physical subtotal difference must be observed'
tick,partial,total=map(int,m.groups()[:3]);compartments=json.loads(m[4]);arrivals=json.loads(m[5])
assert partial==383 and total==384 and sum(compartments)==total and sum(compartments[:6])==partial and sum(compartments[6:])==1 and arrivals[2]>0
actual_water={'tick':tick,'oldSubtotal':partial,'completeTotal':total,'actualEightCompartments':compartments,'actualNaturalArrivals':arrivals}
(P/'actual-water-compartments.json').write_text(json.dumps(actual_water,indent=2,sort_keys=True)+'\n')
(P/'actual-original-failure-and-equivalence.json').write_text(json.dumps({'priorSource':prior['actualFourExactFinalCandidateTrajectories'][0]['source'][1],'priorActual36PhysicalStatesAndLineage':True,'previousFailureEvidenceSHA':sha((Q/'evidence.sha256').read_bytes()),'newRuntimeOnlyExistingGenerousProfileCondition':True,'actualProductionProfileAlwaysTrueSourceBlob':'28eb8e2a7c4b2f9fff2b55ad94d6393591e25407','newExactFinalActualLegacyProfileRowsEqualOriginal':True,'newExactFinalActualCurrentRowsEqualPriorMeasuredCandidate':True,'noPriorFieldsRerun':True,'actualWaterVerification':actual_water},indent=2,sort_keys=True)+'\n')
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
v={'actualExactFinalSource':SRC,'tree':TREE,'actualResearchWorkflowHead':os.environ['VERIFIED_WORKFLOW_HEAD'],'actualOriginalNativeNamesRetained':len(a),'actualCandidateNativeNames':len(b),'actualOriginalOfficialWorkflowSHA':gitblob((P/'exact-original-release.yml').read_bytes()),'actualPriorSource':OLD,'actualOriginalAndNewChecksummedLifeSnapshots':n,'actualChangedLifePhysicalStates':changed,'actualIndexZeroChangedStatesObserved':opening_different,'actualOriginalAndNewIndividualIdentityRows':[len(X)-1,len(Y)-1],'actualOriginalAndCurrentProfileReceiptsExactlyRestored':True,'actualHydrologyCompleteWater':actual_water,'priorMeasured36PhysicalAndLineageEvidenceNotRerun':True,'actualMeasuredCohortComparisonNotGlobalAcceptance':cohorts,'actualOldWasmSHA':orig[ow[0]],'actualNewWasmSHA':fresh[nw[0]],'actualAllOriginalNonPublicationStepsSucceededBeforeProof':True,'actualNewDistFiles':len(fresh),'noProductionOrDistRefWriteOrDeployment':True,'notPublicValidation':True}
(P/'exact-final-proof.json').write_text(json.dumps(v,indent=2,sort_keys=True)+'\n')
