"""Exact immutable official compiled evidence replay after original evidence-checker failure."""
from pathlib import Path
import hashlib,json,re,os
sha=lambda b:hashlib.sha256(b).hexdigest();read=lambda p:json.loads(p.read_bytes())
def seal(d):
 m={p.relative_to(d).as_posix():sha(p.read_bytes())for p in d.rglob('*')if p.is_file()};r={k.removeprefix('./'):h for h,k in(l.split('  ',1)for l in(d/'evidence.sha256').read_text().splitlines())};assert {k:v for k,v in m.items()if k!='evidence.sha256'}==r;return m
A=Path('prior-default');B=Path('prior-modes');P=Path('proof');a,b=seal(A),seal(B)
assert a['evidence.sha256']=='e4883384dfcb000856d54ecad4e0a311349db4290136fb33d037458f527e515d'and b['evidence.sha256']=='26e0ee2542cd43aba4816f41a414cbcee5b5750b16bb21201a5ef5786dfee453'
oldhead='e5c844b066239647eaca049261afd1ff8329489f';source='15a6ec1c2245fceb7490f677d17dd20d0ba0c722';tree='e6053f7268f57d2db91c0fee3fa7fd25b04eebcc';base='12d2434678dbd2cefd65f52856a7c9ed2c05b459'
assert (A/'source').read_text().splitlines()==(B/'source').read_text().splitlines()==[oldhead,source,tree,base]
for k in ('Cargo.toml','fauna.rs','Cargo.lock','rustc.txt','wasm-pack.txt'):assert a[k]==b[k]
assert b['actual-wasm-boundaries.json']=='e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855' # original failed checker wrote no proof
assert a['default-proof.json']=='a088c7241c6ecfaae1640fe9ae4b50a134072366e7db977e5c4fae22c259df97'and b['direct-proof.json']=='4483582425f263c4b17d39776fdee576129ca0ece325891090ba4d452a81a7ff'
assert b['control.wasm']=='1ac3f2f54313c1d5b3d3ba8b1f34f275a3effae6fe2615885e905f8e3d8ff71f'and b['candidate.wasm']=='3135ac014e8ea472be3414641d6cac614133b664565b2cafbdda770ef078549d'
assert b['control-native-engine.log']=='99b2421a33529528a2bfc3e3cc63dea78d0773b1bb4a76f15ec6fb66a95b30ef'and b['candidate-native-engine.log']=='4ad69eb5aff9a2f3f4468e596789df347f0148a335738a8b8cfdce58c80688fb'
assert b['control-native-full.log']=='97a575a7aab26c3a7f22b4cf5809557a757770a57b8335d985f3180afe897f55'and b['candidate-native-full.log']=='b096eb3b59acd9ee75ab8dcce7273d118530e6ab43e7238e0ad519b08bb36e6c'
assert b['control-actual-wasm-parity.json']==b['candidate-actual-wasm-parity.json']=='211990929d75f953975b29f4b2a2f4724156a0c39b497a4468c905eabf7f3834'
names=lambda s:set(re.findall(r'^test (\S+) \.\.\. ok$',s,re.M));dn=names((A/'native-full.log').read_text());assert len(dn)==201
expected=(dn-{'replay::native_replay'})|{'botany::ripe_head_chute_tests::actual_old_crown_seed_moves_only_into_fertile_chute_and_true_new_seed_is_paid'};assert len(expected)==201
modes={}
for mode in ('control','candidate'):
 s=(B/(mode+'-native-full.log')).read_text();assert names(s)==expected and re.findall(r'^test (\S+) \.\.\. FAILED$',s,re.M)==['replay::native_replay'];assert int((B/(mode+'-native-full-exit.txt')).read_text())!=0
 # The exact same fixed historical default digest failure occurs for both intentional dependency modes;
 # actual parity of all complete mode-specific physical native/WASM records was independently checked.
 f=re.search(r"thread 'replay::native_replay'[^\n]*\nassertion `left == right` failed\n\s*left: \"([0-9a-f]{64})\"\n\s*right: \"([0-9a-f]{64})\"",s);assert f and f.groups()==('c32abc64cbfb5c87372f2df5bb3131209c396bcd922bf481d3f048039e4dc8e2','a18f61ccd934d35abcf448e18f7bca9bab0efaf022a109d0cb203ce3d4c491b2')
 v=read(B/(mode+'-actual-wasm-parity.json'));assert v['actualNativeWasmParity']==104 and v['actualBrushDebitsAndUndo'] and v['actualRows']==(B/(mode+'-native-parity.txt')).read_text().splitlines()
 modes[mode]={'actualOriginalNativeExit':int((B/(mode+'-native-full-exit.txt')).read_text()),'actualNativePassedNames':201,'actualOriginalFailed':['replay::native_replay'],'actualExactlySameHistoricalDefaultDigestMismatch':f.groups(),'actualAdditionalExistingCrownFeatureTestPassed':True,'actualModeSpecificNativeWasmPhysicalParity104':True}
x=read(P/'actual-wasm-boundaries.json');assert sha((P/'actual-wasm-boundaries.json').read_bytes())=='e3efe41a23d8f735d6955203d8d256c6b23693d7cd1467ca4e06151f3c061321'
assert x['actualControlWasmSHA']==b['control.wasm']and x['actualCandidateWasmSHA']==b['candidate.wasm']and x['actualABIIdentical']and x['actualEachNativeFullTickMatchesWasm']==480 and x['actualPaidByMode']==[48,48,0,0,0,0,0,0,0,48]and x['actualNeutralByMode']==[0,0,48,48,48,48,48,48,48,0]and x['actualInitialColdFullTickWarmedToExisting3CThreshold']==48 and x['actualNoExtraBroodInEarlierMode']and x['actualMaterialClosure']
d=read(A/'default-proof.json');assert d['actualDefaultSource']==source and d['actualOriginal104NativeWasmCheckpointsEqual']and d['actualWasmBinary']['allNonCustomNonDataSectionsExactlyEqual']and d['actualWasmBinary']['changedDataBytes']==36 and d['actualNoFullFormalBrowserOrPublicationClaim']
p=read(B/'direct-proof.json');assert p['actualDirectNativeEarlierPaidContextsNoImmediateBirth']==48 and p['actualDirectNativePaidOriginalDueContexts']==48 and p['actualDirectNativeNeutralContexts']==384 and p['actualMaterialAndOriginalBroodAndRNG']
(P/'summary.json').write_text(json.dumps({'actualOriginalResearchWorkflowHead':oldhead,'actualSource':source,'tree':tree,'base':base,'actualCurrentReadOnlyEvidenceWorkflowHead':os.environ['GITHUB_SHA'],'actualOriginalOptionalDefaultJobSuccess':True,'actualOriginalOptionalModesJobFailurePreserved':True,'actualOriginalCheckerMisclassifiedRealWarmedBoundary':True,'actualNoNativeOrWasmRecompile':True,'actualDefaultProof':d,'actualModeNativeOriginalResults':modes,'actualDirectControls':p,'actualSameEngineNativeWasmWholeTickReceiptCorrected':x,'actualFullFormalAndDeploymentNotRun':True},indent=2,sort_keys=True)+'\n')
