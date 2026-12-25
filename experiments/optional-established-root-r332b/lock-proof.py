"""Check the exact artifact that previously failed the lock comparison.
Neither this read-only job nor prior preflight is proof of publication."""
from pathlib import Path
import re,json,hashlib,difflib
P=Path('proof');A=Path('prior-source');B=Path('prior-old-source');M=Path('prior-mode');D=Path('prior-old-dist')
lib=Path('.r332b-proof/experiments/optional-established-root-r332/default-proof.py').read_text().split("P=Path('proof-formal')",1)[0]
exec(lib,globals())
P=Path('proof');A=Path('prior-source');B=Path('prior-old-source');M=Path('prior-mode');D=Path('prior-old-dist')
oldlock=(B/'Cargo.lock').read_text();newlock=(A/'Cargo.lock').read_text()
def macro(s,version):
 return re.search(r'(?m)^name = "proc-macro2"\nversion = "'+re.escape(version)+r'"\nsource = "[^"]*"\nchecksum = "([0-9a-f]{64})"$',s).group(1)
oldsum=macro(oldlock,'1.0.107');newsum=macro(newlock,'1.0.108')
assert oldlock.count('proc-macro2 1.0.107')==6 and newlock.count('proc-macro2 1.0.108')==6
assert oldlock.replace('version = "1.0.107"','version = "1.0.108"').replace(oldsum,newsum).replace('proc-macro2 1.0.107','proc-macro2 1.0.108')==newlock
assert (P/'Cargo.lock').read_text()==newlock
assert sha((P/'Cargo.lock').read_bytes())=='d2cf484ca87533db4a73fecd7e5991ee47d6d299df2b7cc1cd541eca33ad4adf'
assert sha((M/'Cargo.lock').read_bytes())=='c7a2ba89d39d6dbcae7c84d3338554f8f1a0dba7e05ab94288f90f8b4058da88'
(P/'actual-lock-diff.txt').write_text(''.join(difflib.unified_diff(oldlock.splitlines(True),newlock.splitlines(True),fromfile='old.107',tofile='actual.108')))
oldman={n.removeprefix('./'):h for h,n in (l.split('  ',1) for l in (B/'actual-dist.sha256').read_text().splitlines())}
assert files(D)==oldman
oldpath=[k for k in oldman if k.endswith('.module.wasm')];assert len(oldpath)==1
oldpub=(D/oldpath[0]).read_bytes();assert sha(oldpub)=='83b50bae89f91656b9c867e6a4d955fb453499b0494dc5d91cba60e639e88323'
newman={n.removeprefix('./'):h for h,n in (l.split('  ',1)for l in(A/'actual-dist.sha256').read_text().splitlines())}
newpath=[k for k in newman if k.endswith('.module.wasm')];assert len(newpath)==1
candidate=(P/'control.wasm').read_bytes();old=(P/'old-same-lock.wasm').read_bytes()
actual={'actualCompiledCandidateWasmSHA':sha(candidate),'actualSealedCandidateWasmSHA':newman[newpath[0]],'actualOldSameLockWasmSHA':sha(old),'actualPriorPublishedOldLockWasmSHA':sha(oldpub)}
(P/'actual-binary-hashes.json').write_text(json.dumps(actual,indent=2)+'\n')
assert newman[newpath[0]]=='6d373015185a1a769d67488aa9ce5480de93736f39b92a425d48f8525a8a18f6' and sha(candidate)==newman[newpath[0]],actual
actual['actualSameLockExactSourceDiagnosticOnly']=diagnose(old,candidate,(B/'botany.rs').read_text(),(P/'botany.rs').read_text())
# The different dependency lock may produce unrelated binary changes. Record
# actual section hashes and equality, never assert absent dependency effects.
ao,an=sections(oldpub),sections(old)
actual['actualCrossDependencyRawBinaryIdentical']=oldpub==old
actual['actualCrossDependencyNonCustomSections']={str(k):{'previousSHA':sha(ao[k])if k in ao else None,'newSHA':sha(an[k])if k in an else None,'equal':ao.get(k)==an.get(k)}for k in sorted(set(ao)|set(an))}
actual['actualCrossDependencyExecutableCodeIdentical']=ao[10]==an[10]
(P/'actual-binary-comparison.json').write_text(json.dumps(actual,indent=2,sort_keys=True)+'\n')
def names(p):
 return sorted(re.findall(r'^test (\S+) \.\.\. ok$',p.read_text(),re.M))
def parity(p):return [l for l in p.read_text().splitlines()if l.startswith('ENGINE_PARITY ')]
a=names(A/'native-ecology.log');assert len(a)==200 and a==names(B/'native-ecology.log')==names(P/'old-same-lock-native-full.log')==names(P/'control-native-full.log')==names(P/'candidate-native-full.log')
p=parity(A/'native-ecology.log');assert len(p)==104 and p==parity(B/'native-ecology.log')==parity(P/'old-same-lock-native-full.log')==parity(P/'control-native-parity.txt')==parity(M/'control-native-parity.txt')
oldp=read(P/'old-same-lock-actual-wasm-parity.json')
assert oldp['actualNativeWasmParity']==104 and oldp['actualRows']==p
fresh=read(P/'actual-wasm-boundaries.json');prior=read(M/'actual-wasm-boundaries.json')
hashfields={'actualControlWasmSHA','actualCandidateWasmSHA'}
assert fresh['actualControlWasmSHA']==sha(candidate) and fresh['actualCandidateWasmSHA']==sha((P/'candidate.wasm').read_bytes())
assert prior['actualControlWasmSHA']==sha((M/'control.wasm').read_bytes()) and prior['actualCandidateWasmSHA']==sha((M/'candidate.wasm').read_bytes())
assert fresh.keys()==prior.keys() and {k:v for k,v in fresh.items()if k not in hashfields}=={k:v for k,v in prior.items()if k not in hashfields} # compare physical evidence, not different binaries
assert read(P/'mode-outcomes.json')['control']['actualExit']==read(P/'mode-outcomes.json')['candidate']['actualExit']==0
actual.update({'actualExactCandidateSource':'f6f528be9814a575b52d2a64096af95e4aefc302','actualExactOldSource':'26dbb6e1b7664ad53bda84ccddbb37ea78d86c88','actualExactLockSHA':sha((P/'Cargo.lock').read_bytes()),'actualPriorLockSHA':sha((M/'Cargo.lock').read_bytes()),'actualSame200OriginalNativeTestNamesAllThreeNewLockRuns':True,'actual104OldAndNewLockDefaultRowsExact':True,'actualBothNewLockModesNativeWasm104':True,'actualFullModePhysicalWitnessSameAsPriorLock':True,'actualOriginalSealedDefaultWasmMatched':True,'previousFullOriginalNonPublicationRun':'51861075586','previousAdditionalCheckerFailed':True,'noProductionOrDistRefWriteOrDeployment':True})
(P/'exact-lock-corrected-proof.json').write_text(json.dumps(actual,indent=2,sort_keys=True)+'\n')
