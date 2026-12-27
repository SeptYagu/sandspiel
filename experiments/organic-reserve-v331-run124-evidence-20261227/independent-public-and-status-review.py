#!/usr/bin/env python3
"""Separate actual artifact diagnosis; never marks failing qualification pass."""
from pathlib import Path
import collections,hashlib,json,sys,re
D=Path(sys.argv[1]);A=D/'archive'
sha=lambda b:hashlib.sha256(b).hexdigest()
arms={}
for name in ('off','root','second'):
 p=D/name;seal=(p/'evidence.sha256').read_text().splitlines()
 for l in seal:
  h,k=l.split(None,1);assert sha((p/k.removeprefix('./')) .read_bytes())==h
 st=dict(x.split('=',1)for x in (p/'status.txt').read_text().splitlines())
 assert st['wasm-pack']=='0'and st['public-native-wasm']=='0'
 source=(p/'provenance.txt').read_text()
 assert 'candidateTree=4b880c6688b60e2bc7978a9e19c02879269ebaaa' in source
 native=(p/'native-suite.log').read_text()
 assert 'test botany::root_organic_mineral::public_paid_root_tick::actual_public_paid_root_native_wasm_review ... ok' in native
 actual=[json.loads(l)for l in (p/'actual-public-wasm.ndjson').read_text().splitlines()]
 nd={(r['case'],r['seed']):r for r in actual};assert len(actual)==len(nd)==144
 nat=[json.loads(l.split('ACTUAL_PUBLIC_ROOT ',1)[1])for l in native.splitlines() if 'ACTUAL_PUBLIC_ROOT 'in l]
 assert {(r['case'],r['seed']):r for r in nat}==nd
 assert (p/'public-native-wasm.log').read_bytes()==(p/'actual-public-wasm.ndjson').read_bytes()
 hist=json.loads((A/f'historical-{name}.json').read_text());assert hist['actualWasmSHA256']==sha((p/'actual.wasm').read_bytes())
 arms[name]=(nd,dict(status=st,actualWasmSHA256=hist['actualWasmSHA256'],publicActualCases=len(nd),publicNativeWasmSnapshots=4*len(nd),
    actualOldRootControls=[l for l in native.splitlines()if l.startswith('ORGANIC_ROOT_COMPLETE')],actualSecondControls=[l for l in native.splitlines()if l.startswith('ACTUAL_SECOND_RESERVE_COMPLETE')],
    actualNativeResult=[l.strip()for l in native.splitlines()if l.startswith('test result:')],
    actualOpenNativeAvailable=hist['actualAvailableNativeSamples'],actualOpenNativeMatched=hist['actualMatchedNativeSamples'],actualMissingNativeSamples=hist['actualMissingNative'],
    actualOldPhysicalTerminalPinsMatched=[r['oldEndMatch']for r in hist['actual']],actualOldLedgerPinsMatched=[r['oldLedgerMatch']for r in hist['actual']],
    actualOldResourcePinsMatched=[r['allOldResourcePinsMatch']for r in hist['actual']],
    actualPriorPrefixPinsMatched=[r['oldPrefixMatch']for r in hist['actual']],actualPublicBrushUndo=[r['brush']for r in hist['actual']]))
off,o=arms['off'];root,r=arms['root'];second,s=arms['second'];assert all(v=='0'for v in o['status'].values())
assert o['actualWasmSHA256']=='87c818e03d87c709eb87b3eeb3b474c7579de770cd76b3e88d8b4858f950744d'
for x in (r,s):
 assert x['status']['native-replay']=='101'and x['status']['native-suite']=='101'and x['status']['historical-replay']=='1'and x['status']['paired-replay']=='1'
 counts=collections.Counter();by=collections.defaultdict(collections.Counter)
def n(x):return x['root'][2]//16
def donor(x):return x['donor'][1]//16 if x['donor'][0]==23 else None
rows=[]
for k,a in sorted(off.items()):
 b=root[k];c=second[k];assert a['snaps'][0]==b['snaps'][0]==c['snaps'][0] and a['stock']==b['stock']==c['stock']
 for x,y,z in zip(a['snaps'],b['snaps'],c['snaps']):
  assert x['tick']==y['tick']==z['tick'] and x['stats'][25:27]==y['stats'][25:27]==z['stats'][25:27]==a['stock']
 root_paid=[x['tick']for x,y in zip(a['snaps'][1:],b['snaps'][1:]) if x['root'][0]==y['root'][0]==11 and n(y)==n(x)+1 and donor(x)is not None and donor(y)==donor(x)-1]
 second_paid=[y['tick']for y,z in zip(b['snaps'][1:],c['snaps'][1:]) if y['root'][0]==z['root'][0]==11 and n(z)==n(y)+1 and donor(y)is not None and donor(z)==donor(y)-1]
 er=a==b;es=b==c
 counts['actualRootPayPhysicalPairs']+=bool(root_paid);counts['actualSecondPayPhysicalPairs']+=bool(second_paid);counts['rootStockPhysicalEqual']+=er;counts['rootSecondPhysicalEqual']+=es
 by[k[0]]['rootPayment']+=bool(root_paid);by[k[0]]['secondPayment']+=bool(second_paid);by[k[0]]['rootSecondExact']+=es
 rows.append(dict(case=k[0],seed=k[1],actualRootPaymentTicks=root_paid,actualSecondPaymentTicks=second_paid,rootStockExact=er,rootSecondExact=es))
assert by[1]['rootPayment']>0 and by[0]['secondPayment']>0 and by[2]['secondPayment']>0 and by[3]['rootSecondExact']==16
cp=json.loads((A/'actual-standalone-native-pairs.json').read_text())
assert cp['actualSecondPayments']==224 and cp['exactUnchangedPairs']==352 and cp['actualFiniteBranchComparison']['oldTrueSeed']==448 and cp['actualFiniteBranchComparison']['newTrueSeed']==504
print(json.dumps(dict(scope='actual #124 separate independent physical and available historical native diagnostic; original root/second/compare jobs FAILED and remain failed; no release',actualQualificationOverallPassed=False,actualDefaultQualificationArmPassed=True,actualOriginalCompareFailed=True,actualPublicChecksHaveNativeWasmParity=True,
 arms={k:v[1]for k,v in arms.items()},actualThreeArmsPublicCases=len(rows),actualPublicCounts=dict(counts),actualPublicByCase={k:dict(v)for k,v in by.items()},actualPublicCaseComparisons=rows,
 actualPairedNativeControls={k:v for k,v in cp.items()if k!='comparisons'},historicFixedClosedGateFailedBoth=True),indent=2))
