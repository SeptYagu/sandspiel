"""Optional source evidence is independent of new quarter ecological research."""
from pathlib import Path
import json,hashlib,os,subprocess
P=Path('proof-option-summary');SRC='16654dfd8c15b3325cb6ade18f3d31e8762a1f9e';TREE='dc860cd6e35aa64733730fbd814d9958dc8fff9b';BASE='82b170359b06913163294f7b6c2c92345f01be41';R299='b9deb65e30afc3c82445b08211e0d24ac56e698c';WF=os.environ['GITHUB_SHA']
sha=lambda b:hashlib.sha256(b).hexdigest()
read=lambda p:json.loads(p.read_bytes())
prior_lock={'prior-off': {'Cargo.lock': 'd9da96469540b2ca4a8849c567ef226e497addfd6c091976cdddef195b525dff', 'actual.wasm': '02d321be47f91d7e54455549d593ada0c0bd9129f63c32e13dc1dd8848a636c6', 'Cargo.toml': '45212d0aeb4e2a9d8cd96aafec12efcb278a92e0a3588841e319dd0433b8b360', 'botany.rs': 'c0ceecd1c376076b0a73097385d59ae375c0ce4e8b2a250e6a23e16379e50524', 'default-native-review.log': '9361848972e65fc88de066760f642ac8fe7f3da1c4735760c9f1a91910e0aace', 'evidence.sha256': 'b3ea38d8556430b61534c7e2d918e82bece10ffbc7b526c852b59f8fbb6f7b6f', 'lib.rs': '9a405421260e8bfc673926684b5c6421053539d53511a18bd7e3e9aa3fb561a9', 'lifetime.rs': '8333931dac6eee0675e9611243ae98695f301de1d4615b56075fff48ca3478b3', 'native-full.log': 'b2378085349683e58b84b69b3b81894de75d5a84d465b12a81a4426f40a63ebb', 'native-parity.txt': 'd44dc5373932bab5be573d0f73376a141e329d583dcd4e029f0045b9c97ff96e', 'native-replay.log': 'd56888df35a5a1a24b227f130c995bb74ec57e28f4c75b4aeb4759d244797f02', 'native-wasm-replay.log': 'd2e10462addeec0131cf1669f8aa945be0607492067511c939d8c052b7345369', 'rustc.txt': '4df38f0787bb5f9394510b32099dc8eb20b95c34ba517335aca0a1e9afd65eaf', 'source': 'a57f44080ca6dec438c4834b1d4ed93d598be7eb125de7350d8351d616dcbeb1', 'wasm-build.log': 'd1c0aa7d62c79e23c22d7f0639029aa571517d73d72e02e598bf459d763522f3', 'wasm-fixture.json': 'a0c5a22d33b7ef47381745bf2202c3965c2f9b16048bdfb78af2a21cea0a7ab7', 'wasm-fixture.log': 'cffc8324255655da64797de2b751f70ab66172b823630be10bfeadbe38bee566', 'wasm-pack.txt': '8477f24584e9108ce87277c6fdba93877ab0579664ee7a857774c3002b2138d0'}, 'measured-build': {'Cargo.lock': 'd9da96469540b2ca4a8849c567ef226e497addfd6c091976cdddef195b525dff', 'allowed.txt': 'da83cd59fdf71fd7d616f29c4a2eac0526edf16a135f408c29d69708352e824c', 'actual_old_crown_seed_moves_only_into_fertile_chute_and_true_new_seed_is_paid.log': '6633e43091242f1828f8b7825cb1d52eb0286232297f9eafc04ef6bb60d68be3', 'binary.sha256': '94eec64deff12ca80a17cbd3b1c7237a9926d3ac9d845775cb17be5b16703070', 'build.log': '1ba7d84996f13bc89ffd5f738adf6747b7999dae5a6fd87002622b0f9fa04d38', 'build.messages.jsonl': '4f778047fd2311d816044d345dcf5f8c55fba5a96d01ff6c0e1bc256f986424c', 'evidence.sha256': 'fc8338a51b034cba7179092d0aa073411fb01c26ee4231585fb95d4e975b35e6', 'exact-product-Cargo.toml': 'aa9f8a2c37906183c82dbfd5518f63d3258c2f8b0ff3f5301b54038a972eeed9', 'exact-product-botany.rs': '1bc678a60c9442b5eb8fe5bde6953c039bb10c7cea828cacadbf2a8f57457c2b', 'exact-product-lib.rs': '9a405421260e8bfc673926684b5c6421053539d53511a18bd7e3e9aa3fb561a9', 'exact-product-lifetime.rs': '8333931dac6eee0675e9611243ae98695f301de1d4615b56075fff48ca3478b3', 'native-field-observer.rs': '5ffc2bea4c903ce835621a47faf1aa0478c899efdced067a8c7befb577595f61', 'native-full.log': 'f7cefc2cd1c112b9d1b01306073a5e1830777146d150f334e96db05fc2fe4770', 'sandtable-native': '08906ae365d541e90704b124a2a3e190780f739ead56a48294cc9bc4699f1582', 'rustc.txt': '4df38f0787bb5f9394510b32099dc8eb20b95c34ba517335aca0a1e9afd65eaf', 'source': '5a375d4d45afc6448c9830434fd51c24af640c66e2903ff580a1c5d1c5c55a89', 'spent_litter_seat_declines_existing_sparse_bed_claims.log': '5f8a3e3b7f66e00eb8a24592dce83509478d33e701e39ce774e399148663e6cd', 'test-only-observer.diff': '83cfb9a9973a89c586ee24fb316847a4461a9df605ce5d4d589498bac3599303', 'visible_paid_germination_keeps_material_age_and_firm_ground.log': '274d985efabadbaab4ad491547bafd8f45290945b8a3ea98bca52731bca18a92'}, 'measured-summary': {'summary.json': '0a7f6800103e507dc4cade58e95e40dd889def6e02ce924db939b9dcfdc5d7e6'}}
def allfiles(d):return {f.relative_to(d).as_posix():sha(f.read_bytes())for f in d.rglob('*')if f.is_file()}
def seal(d):
 m=allfiles(d);manifest={n:h for h,n in(l.split('  ./',1)for l in(d/'evidence.sha256').read_text().splitlines())}
 assert {k:v for k,v in m.items()if k!='evidence.sha256'}==manifest
 return m
for k,l in prior_lock.items():assert allfiles(Path(k))==l
old=Path('prior-off');older=Path('measured-build');actual=read(Path('measured-summary/summary.json'))
assert (old/'source').read_text().splitlines()[1:]==[BASE,'6e8e3588749480c4686ba99f6516722fb73e7f85','8956b80ef63b25a28d56d2c345ff95e5d166c5b1','off']
assert (older/'source').read_text().splitlines()[0]==R299 and '195 passed; 0 failed;'in (older/'native-full.log').read_text()
assert actual['source']==R299 and actual['actualNewFields']==6 and actual['noDeployment'] and actual['noNewHistoricalRuns']
n={}
for mode in ['off','on']:
 d=Path('new-option/r300-optional-mode-'+mode);n[mode]=seal(d);assert(d/'source').read_text().splitlines()==[WF,SRC,TREE,BASE,mode]
 assert (d/'Cargo.lock').read_bytes()==(older/'Cargo.lock').read_bytes()
 assert 'test result: ok. 1 passed; 0 failed' in (d/'native-targeted.log').read_text()
 assert len((d/'native-parity.txt').read_text().splitlines())==104 and 'Reviewed native checkpoints match'in(d/'default-native-review.log').read_text()
 assert f'test result: ok. {193 if mode=="off" else 194} passed; 0 failed;'in(d/'native-full.log').read_text()
 if mode=='on':
  assert 'test result: ok. 1 passed; 0 failed'in(d/'native-claims.log').read_text() and 'test result: ok.'in(d/'combined-native.log').read_text()
 assert all((d/x).read_bytes()==(Path('new-option/r300-optional-mode-off')/x).read_bytes()for x in ['botany.rs','Cargo.toml','lifetime.rs','lib.rs','Cargo.lock'])
 def fn(s):
  a=s.index('// A visible germination has already paid');b=s.index('\npub fn step_cell(',a);return s[a:b]
 # Exactly the actual R299 active physical rule, with only feature label projected.
 assert fn((d/'botany.rs').read_text()).replace('firm-visible-root-seat-hydrated','firm-visible-root-seat')==fn((older/'exact-product-botany.rs').read_text())
 assert (d/'lifetime.rs').read_bytes()==(older/'exact-product-lifetime.rs').read_bytes() and (d/'lib.rs').read_bytes()==(older/'exact-product-lib.rs').read_bytes()
 oldtoml=(old/'Cargo.toml').read_text();newtoml=(d/'Cargo.toml').read_text()
 assert newtoml.replace("# Explicit opt-in for a hydrated visible seed's own paid firm Soil root seat.\n# Existing defaults and germination payments remain unchanged.\nfirm-visible-root-seat-hydrated = []\n",'')==oldtoml
off=Path('new-option/r300-optional-mode-off');on=Path('new-option/r300-optional-mode-on')
assert (off/'native-parity.txt').read_bytes()==(old/'native-parity.txt').read_bytes()
subprocess.run(['node',str(Path(__file__).with_name('optional-fixture.cjs')),str(old/'actual.wasm'),'prior-off',str(P/'prior-off-witness.json')],check=True)
a=read(P/'prior-off-witness.json');b=read(off/'wasm-fixture.json');c=read(on/'wasm-fixture.json')
assert a['results']==b['results'] and a['imports']==b['imports']==c['imports'] and a['exports']==b['exports']==c['exports']
changes=[]
for x,y in zip(b['results'],c['results']):
 assert x['kind']==y['kind'] and x['initial']==x['end']==y['initial']==y['end'] and x['obs']==y['obs']==1
 if x!=y:
  assert x['kind']in ('wet','hydrated') and not x['moved'] and y['moved']
  assert y['source']==x['bed'] and y['bed']==x['source'] and y['sourceStamp']==x['bedStamp'] and y['bedStamp']==x['sourceStamp']
  changes.append(x['kind'])
assert changes==['wet','hydrated']
(P/'summary.json').write_text(json.dumps({'source':SRC,'tree':TREE,'workflowHead':WF,'actualOriginalR299Source':R299,'actualOriginalR299Run':51729749313,'actualPriorFields':6,'exactActiveR299SourceProjection':True,'actualDefault104NativeAndEightWasmStatesEqualPrior':True,'newOnNativeWasmReplayPassed':True,'actualNewPhysicalCases':changes,'actualNegativeCases':6,'defaultOffAndOldOptionsPreserved':True,'exactABIUnchanged':True,'noNewEcologicalClaim':True,'noDeployment':True,'newMemberManifest':n,'originalR299Actual':actual},indent=2,sort_keys=True)+'\n')
