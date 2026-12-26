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
P=Path('proof-formal');A=Path('prior-proof');O=Path('result');O.mkdir(exist_ok=True)
SRC='487829c2306577b865e9ca0add3657da7ddad113';TREE='d2a11a3681add01af0df8e35a6458ed5f7cf8156';OLD='25501d760297072fd4c5821b811e2c76031cff00'
assert (P/'source').read_text().splitlines()==['4f025fca1843a46ef99f100ea343cfcd9ae9709f',SRC,TREE,OLD]
seal(P)
assert sha((P/'evidence.sha256').read_bytes())=='0926f6268f19f19f01c18a80cfbd66038efc33b06312e465399dec078fd8f24b'
assert sha((P/'native-ecology.log').read_bytes())=='abc6f8e3e302ba146e863124a52c78756c9e83491f25e15ee47ddea073bb876f'
assert sha((P/'generous-profile.log').read_bytes())=='058b09d7a61b8dd8f8b576b6f24d6a90a4ba16515e3df821966f4c5049ccd6b9'
seal(A);assert sha((A/'evidence.sha256').read_bytes())=='00a828a20f8701fd00588eab2bc9ced8bdb514863a887437cb358b04360d75f3'
assert (A/'source').read_text().splitlines()[1]==OLD and (A/'actual-build-commit.txt').read_text().strip()==OLD
assert gitblob((P/'base-colonization.rs').read_bytes())=='fe1e4afc340211536d0ad83f1bb0b01859df5853' and gitblob((P/'colonization.rs').read_bytes())=='695fe9506cf8ba3e4e8432a974dd84552d6eec7e'
assert (P/'Cargo.toml').read_bytes()==(P/'base-Cargo.toml').read_bytes()==(A/'Cargo.toml').read_bytes()
for n in ('rustc.txt','wasm-pack.txt','Cargo.lock','exact-original-release.yml'):assert (P/n).read_bytes()==(A/n).read_bytes()
assert gitblob((P/'exact-original-release.yml').read_bytes())=='26267c49aa72e5fab9d9df69f7fe6de040e46ea1'
assert (P/'actual-build-commit.txt').read_text().strip()==SRC
fresh={n.removeprefix('./'):h for h,n in(l.split('  ',1)for l in(P/'actual-dist.sha256').read_text().splitlines())};assert len(fresh)==55 and all(re.fullmatch(r'[0-9a-f]{64}',h)for h in fresh.values())
# Original Actions actually built/validated the static output and actual browser; raw candidate dist ZIP may have been skipped because the extra checker failed, so this is the sealed manifest only, not independent dist bytes or a public deployment.
orig={n.removeprefix('./'):h for h,n in(l.split('  ',1)for l in(A/'actual-dist.sha256').read_text().splitlines())}
ow=[q for q in orig if q.endswith('.module.wasm')];nw=[q for q in fresh if q.endswith('.module.wasm')];assert len(ow)==len(nw)==1
assert orig[ow[0]]=='b9dc618ebb23bacce04722002bb4d0d91bc725eda0827cf0e61a29e91cbfff95'
assert sha((P/'actual-dist.sha256').read_bytes())=='07ccfd51a0130d3b7cc395ad53eec73b39c4402a4638afc85d18bcb2ab8249d8'
assert nw==['36195db18a28ff5c7d12.module.wasm'] and fresh[nw[0]]=='4bad9c8fdeeb3671c3654930b1e31a5ce281176f2e36eff1ceedcec4ec652376'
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
profile_receipt={'oldActualOfficialReceipts':E,'finalCurrentActual':actual}
assert sha((P/'actual-profile-comparison.json').read_bytes())=='df0721dc1bd475442b9ee8d4aff4eefca812835a36368cd61a02cce6c4f2a30b'
assert profile_receipt==read(P/'actual-profile-comparison.json')
(O/'actual-profile-comparison.json').write_text(json.dumps(profile_receipt,indent=2,sort_keys=True)+'\n')
lines=(P/'native-ecology.log').read_text()
assert 'R358B_HYDROLOGY isolated_original_1600_ticks_match_total=384' in lines
m=re.search(r'R358B_HYDROLOGY actual_first_biological_tick=(\d+) original_partial=(\d+) full=(\d+) compartments=(\[.*?\]) natural_arrivals=(\[.*?\])',lines)
assert m, 'actual original physical subtotal difference must be observed'
tick,partial,total=map(int,m.groups()[:3]);compartments=json.loads(m[4]);arrivals=json.loads(m[5])
assert partial==383 and total==384 and sum(compartments)==total and sum(compartments[:6])==partial and sum(compartments[6:])==1 and arrivals[2]>0
actual_water={'tick':tick,'oldSubtotal':partial,'completeTotal':total,'actualEightCompartments':compartments,'actualNaturalArrivals':arrivals}
assert sha((P/'actual-water-compartments.json').read_bytes())=='799613cce41c7aa15cfe489cc52102be3aa74d2c76cda1503cd12e3300acb138'
assert actual_water==read(P/'actual-water-compartments.json')
(O/'actual-water-compartments.json').write_text(json.dumps(actual_water,indent=2,sort_keys=True)+'\n')
(O/'actual-original-failure-and-equivalence.json').write_text(json.dumps({'priorSource':prior['actualFourExactFinalCandidateTrajectories'][0]['source'][1],'priorActual36PhysicalStatesAndLineage':True,'previousFailureEvidenceSHA':sha((Q/'evidence.sha256').read_bytes()),'newRuntimeOnlyExistingGenerousProfileCondition':True,'actualProductionProfileAlwaysTrueSourceBlob':'28eb8e2a7c4b2f9fff2b55ad94d6393591e25407','newExactFinalActualLegacyProfileRowsEqualOriginal':True,'newExactFinalActualCurrentRowsEqualPriorMeasuredCandidate':True,'noPriorFieldsRerun':True,'actualWaterVerification':actual_water},indent=2,sort_keys=True)+'\n')
assert sha((P/'actual-original-failure-and-equivalence.json').read_bytes())=='b3d51638f5b2d65712248d20201044ca260223452bd7a62984d00c475beb4e3a'
job=read(Path(__file__).parent/'terminal-job-steps.json')
assert job['originalRun']==51925057469 and job['originalJob']==160541061071 and job['source']==SRC and job['workflowHead']=='4f025fca1843a46ef99f100ea343cfcd9ae9709f' and job['jobConclusion']=='failure'
by={x['number']:x for x in job['steps']}
assert all(by[n]['conclusion']=='success' for n in range(9,42)) and by[8]['conclusion']=='skipped'
assert sum(x['conclusion']=='success'for x in job['steps'])==45
assert [x['number']for x in job['steps']if x['conclusion']=='failure']==[42]
assert by[35]['name']=='Build' and by[36]['name']=='Validate static output' and by[37]['name']=='Check release WASM against scalar particles, wind and heat' and by[38]['name']=='Browser smoke test'
assert by[45]['conclusion']=='skipped' # raw dist not available because optional extra checker failed.
(O/'actual-original-job-steps.json').write_text(json.dumps(job,indent=2,sort_keys=True)+'\n')
oldlife=Path('prior-life');newlife=Path(sys.argv[1]);assert set(files(oldlife))==set(files(newlife))
n=0;changed=[];opening_different=[];limits_counts=[];initial_matched=0;all_limits={0:{},1:{}}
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

 limits1=read(world/'limits.json');limits2=read(newlife/world.name/'limits.json')
 final1=read(world/'6.json')['state']['trial']['records'];final2=read(newlife/world.name/'6.json')['state']['trial']['records']
 assert len(limits1)==len(final1) and len(limits2)==len(final2)
 all_limits[0][world.name]=limits1;all_limits[1][world.name]=limits2
 def initial(records,limit,start):
  return {idx:(r['species'],r['birth'],limit[idx]) for idx,r in enumerate(records) if r['birth']==start and r['parent'] is None and not r['arrival'] and r.get('residual_tree_origin') is None}
 a0=initial(final1,limits1,x['run']['start']);b0=initial(final2,limits2,y['run']['start'])
 assert a0==b0;'Each genuine initial founder retains its actual same assigned age limit; later born identities differ by ecology.'
 initial_matched+=len(a0);limits_counts.append([world.name,len(limits1),len(limits2)])
assert n==280 and len(changed)==43 and initial_matched==1200
X=list(csv.reader((oldlife/'individuals.csv').open()));Y=list(csv.reader((newlife/'individuals.csv').open()))
assert len(X)>1 and len(Y)>1
required={'sha','world','id','species','birthTick','normalLimitTicks','designMeanTicks','head'}
optional_residual={'residualTreeOwner','residualTreeSource','residualTreeParentFinishTick'}
assert required<=set(X[0]) and required<=set(Y[0]) and set(X[0])^set(Y[0])<=optional_residual
for which,(rows,d,source) in enumerate([(X,oldlife,OLD),(Y,newlife,SRC)]):
 seen=set();I={k:i for i,k in enumerate(rows[0])}
 for row in rows[1:]:
  assert row[I['sha']]==source and row[I['head']]==(d/row[I['world']]/'6.sha256').read_text().strip()
  world=row[I['world']];owner=int(row[I['id']]);mean,limit=all_limits[which][world][owner]
  assert int(row[I['designMeanTicks']])==mean and int(row[I['normalLimitTicks']])==limit
  assert (world,owner)not in seen;seen.add((world,owner))
 assert len(seen)==sum(len(x)for x in all_limits[which].values())
def relevant(p):
 return {tuple(row[k]for k in ('season','arm','species','cohort')):row for row in csv.DictReader(p.open()) if row['season']=='all' and row['species'] in ['Plant','Seed','Mite','Predator','Fungus']}
R,S=relevant(oldlife/'cohorts.csv'),relevant(newlife/'cohorts.csv')
keys=sorted(set(R)|set(S));cohorts=[]
for key in keys:
 cols=['n','alive','dead','total','days','ratio','causes']
 cohorts.append({'key':key,'old':{k:R[key][k] for k in cols}if key in R else None,'candidate':{k:S[key][k] for k in cols}if key in S else None})
assert len(X)-1==6855 and len(Y)-1==7167
v={'actualExactFinalSource':SRC,'tree':TREE,'actualOriginalPreflightResearchHead':'4f025fca1843a46ef99f100ea343cfcd9ae9709f','actualEvidenceOnlyWorkflowHead':os.environ['GITHUB_SHA'],'actualOriginalNativeNamesRetained':len(a),'actualCandidateNativeNames':len(b),'actualOriginalOfficialWorkflowSHA':gitblob((P/'exact-original-release.yml').read_bytes()),'actualPriorSource':OLD,'actualOriginalAndNewChecksummedLifeSnapshots':n,'actualChangedLifePhysicalStates':changed,'actualIndexZeroChangedStatesObserved':opening_different,'actualOriginalAndNewIndividualIdentityRows':[len(X)-1,len(Y)-1],'actualEachRealIndividualOwnAgeLimitCountedAgainstCSV':limits_counts,'actualSameInitialFounderAssignedLimits':initial_matched,'actualOriginalAndCurrentProfileReceiptsExactlyRestored':True,'actualHydrologyCompleteWater':actual_water,'priorMeasured36PhysicalAndLineageEvidenceNotRerun':True,'actualMeasuredCohortComparisonNotGlobalAcceptance':cohorts,'actualOldWasmSHA':orig[ow[0]],'actualNewWasmSHA':fresh[nw[0]],'actualOriginalNonPublicationStepsAllSucceededBeforeExtraChecker':True,'actualOriginalJobId':160541061071,'originalExtraCheckerActualFailurePreserved':True,'actualOriginalSealedCandidateBuildManifestOnlyNoNewWasmBinaryOrPublicClaim':True,'actualNewDistFiles':len(fresh),'noProductionOrDistRefWriteOrDeployment':True,'notPublicValidation':True}
(O/'exact-final-proof.json').write_text(json.dumps(v,indent=2,sort_keys=True)+'\n')
