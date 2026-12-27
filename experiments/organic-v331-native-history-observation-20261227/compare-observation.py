#!/usr/bin/env python3
"""Check actual new research observer, not historic qualification replacement."""
from pathlib import Path
import json,sys,re,hashlib
P=Path(sys.argv[1]);log=Path(sys.argv[2]);arm=sys.argv[3]
id=json.loads((P/'prior-identity.json').read_text());assert id['arm']==arm
wasm=json.loads((P/'actual-wasm-history.json').read_text())
old=[s.split()for s in (P/'old-actual-native-open93.log').read_text().splitlines()]
lines=log.read_text().splitlines()
new=[('ENGINE_PARITY '+s.split('ENGINE_PARITY ',1)[1]).split()for s in lines if 'ENGINE_PARITY 'in s]
assert len(new)==40 and [(int(x[1]),int(x[2]))for x in new]==[(w,t)for w in (300,450)for t in range(8,161,8)]
assert len(old)==64
actual=[(int(x[1]),int(x[2]),x[3],x[4],int(x[5]),int(x[6]))for x in old+new]
expected=[(r['width'],r['step'],r['actualWasmState'],r['actualWasmLedger'],r['water'],r['minerals'])for q in wasm['actual']for r in q['actualRows']]
assert len(actual)==len(expected)==104
matched=[dict(width=x[0],tick=x[1],same=x==y,nativeSource='verifiedExistingRun124Native'if x[0]==93 else'actualNewNativeObserver',actualNative=x,priorActualWasm=y) for x,y in zip(actual,expected)]
# Compare against *observed actual* existing compiled WASM; do not assume parity.
# Store all rows before asserting actual equality below, so discrepancies remain visible.
modes={}
for line in lines:
 if 'ACTUAL_ORGANIC_HISTORY_MODE 'in line:
  x=json.loads(line.split('ACTUAL_ORGANIC_HISTORY_MODE ',1)[1]);k=(x['width'],x['mode']);assert k not in modes and x['arm']==arm
  assert len(x['actualRows'])==x['steps']//8
  modes[k]=x
assert set(modes)=={(w,m)for w in (93,300,450)for m in ('previous','current')}|{(93,'closed'),(300,'hydrated'),(450,'hydrated')}
assert any(f'ACTUAL_ORGANIC_HISTORY_COMPLETE arm={arm} newOpenSamples=40 otherModes=7 priorOpenSamplesNotRepeated=64'in s for s in lines)
# Existing official/default pins are deliberately recorded, not modified.
legacy={93:'210310db1b9cc023b6641eacfe7917d548e37e0649d5ace8373954743be0cfcd',300:'66b390040b855fca5729cf5f87b7fe9807d1b507c5cd8ac636e23972a4367549',450:'48b16a27d3e0148296f5c18ba7811a22d5ef01a2bf29822d412ee7e7054ef71a'}
prefix={93:'30c1af74637d82c1689691c105a4e4bccd11a23847654aee0f481318e1658cc9',300:'b139b3101371d761cbe8bdec5cc26299feba32d86debfdaa32b9cb0bef9b4d5e',450:'45ee4ce9051be875be31340accfb33ac5f9ff7632dc954eb8cf97acf18413001'}
meal={93:'1f6d689f97ff9117b2e10442d76e9da7e75944439ed41b716be960272598f2f9',300:'58ac92d38aa34967ba4d58bd2fe947a6f8815bc1915f233e9d9ee481e2a4780f',450:'e2017bbe1342eb22e4f0486130548603ac1c1a1535dc40e871d0d94ff4dbaf38'}
ledger={93:'d8b0e32e12942e229aa68d206ac9f8504f075c2eb31d9e4fcc6b4c16c2628e11',300:'fb6b6333f87485bc54f4e91a35fa3010b8ac16880a7c6fd7254a25d93007900e',450:'75a2d252a08770cfc013f10a3f16b3cebe55bb895967a3e2225a03e0ecac2f1c'}
def diff(a,b):return next((i for i,(x,y)in enumerate(zip(a,b))if x[0]!=y[0]),None)
report={}
for w in (93,300,450):
 prev=modes[w,'previous']['actualRows'];cur=modes[w,'current']['actualRows'];h=[[x[2],None,x[3]]for x in actual if x[0]==w]
 if w!=93:
  observed=modes[w,'hydrated']['actualRows'];assert all((x[0],x[2])==(y[0],y[2])for x,y in zip(observed,h));h=observed
 i=diff(prev,cur);j=diff(cur,h);firstOld={93:72,300:80,450:48}[w];firstHydrationOld={93:24,300:16,450:16}[w]
 q=dict(actualPreviousFinalHash=prev[-1][0],oldPreviousFinalHash=legacy[w],oldPreviousFinalPinMatches=prev[-1][0]==legacy[w],
 actualCurrentPrefix=cur[3][0],oldCurrentPrefix=prefix[w],oldCurrentPrefixMatches=cur[3][0]==prefix[w],
 actualCurrentFinalHash=cur[-1][0],oldCurrentFinalHash=meal[w],oldCurrentFinalPinMatches=cur[-1][0]==meal[w],
 actualCurrentFinalLedger=cur[-1][2],oldCurrentLedger=ledger[w],oldCurrentLedgerMatches=cur[-1][2]==ledger[w],
 actualFirstPreviousCurrentDifference=None if i is None else(i+1)*8,oldFirstPreviousCurrentDifference=firstOld,
 actualDeferredKillTallies=None if i is None else[prev[i][1],cur[i][1]],actualDeferredKillGrowth=None if i is None else prev[i][1]>cur[i][1],
 actualFirstCurrentHydratedDifference=None if j is None else(j+1)*8,oldFirstCurrentHydratedDifference=firstHydrationOld,
 actualHydratedFinalHash=h[-1][0],actualHydratedFinalLedger=h[-1][2])
 if w==93:
  c=modes[w,'closed']['actualRows'];k=diff(c,h)
  q.update(actualClosedFinalHash=c[-1][0],oldFixedClosedExpected='a18f61ccd934d35abcf448e18f7bca9bab0efaf022a109d0cb203ce3d4c491b2',actualClosedMatchesEarlierFailedHash=c[-1][0]==id['actualPriorFailedClosedHash'],actualFirstClosedOpenDifference=None if k is None else(k+1)*8,oldFirstClosedOpenDifference=40,actualClosedOpenAllLedgerEqual=all(x[2]==y[2]for x,y in zip(c,h)))
 report[str(w)]=q
result=dict(scope='new actual ON history observation with prior actual WASM and existing 93 native; original #124 history failed and remains failed; no formal qualification',
arm=arm,originalRequiredHistoricalGatePass=False,actualPreviouslyFailedClosedStateRepeat=report['93']['actualClosedMatchesEarlierFailedHash'],
actualNewNativeOpenCount=len(new),actualOldNativeOpenCount=len(old),actualNativeWasmOpenMatches=sum(r['same']for r in matched),
actualNativeWasmOpenAllExact=all(r['same']for r in matched),actualPublicOpenResourcePinsPreserved=all(r['allOldResourcePinsMatch'] for r in wasm['actual']),
actualAllOriginalModeObservations=[v for k,v in sorted(modes.items())],actualComparisonToUnchangedOldPins=report,actualOpenComparisons=matched)
print(json.dumps(result,indent=2))
assert result['actualPreviouslyFailedClosedStateRepeat']and result['actualNativeWasmOpenAllExact'],'independent actual observation discrepancy; original failure unchanged'
