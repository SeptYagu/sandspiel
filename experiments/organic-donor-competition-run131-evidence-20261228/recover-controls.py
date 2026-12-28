#!/usr/bin/env python3
"""Recover original successful Rust controls from fixed sealed raw #131 ZIP. Only strips one exact libtest prefix; all old 64 independent evidence assertions unchanged."""
from pathlib import Path
import sys,subprocess,json,hashlib,base64,zipfile,io,tempfile,re
G=Path(sys.argv[1]);oldreview=Path(sys.argv[2]);out=Path(sys.argv[3]);out.mkdir(parents=True,exist_ok=True)
sha=lambda b:hashlib.sha256(b).hexdigest()
raw=base64.b64decode((G/'r131-controls.zip.b64').read_text().strip(),validate=True)
assert len(raw)==14979 and sha(raw)=='245f3ed3f103f060d19f88e546d6eaaab303eb36b1ee144c67d41b2436dd61e5'
with zipfile.ZipFile(io.BytesIO(raw))as z:
 assert z.testzip()is None and len(z.namelist())==len(set(z.namelist()))==11
 seal=z.read('evidence.sha256').decode(); entries={}
 for line in seal.splitlines():
  d,path=line.split('  ./',1);assert re.fullmatch('[0-9a-f]{64}',d)and path not in entries and '/'not in path
  assert sha(z.read(path))==d;entries[path]=d
 assert len(entries)==10 and set(entries)==set(z.namelist())-{'evidence.sha256'}
 assert z.read('status.txt')==b'actual-native-controls=0\nactual-control-review=1\n' and not z.read('actual-controls-summary.json')
 log=z.read('native-controls.log').decode();prov=z.read('provenance.txt').decode().splitlines()
 for l in ('researchHead=461039538c74ed6fcebaa3de002c1a276fe5a8eb','source=b3c50469510db35da72c80f4edbbe55bfe9caf03','actualObserverTree=1eebcd03dcef219906473bc135a04bca2ec5163e','scene=controls','noRuntimeChange=true'):assert l in prov
tag='ACTUAL_DONOR_COMPETITION_CONTROL '
prefix='test botany::root_organic_mineral::competition_controls::actual_same_tick_competition_observer_controls ... '
lines=log.splitlines()
assert sum(s.startswith(tag)for s in lines)==63 and sum(s.startswith(prefix+tag)for s in lines)==1
assert sum(tag in s for s in lines)==64
row=[json.loads(s[len(prefix+tag):])for s in lines if s.startswith(prefix+tag)][0];assert (row['case'],row['seed'])==(0,1)
assert sum(s=='ACTUAL_DONOR_COMPETITION_CONTROLS observedUnserved=16 correctNeutralOrActualAlternative=48 allRealPhysicalReceiptsAndLedger=true'for s in lines)==1
assert any(re.fullmatch(r'test result: ok\. 1 passed; 0 failed; 0 ignored; 0 measured; 247 filtered out; finished in [0-9.]+s',l)for l in lines)
# Byte-surgical: only previous Rust harness formatting, never an invented row.
assert log.count(prefix+tag)==1
fixed=log.replace(prefix+tag,tag);assert len(log)-len(fixed)==len(prefix)
with tempfile.TemporaryDirectory()as d:
 pre=Path(d)/'original.log';post=Path(d)/'normalized.log';pre.write_text(log);post.write_text(fixed)
 failed=subprocess.run([sys.executable,str(oldreview),str(pre)],capture_output=True,text=True)
 assert failed.returncode!=0 and 'assert len(rows)==64' in failed.stderr
 reviewed=subprocess.run([sys.executable,str(oldreview),str(post)],check=True,capture_output=True,text=True)
 val=json.loads(reviewed.stdout)
assert all(val[k] is True for k in ('actualAll64IndependentControlsPass','actualObservedUnserved16','actualReversedOrderNeutral16','actualOtherDonorPaid16','actualNonExhaustedDonorNeutral16'))
(out/'actual-original-64-control-review.json').write_text(reviewed.stdout)
(out/'original-archive-seal.txt').write_text(seal)
(out/'recovery.json').write_text(json.dumps(dict(originalRun=52194157354,artifactId=18008798302,originalZIPBytes=len(raw),originalZIPsha256=sha(raw),originalSealedPayloads=len(entries),sourceProvenance=prov,actualNativeExit=0,originalParserExit=failed.returncode,prefixStrippedOnce=True,rawReceiptCount=64,physicallyRerunControls=False,originalReviewerUnmodified=True,actualOriginalReview=val),indent=2)+'\n')
