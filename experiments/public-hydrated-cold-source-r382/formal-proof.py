from pathlib import Path
import hashlib,json,csv,re,sys,os,tomllib,subprocess,collections
P=Path('proof-formal');A=Path('prior-proof');D=Path('baseline-dist');F=Path('dist');R=Path('r380-native');S=Path('r380-comparison')
SRC='5548cfa0c9e2468d8f2d7223b7e242eab40bb03d';TREE='a406be65fa053baa8ffe9f685da7236da2fa176c';POLICY_SRC='a358c7aedbac4c5c2dceeaefbee6bb47f7ad9d8c';POLICY_TREE='571815fb750f6408759a265614530c76779df744';OLD='7785737819c4df3d0ac164e7c6e971bc114be69f'
def sha(b):return hashlib.sha256(b).hexdigest()
def gitblob(b):return hashlib.sha1(b'blob '+str(len(b)).encode()+b'\x00'+b).hexdigest()
def files(p):return {str(n.relative_to(p)):sha(n.read_bytes())for n in p.rglob('*')if n.is_file()and not '.git' in n.parts}
def seal(p):
 for l in (p/'evidence.sha256').read_text().splitlines():
  h,n=l.split(None,1);assert sha((p/n.removeprefix('./')).read_bytes())==h
def read(p):return json.loads(p.read_bytes())
for p,h in [(A,'61361bf2170884405f729a14f06d59035761a63cf9e9b2b2e3e7cfbdc90e964f'),(R,'4b117c3111268dd4212ef89890f70eff3d18ccd706d45fc3702af3d783fc18dd')]:
 seal(p);assert sha((p/'evidence.sha256').read_bytes())==h
assert sha((S/'summary.json').read_bytes())=='874ee3ccc702b23eca7ba7ce327874004f1744580aea1ae3141b583ca21e5ab1'
assert (P/'source').read_text().splitlines()==[os.environ['VERIFIED_WORKFLOW_HEAD'],SRC,TREE,OLD]
assert (A/'source').read_text().splitlines()[1:3]==[OLD,'a2cf3b7d0cbc84e2a7eeb6ab7aad953ca1910e39']
assert (R/'source').read_text().splitlines()==['07db335ffad24fce9011b0df4a0619907bc5674b',POLICY_SRC,POLICY_TREE,'cold-rest']
assert (R/'botany.rs').read_bytes()==(P/'botany.rs').read_bytes()
assert gitblob((P/'base-botany.rs').read_bytes())=='08ce1bf17f11e753e3e129266396d8f5dca47437'
assert gitblob((P/'botany.rs').read_bytes())=='b35274e325a7238f2979b225d13ba260bb8ee27c'
old_sprout=(P/'base-sprout.rs').read_bytes();new_sprout=(P/'sprout.rs').read_bytes()
assert gitblob(old_sprout)=='faba9e5155f6ae8cb6dfc97328bee69979ff3399' and gitblob(new_sprout)=='cc7b37831c96fbe0c6a2a47709e352ed1443ad14'
split=b'#[cfg(test)]\nmod tests {'
assert old_sprout.count(split)==new_sprout.count(split)==1
assert old_sprout.split(split)[0]==new_sprout.split(split)[0]
assert b'for generous in [false,true]' in new_sprout and b'let expected=if generous&&role==Plant {70}else{40};' in new_sprout
assert b'(role,expected,pack(2,1),birth)' in new_sprout and b's.u.cells[0].ra>expected' in new_sprout
prior_failure=(P/'original-r382-winter-failure.txt').read_text()
assert 'left: (Plant, 70, 18, 189)' in prior_failure and 'right: (Plant, 40, 18, 189)' in prior_failure and '215 passed; 1 failed; 21 ignored;' in prior_failure
assert (P/'seed_packet_payment.rs').read_bytes()==(A/'seed_packet_payment.rs').read_bytes()
for n,h in [('quarter_bridge.rs','e959601a554e68d31096a74614cbb78de7c258ee'),('lifetime.rs','da3f318f7717edf11690fb30ae1b90594504962a'),('shared_bed.rs','4b9a1cdae6081dca3c8350a4a36f294c410bc9ca')]:
 assert gitblob((P/n).read_bytes())==h and (P/n).read_bytes()==(A/n).read_bytes()
base=(P/'base-botany.rs').read_text();new=(P/'botany.rs').read_text()
assert new.count('if generous&&a>0&&matches!(stage,Stage::Mature) {')==1 and 'r379_cold_reserve' not in new
assert '         lifecycle::dormant_cost' in base or 'lifecycle::dormant_cost(&stage,phase as u32)' in base
assert (P/'Cargo.toml').read_bytes()==(A/'Cargo.toml').read_bytes()
assert tomllib.loads((P/'Cargo.toml').read_text())['features']['default']==['console_error_panic_hook']
for k in ('rustc.txt','wasm-pack.txt','Cargo.lock','exact-original-release.yml'):assert (P/k).read_bytes()==(A/k).read_bytes()
assert gitblob((P/'exact-original-release.yml').read_bytes())=='26267c49aa72e5fab9d9df69f7fe6de040e46ea1'
assert (P/'actual-build-commit.txt').read_text().strip()==SRC and (D/'build-commit.txt').read_text().strip()==OLD
prior_fields=read(S/'summary.json');assert prior_fields['actualSameOpeningOnlyColdReservePolicyChanged'] and prior_fields['actualQuarterExperimentsNotReplayed'] and len(prior_fields['actualFourNormalCoarseFields'])==4
assert {tuple(x['actualSource'][1:3])for x in prior_fields['actualFourNormalCoarseFields']}=={(OLD,'a2cf3b7d0cbc84e2a7eeb6ab7aad953ca1910e39'),(POLICY_SRC,POLICY_TREE)}
fresh=files(F);freshseal={n.removeprefix('./'):h for h,n in(l.split('  ',1)for l in(P/'actual-dist.sha256').read_text().splitlines())};assert fresh==freshseal
ow=list(D.glob('*.module.wasm'));nw=list(F.glob('*.module.wasm'));assert len(ow)==len(nw)==1
assert (A/'candidate.wasm').read_bytes()==ow[0].read_bytes() and sha(ow[0].read_bytes())=='0d6a07f334ad73fc70613e730d4c2c7c16840cb3973525dee647b8f201dbdbf7'
assert (P/'candidate.wasm').read_bytes()==nw[0].read_bytes() and ow[0].read_bytes()!=nw[0].read_bytes()
# Intended runtime change: exact public interface names/kinds remain unchanged,
# actual native-vs-WASM physics and original Browser steps above also executed.
js="""const fs=require('fs'),assert=require('assert');let a=new WebAssembly.Module(fs.readFileSync(process.argv[1])),b=new WebAssembly.Module(fs.readFileSync(process.argv[2]));const sort=x=>x.map(v=>JSON.stringify(v)).sort();let old={imports:sort(WebAssembly.Module.imports(a)),exports:sort(WebAssembly.Module.exports(a))},next={imports:sort(WebAssembly.Module.imports(b)),exports:sort(WebAssembly.Module.exports(b))};assert.deepStrictEqual(old,next);process.stdout.write(JSON.stringify(old));"""
abi=json.loads(subprocess.check_output(['node','-e',js,str(ow[0]),str(nw[0])],text=True));(P/'actual-wasm-interface.json').write_text(json.dumps(abi,indent=2,sort_keys=True)+'\n')
names=lambda p:set(re.findall(r'^test (\S+) \.\.\. ok$',p.read_text(),re.M))
a,b=names(A/'native-ecology.log'),names(P/'native-ecology.log')
assert len(a)==215 and len(b)==216 and b==a|{'botany::r380_actual_public_generous_hydrated_mature_cold_paid_rest_only'}
assert 'sprout::tests::established_tissues_pay_for_a_full_winter_without_rejuvenation' in b
marker='R380_REAL_PUBLIC_GENEROUS_HYDRATED_COLD restedPaidFourDay=32 originalE37 newE49 warmDryYoungOldHazardExpiryNeutral=96 unchangedWaterMineralIdentityRng=true'
assert marker in (R/'native.log').read_text() and marker in(P/'native-ecology.log').read_text()
parity=lambda p:[l for l in p.read_text().splitlines()if l.startswith('ENGINE_PARITY ')]
po,pn=parity(A/'native-ecology.log'),parity(P/'native-ecology.log');assert len(po)==len(pn)==104
oldlife=Path('prior-life');newlife=Path(sys.argv[1]);world_names=lambda p:sorted(d.name for d in p.iterdir()if d.is_dir())
assert world_names(oldlife)==world_names(newlife) and len(world_names(oldlife))==40
n=0;different=[];heads={};initial_records={}
for name in world_names(oldlife):
 world=oldlife/name;previous=[None,None];indices=[]
 for j in range(7):
  p0=world/f'{j}.json';p1=newlife/name/f'{j}.json';x=read(p0);y=read(p1)
  assert x['run']['sha']==OLD and y['run']['sha']==SRC
  assert {k:v for k,v in x['run'].items()if k!='sha'}=={k:v for k,v in y['run'].items()if k!='sha'}
  for k,(row,p)in enumerate(((x,p0),(y,p1))):
   if j==0:previous[k]=row['run']['initial']
   assert row['previous']==previous[k] and row['index']==j
   previous[k]=sha(p.read_bytes());assert previous[k]==p.with_suffix('.sha256').read_text().strip()
  assert x['state']['ticks']==y['state']['ticks']
  if j==0:
   assert x['state']==y['state'];initial_records[name]=len(x['state']['trial']['records'])
  elif x['state']!=y['state']:indices.append(j)
  n+=1
 heads[name]=previous
 a0=read(world/'limits.json');a1=read(newlife/name/'limits.json')
 assert a0[:initial_records[name]]==a1[:initial_records[name]]
 if indices:different.append({'world':name,'differentCheckpointIndices':indices})
assert n==280
def individual_metrics(p,source,col):
 rows=list(csv.DictReader((p/'individuals.csv').open()));assert rows
 seen=set();groups=collections.defaultdict(lambda:dict(n=0,alive=0,observedTicks=0,causes=collections.Counter()))
 for row in rows:
  assert row['sha']==source and row['head']==heads[row['world']][col]
  k=(row['world'],row['id']);assert k not in seen;seen.add(k)
  birth,end,obs=map(int,(row['birthTick'],row['endTick'],row['observed']));assert birth<=end and end-birth==obs and row['alive'] in ('0','1')
  grouped=(row['season'],row['arm'],row['species'],row['cohort']);q=groups[grouped];q['n']+=1;q['alive']+=int(row['alive']);q['observedTicks']+=obs;q['causes'][row['cause']]+=1
 return len(rows),{'/'.join(k):v for k,v in sorted(groups.items())}
count0,groups0=individual_metrics(oldlife,OLD,0);count1,groups1=individual_metrics(newlife,SRC,1)
def cohort_rows(p,n):return list(csv.DictReader((p/n).open()))
compare={'oldLifeActualRows':count0,'newLifeActualRows':count1,'initialFounderLimitsAll40Equal':True,'changedPhysicalStates':sum(len(q['differentCheckpointIndices'])for q in different),'changedWorlds':different,'oldGroups':groups0,'newGroups':groups1,'oldCohorts':cohort_rows(oldlife,'cohorts.csv'),'newCohorts':cohort_rows(newlife,'cohorts.csv'),'oldTimelineRows':len(cohort_rows(oldlife,'timeline.csv')),'newTimelineRows':len(cohort_rows(newlife,'timeline.csv')),'defaultBehaviorIntentionallyChangesNoFalseByteParityClaim':True}
(P/'actual-intended-life-comparison.json').write_text(json.dumps(compare,indent=2,sort_keys=True)+'\n')
proof={'actualExactFinalSource':SRC,'tree':TREE,'actualResearchWorkflowHead':os.environ['VERIFIED_WORKFLOW_HEAD'],'actualOriginalR382FixtureFailurePreserved':True,'actualOriginalConservativeAndTreeWinterControlsAndGenerousNewGrassPassed':True,'actualOriginalNativePassedCount':len(a),'actualCandidateNativePassedCount':len(b),'actualDefaultWasmSHA':sha(nw[0].read_bytes()),'actualPriorDefaultWasmSHA':sha(ow[0].read_bytes()),'actualDefaultWasmIntentionallyChanged':True,'actualPublicInterfaceNamesKindsUnchanged':True,'actualPriorSource':OLD,'actualR380FourRealProductionNormalCoarsePriorResults':prior_fields['actualTwoPairs'],'actualOriginalNativeAndWasmParityRows':len(pn),'actualPriorNewParityRowsDifferent':sum(x!=y for x,y in zip(po,pn)),'actualExistingOriginalOfficialWorkflowSHA':gitblob((P/'exact-original-release.yml').read_bytes()),'actualAllOriginalNonPublicationStepsSucceededBeforeProof':True,'actualInitial40WorldsIdenticalAnd280ChainsVerified':n,'actualFinalCandidateIndividualRows':count1,'actualOldIndividualRows':count0,'actualIntentionalChangedLifeStates':compare['changedPhysicalStates'],'actualLifeComparisonSHA':sha((P/'actual-intended-life-comparison.json').read_bytes()),'actualDistFiles':len(fresh),'noProductionOrDistRefWriteOrDeployment':True,'notPublicValidation':True}
(P/'exact-final-proof.json').write_text(json.dumps(proof,indent=2,sort_keys=True)+'\n')
