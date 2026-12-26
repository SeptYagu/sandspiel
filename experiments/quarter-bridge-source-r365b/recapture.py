#!/usr/bin/env python3
"""Recapture only the missing exact candidate WASM; run unchanged original strict comparator."""
import hashlib,json,os,sys,traceback,glob
from pathlib import Path
P=Path('proof-binary');O=Path('original-r365');BASE=Path('baseline-dist')
P.mkdir(exist_ok=True)
def sha(b):return hashlib.sha256(b).hexdigest()
def blob(b):return hashlib.sha1(('blob '+str(len(b))+'\0').encode()+b).hexdigest()
assert sha((O/'evidence.sha256').read_bytes())=='f37c8b177dad282cd1938ca27d3931c2f1a15eda017e436d1013dd02e61fd85a'
manifest={n.removeprefix('./'):h for h,n in (l.split('  ',1)for l in (O/'evidence.sha256').read_text().splitlines())}
assert set(manifest)=={p.relative_to(O).as_posix()for p in O.rglob('*')if p.is_file()and p.name!='evidence.sha256'}
for n,h in manifest.items():assert sha((O/n).read_bytes())==h
assert (O/'source').read_text().splitlines()==['125ef763c231d641005156e8d460c12a9b7a186f','876c2b07183b7ec603aeaa2df254afd6cce87a31','20bafaf431f5ed95394b76344680b51128e7e05f','487829c2306577b865e9ca0add3657da7ddad113']
assert not (O/'exact-final-proof.json').exists()
assert (P/'source').read_text().splitlines()[1:] == (O/'source').read_text().splitlines()[1:]
assert (P/'Cargo.lock').read_bytes()==(O/'Cargo.lock').read_bytes()
assert (P/'rustc.txt').read_bytes()==(O/'rustc.txt').read_bytes()
assert (P/'wasm-pack.txt').read_bytes()==(O/'wasm-pack.txt').read_bytes()
prior_wasm=[(h,n) for h,n in (l.split('  ',1)for l in (O/'actual-dist.sha256').read_text().splitlines())if n.endswith('.module.wasm')]
assert len(prior_wasm)==1 and prior_wasm[0][0]=='efca471c9e8e618c78f1d09e3b5e0fed035561fe467ffebc24b147f06dc2b9c8'
old_paths=list(BASE.glob('*.module.wasm'));assert len(old_paths)==1
old=old_paths[0].read_bytes();new=(P/'candidate.wasm').read_bytes()
actual=sha(new);assert sha(old)=='4bad9c8fdeeb3671c3654930b1e31a5ce281176f2e36eff1ceedcec4ec652376'
m={'actualExactCheckedOutSource':(P/'source').read_text().splitlines(),'actualOriginalFailedExtraProofSource':(O/'source').read_text().splitlines(),'actualOriginalSealedWasmSHA':prior_wasm[0][0],'actualCapturedWasmSHA':actual,'actualCapturedWasmIsOriginalExact':actual==prior_wasm[0][0],'actualOldPublicParentWasmSHA':sha(old),'actualSameExactCargoRustAndWasmPack':True,'originalFullNativeLifeBrowserNotReplayed':True,'noPublication':True}
(P/'recapture.json').write_text(json.dumps(m,sort_keys=True,indent=2)+'\n')
assert m['actualCapturedWasmIsOriginalExact'],'Actual build bytes do not equal sealed original; preserve both evidence, no qualification.'
src=Path('.next-proof/experiments/quarter-bridge-source-r365/formal-proof.py').read_bytes()
assert blob(src)=='522fd348acff723847019a465240fa0eb3f1413d'
# Exactly the original pure comparator definitions preceding its main paths.
# No modified or relaxed rules and no second execution of any simulation.
prefix=src.decode().split("P=Path('proof-formal');",1)
assert len(prefix)==2
namespace={}
exec(compile(prefix[0],'original-sealed-diagnostic-functions','exec'),namespace)
sources={('src/'+n).encode():((O/('base-'+n)).read_text(),(O/n).read_text())for n in ['lib.rs','botany.rs','fauna.rs','lifetime.rs']}
try:
 proof=namespace['diagnose_multi'](old,new,sources)
except AssertionError as err:
 (P/'strict-comparator-failure.json').write_text(json.dumps({'actualOriginalStrictComparatorFailed':True,'actualError':str(err),'originalComparatorBlob':'522fd348acff723847019a465240fa0eb3f1413d','actualExactCandidateWasmAlreadySealed':actual},indent=2,sort_keys=True)+'\n')
 raise
(P/'strict-comparator.json').write_text(json.dumps({'actualOriginalStrictComparatorSucceeded':True,'originalComparatorBlob':'522fd348acff723847019a465240fa0eb3f1413d','actualComparison':proof,'noProductReleaseOrRerunOriginalGates':True},indent=2,sort_keys=True)+'\n')
print('R365B actual exact sealed WASM hash and original strict comparator passed')
