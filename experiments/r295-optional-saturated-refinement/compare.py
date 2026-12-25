"""Actual optional mode evidence, prior real signed-by-commit artifacts and no new field claim."""
from pathlib import Path
import json,os,hashlib,subprocess
P=Path('proof-summary');S='82b170359b06913163294f7b6c2c92345f01be41';T='6e8e3588749480c4686ba99f6516722fb73e7f85';O='8956b80ef63b25a28d56d2c345ff95e5d166c5b1';R='99147c8c22e0b810c2e83eaf2b716183a938f9c4';WF=os.environ['GITHUB_SHA'];W='98be198f2fd9d6a911009a223e5aa30d31557224';assert WF!=W;sha=lambda b:hashlib.sha256(b).hexdigest();read=lambda p:json.loads(p.read_bytes());L=read(Path(__file__).with_name('prior-lock.json'));NEW=read(Path(__file__).with_name('new-mode-lock.json'))
def allfiles(d):return {f.relative_to(d).as_posix():sha(f.read_bytes())for f in d.rglob('*')if f.is_file()}
def seal(d):
 m=allfiles(d);manifest={n:h for h,n in(l.split('  ./',1)for l in(d/'evidence.sha256').read_text().splitlines())};assert set(m)==set(manifest)|{'evidence.sha256'} and all(m[n]==h for n,h in manifest.items());return m
for name,l in L.items():
 p=Path(name);assert allfiles(p)==l['members'],name
 if 'sourceLines'in l:assert (p/'source').read_text().splitlines()==l['sourceLines']
 if 'evidence.sha256'in l['members']:assert seal(p)==l['members']
summary=read(Path('measured-r295-summary/summary.json'));assert summary['source']==R and summary['actualNewFields']==6 and summary['noDeployment'] and summary['noNewHistoricalRuns'];assert len(summary['cases'])==6
prior=Path('measured-r295-build');assert (prior/'source').read_text().splitlines()[0]==R and 'test result: ok.'in(prior/'native-full.log').read_text() and '0 failed;'in(prior/'native-full.log').read_text()
raw={}
for mode in ['off','broad','refined']:
 d=Path('new/r298-mode-'+mode);raw[mode]=seal(d);assert raw[mode]==NEW[mode]['members'];assert (d/'source').read_text().splitlines()==NEW[mode]['sourceLines']==[W,S,T,O,mode]
 assert len((d/'native-parity.txt').read_text().splitlines())==104 and 'Reviewed native checkpoints match'in(d/'default-native-review.log').read_text()
 n=(d/'native-full.log').read_text();assert f'test result: ok. {192 if mode=="off" else 193} passed; 0 failed;'in n
 if mode!='off':assert 'test result: ok. 1 passed; 0 failed'in(d/'native-targeted.log').read_text()
 assert ('test result: ok.'in(d/'combined-native.log').read_text())if mode=='refined'else True
 assert all((d/x).read_bytes()==(Path('new/r298-mode-off')/x).read_bytes()for x in ['botany.rs','Cargo.toml','lifetime.rs','lib.rs','Cargo.lock'])
 assert (d/'Cargo.lock').read_bytes()==(prior/'Cargo.lock').read_bytes()
 # The active refinement source, with only its compile option specialized to true, is byte-for-byte the original actually measured R295 source and test logic.
 b=(d/'botany.rs').read_text().replace('(cfg!(feature="fertile-crown-seed-saturated-wait")&&water(cap.rb)>=MAX_WATER&&cap_age<4)','(water(cap.rb)>=MAX_WATER&&cap_age<4)').replace('||\n        (water(cap.rb)>=MAX_WATER&&cap_age<4)','||(water(cap.rb)>=MAX_WATER&&cap_age<4)').replace('||\n                (mode==19&&!cfg!(feature="fertile-crown-seed-saturated-wait"))','')
 assert b==(prior/'exact-product-botany.rs').read_text()
 c=(d/'Cargo.toml').read_text().replace('# Independently validated selective wait for genuinely hydrated young caps.\n# Opt-in separately: preserve the broad crown option and the shipping default.\nfertile-crown-seed-saturated-wait = ["fertile-crown-seed"]\n','')
 assert c==(prior/'exact-product-Cargo.toml').read_text() and (d/'lifetime.rs').read_bytes()==(prior/'exact-product-lifetime.rs').read_bytes() and (d/'lib.rs').read_bytes()==(prior/'exact-product-lib.rs').read_bytes()
for k in ['prior-off','prior-broad']:
 subprocess.run(['node',str(Path(__file__).with_name('fixture.cjs')),k+'/actual.wasm',k,str(P/(k+'-witness.json'))],check=True)
a,b=[read(P/(k+'-witness.json'))for k in ['prior-off','prior-broad']]
n={mode:read(Path('new/r298-mode-'+mode+'/wasm-fixture.json'))for mode in ['off','broad','refined']}
for mode,old in [('off',a),('broad',b)]:
 r=n[mode];assert r['results']==old['results'] and r['imports']==old['imports'] and r['exports']==old['exports']
 k='prior-'+mode
 assert (Path('new/r298-mode-'+mode)/'native-parity.txt').read_bytes()==(Path(k)/'native-parity.txt').read_bytes()
assert n['refined']['imports']==b['imports'] and n['refined']['exports']==b['exports']
assert len(a['results'])==len(b['results'])==len(n['refined']['results'])==10
changed=[]
for old,off,new in zip(b['results'],a['results'],n['refined']['results']):
 assert old['name']==off['name']==new['name'] and old['initial']==old['final'] and off['initial']==off['final'] and new['initial']==new['final']
 if old!=new:
  assert old['name']=='young-saturated' and old['capW']==6 and old['age']==3 and old['moved'] and not new['moved'] and off==new
  changed.append(old['name'])
assert changed==['young-saturated']
obs=next(c for c in summary['cases']if c['key']=='external-lake-s')
def vals(c):return {'F0LifetimeTicks':c['actualLifetimeTicks'],'F0DirectSeeds':c['actualDirectSeeds'],'G1':c['G1'],'totalActualGrassSeedMeals':sum(c['windows']['1-56']['actualMealEventsByType'][:2]),'lateActualGrassSeedMeals':sum(c['windows']['15-56']['actualMealEventsByType'][:2]),'totalActualMiteBirths':c['windows']['1-56']['miteBirths'],'lateActualMiteBirths':c['windows']['15-56']['miteBirths'],'foliageDaySum':c['windows']['1-56']['foliageDaySum']}
other=[c['key']for c in summary['cases']if c['key']!='external-lake-s' and c['preregisteredEventPredictionAndActualComparison']['predictedComparisonFromPriorPhysicalEvents']=='R293' and c['preregisteredEventPredictionAndActualComparison']['actualFullNonObserverRawEqualToPrediction']]
assert len(other)==5 and obs['preregisteredEventPredictionAndActualComparison']['actualFullNonObserverRawEqualToPrediction']
result={'source':S,'tree':T,'workflowHead':WF,'originalModeWorkflowHead':W,'originalModeRun':51721373337,'originalFailedSummaryJob':159889267014,'originalSummaryFailureRetained':True,'noNewCompilation':True,'priorNativeFieldSource':R,'priorActualFieldRun':51710395416,'priorActualFields':6,'noNewFieldClaim':True,'newRealCompiledOptionModes':['off','broad','refined'],'oldDefaultAndExistingBroadNative104ByteEqual':True,'oldDefaultAndExistingBroadActualTenWasmCaseStatesByteEqual':True,'newRefinedActualNativeWasmParityPassed':True,'actualRefinedOnlyChangedDirectWasmCase':changed,'oldYoungSaturatedCase':next(x for x in b['results']if x['name']=='young-saturated'),'refinedYoungSaturatedCase':next(x for x in n['refined']['results']if x['name']=='young-saturated'),'exactOriginalR295ActiveSourceProjection':True,'fiveActualRawWorldsEqualEarlierBroad':other,'priorActualExternalLakeTradeoffBroad':vals(obs['previousR293']),'priorActualExternalLakeTradeoffRefined':vals(obs['candidate']),'defaultRemainsOff':True,'oldBroadExplicitModeRetained':True,'noDeployment':True,'newModeOriginalMemberManifest':raw,'priorLockedOriginalMembers':L}
(P/'summary.json').write_text(json.dumps(result,indent=2,sort_keys=True)+'\n')
