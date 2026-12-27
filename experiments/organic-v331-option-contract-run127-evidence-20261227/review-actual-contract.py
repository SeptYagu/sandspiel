#!/usr/bin/env python3
"""Independent actual #127 raw native/old measured WASM review; no new native/WASM runs."""
from pathlib import Path
import json,hashlib,re,sys
R,A,Q=map(Path,sys.argv[1:4])
sha=lambda b:hashlib.sha256(b).hexdigest()
git=lambda b:hashlib.sha1(('blob '+str(len(b))+'\0').encode()+b).hexdigest()
def logs(p):return p.read_text().splitlines()
def pairs(lines,prefix):
 x=[json.loads(l[len(prefix):])for l in lines if l.startswith(prefix)];a={(r['case'],r['seed']):r for r in x};assert len(a)==len(x);return a
def receipt(b):return dict(bytes=len(b),sha256=sha(b),git=git(b))
arms={};second={}
for n in ('off','root','second','soil-legacy'):
 d=R/n
 seals=dict((l[68:],l[:64])for l in logs(d/'evidence.sha256'))
 assert set(seals)|{'evidence.sha256'}=={p.relative_to(d).as_posix()for p in d.rglob('*')if p.is_file()}
 assert all(sha((d/k).read_bytes())==v for k,v in seals.items())
 assert (d/'exact-test-contract.patch').read_bytes()==(Q/'option-contract.patch').read_bytes()
 assert (d/'exact-measured-pins.json').read_bytes()==(Q/'source/tests/organic-root-replay-pins.json').read_bytes()
 prov=dict(line.split('=',1)for line in logs(d/'provenance.txt')if '='in line)
 assert prov['researchHead']=='a90f4ac95e2c7e7a5a9b1454a14bc96a8a905fde'
 assert prov['qualifiedTestCandidateTree']=='9d7e4ef89431763f7522146fb5e951cd2976c887'
 assert prov['noPublication']=='true' and prov['noNewWasmCompiled']=='true'
 st=dict(l.split('=',1)for l in logs(d/'status.txt'))
 if n=='soil-legacy':
  assert st=={'actual-original-soil-native-history':'0'}
  lines=logs(d/'actual-original-soil-native-history.log')
  assert any(l.startswith('test result: ok. 1 passed; 0 failed;')for l in lines)
  actual=[l.split()for l in lines if l.startswith('ENGINE_PARITY ')]
  assert [(int(l[1]),int(l[2]))for l in actual]==[(w,t)for w,steps in ((93,512),(300,160),(450,160))for t in range(8,steps+1,8)]
  expected={93:('0485215831b839ef8c22bd77bde859c2da16f3cd853d0d60317a47210bc7e39a','c86d98cbb5b72f567e8ef3929c900efcb0fd7bbd9ce59286040a601993fef90f'),300:('faa9ee24ad858e6df58c79099865636cfaade7cc51ccf72c818428b452cff7fb','fb6b6333f87485bc54f4e91a35fa3010b8ac16880a7c6fd7254a25d93007900e'),450:('e6e8239e3e03acfa5f486fba9dfe5653ecb90b5cacbd091b72b244dda0ed143c','b9c4b4a613186f170187839aa53a607d403d1a99fb6eeebc532b758d582077b5')}
  finals=[x[1:]for x in actual if (int(x[1]),int(x[2]))in ((93,512),(300,160),(450,160))]
  assert all(tuple(x[2:4])==expected[int(x[0])]for x in finals)
  arms[n]=dict(actualOriginalNativeSoilTestPass=True,actualOriginalSoilNativeSamples=len(actual),actualOldFinals=finals,actualStatus=st,scope='original single Soil native history only; no combined Soil+Organic or soil JS claim');continue
 assert len(st)==7 and all(st[k]=='0'for k in ('actual-native-suite','actual-104-native-history-identical','actual-native-history-selector','actual-full-wasm-new-native-contract'))
 for b in ('off','root','second','unknown'):
  if n==b:continue
  assert st[f'negative-{n}-as-{b}']=='1'
  assert ('unknown explicit Organic replay contract'if b=='unknown' else 'review ecology change for')in (d/f'negative-{n}-as-{b}.log').read_text()
 assert (d/'actual-new-native-lines.log').read_bytes()==(Q/'local-actual'/n/'actual-native-original-lines.log').read_bytes()
 assert (d/'prior-real-wasm.json').read_bytes()==(Q/f'{n}-prior-actual-wasm.json').read_bytes()
 lines=logs(d/'actual-native-suite.log');old=logs(A/n/'native-suite.log')
 actualNative=[l for l in lines if l.startswith('ENGINE_PARITY ')]
 assert len(actualNative)==104 and '\n'.join(actualNative)+'\n'==(d/'actual-new-native-lines.log').read_text()
 controls={}
 for prefix,size in [('ORGANIC_ROOT_ACTUAL ',1024),('ACTUAL_SECOND_RESERVE_CONTROL ',0 if n=='off' else 576),('ACTUAL_PUBLIC_ROOT ',144)]:
  a=pairs(lines,prefix);b=pairs(old,prefix);assert len(a)==size and a==b;controls[prefix.strip()]=len(a)
  if prefix=='ACTUAL_PUBLIC_ROOT ':
   c={((r:=json.loads(l))['case'],r['seed']):r for l in logs(A/n/'actual-public-wasm.ndjson')}
   assert a==c and sum(len(r['snaps'])for r in a.values())==576
  elif prefix=='ORGANIC_ROOT_ACTUAL ':
   root_paid=sum(r['receiptPaid']for r in a.values());true_from_paid=sum(len(r['directTrueSeedIds'])for r in a.values()if r['receiptPaid'])
   assert (root_paid,true_from_paid)=={'off':(0,0),'root':(384,66),'second':(512,88)}[n]
  elif n!='off':
   second[n]=a
 actual_result=[l for l in lines if l.startswith('test result:')]
 assert len(actual_result)==1 and actual_result[0].startswith(f'test result: ok. {222 if n=="off" else 223} passed; 0 failed; 21 ignored;')
 full=(d/'actual-full-wasm-new-native-contract.log').read_text()
 for x in ('93 79 matched reviewed dispatch and resource ledger at 64 checkpoints','300 300 matched reviewed dispatch and resource ledger at 20 checkpoints','450 450 matched reviewed dispatch and resource ledger at 20 checkpoints'):assert 'WASM_REPLAY '+x in full
 assert full.count('WASM_SAPLING')==4 and 'WASM_HABITAT dark and shallow emergence, mixed pore passage, undo and resources matched'in full
 assert (d/'actual-native-history-selector.log').read_text()=='Reviewed native checkpoints match\n'
 assert [l for l in lines if l.startswith('ORGANIC_OPTION_HISTORY')]==([]if n=='off'else[f'ORGANIC_OPTION_HISTORY {n} actual measured contract passed'])
 arms[n]=dict(actualNativeResult=actual_result[0],actualNewNativeSampleCount=104,actualNewNativeLineReceipt=receipt((d/'actual-new-native-lines.log').read_bytes()),actualNewNativeFullWasmMatches=104,actualPublicControlSnapshotsMatchPriorActualWasm=576,actualRootPaid=root_paid,actualTrueSeedFromPayingRootFixtures=true_from_paid,allNewControlsExactPrior=controls,wrongModesRejected=3,actualStatus=st,actualPriorCompiledWasm=json.loads((d/'prior-real-wasm.json').read_text()))
old=second['root'];new=second['second'];assert set(old)==set(new)
paid=0;first=0;g=0;l=0;eq=0;oldseed=0;newseed=0
for key,x in old.items():
 y=new[key];a=len(x['trueDirectSeedIds']);b=len(y['trueDirectSeedIds']);g+=b>a;l+=b<a;eq+=b==a;newseed+=b;oldseed+=a
 for r in x['receipts']:assert r['rootMineralBefore']==0;first+=1
 for r in y['receipts']:
  assert r['donorMineralBefore']==r['donorMineralAfter']+1 and r['rootMineralAfter']==r['rootMineralBefore']+1
  paid+=r['rootMineralBefore']==1
assert (paid,first,g,l,eq,oldseed,newseed)==(224,32,56,0,520,448,504)
print(json.dumps(dict(scope='actual #127 all modes new native complete explicit contract; full WASM prior exact compiled runtime and actual new native; no formal whole-release eligibility or reinterpretation of #124 original fixed failure',actualAllFourNativeAndExistingModeTestsPass=True,actualThreeNewNativeSuites=3,actual312NewNativeWasmReplay=True,actualOldSoilNative104=True,actualNineRejectWrongMode=True,actual3072NewRootControlRecordsMatchOld=True,actual1152NewSecondControlRecordsMatchOld=True,actual1728NewNativePublicSnapshotsMatchPriorActualWasm=True,actualSecondReservePaid=paid,actualOrdinaryOldFirstPaid=first,actualPairedTrueSeeds=dict(root=oldseed,second=newseed,gainedCases=g,lostCases=l,equalCases=eq),arms=arms),indent=2))
