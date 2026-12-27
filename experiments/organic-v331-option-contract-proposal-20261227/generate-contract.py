#!/usr/bin/env python3
"""Derive explicit optional-only replay contract from exact prior real #125 observations.
Never measure/generate a new expected result from the candidate under test.
"""
from pathlib import Path
import base64,difflib,hashlib,io,json,re,sys,zipfile
P=Path(__file__).resolve().parent
def git(b):return hashlib.sha1(('blob '+str(len(b))+'\0').encode()+b).hexdigest()
def sha(b):return hashlib.sha256(b).hexdigest()
def raw_archive(base,arm):
 b=base64.b64decode((base/f'r125-{arm}.zip.b64').read_bytes())
 exp={'root':(62850,'2728f7b949a410db6db0982a2a06575f1316acf24becf891f1ebe2a476c31ba2'),'second':(62872,'8d3af95311d16410cc584b366ed8b709b254a15583a539e259a42cb5fcfae1f9')}[arm]
 assert (len(b),sha(b))==exp
 with zipfile.ZipFile(io.BytesIO(b)) as z:
  names=set(z.namelist())
  seals=dict((l[68:],l[:64]) for l in z.read('evidence.sha256').decode().splitlines())
  assert names==set(seals)|{'evidence.sha256'} and len(seals)==10
  assert all(sha(z.read(n))==h for n,h in seals.items())
  assert b'candidateTree=4b880c6688b60e2bc7978a9e19c02879269ebaaa' in z.read('provenance.txt')
  proof=z.read('actual-history-observation.json')
 return json.loads(proof),dict(rawBytes=len(b),rawSHA256=sha(b),actualObservationSHA256=sha(proof),actualObservationGit=git(proof),artifactId={'root':17993108071,'second':17992844580}[arm])
def pins(base):
 out=dict(schema=1,scope='explicit standalone paid Organic optional histories only; existing default and soil contracts retained; fixed #124 failed evidence unchanged',originalSource='cf73d78a2c3fee45b278e8b75c3c3d4600ac9645',sourceCandidateTree='4b880c6688b60e2bc7978a9e19c02879269ebaaa',actualHistoryRun=52153330582,actualOriginalRunFailed=52150728475,arms={})
 for arm in ('root','second'):
  x,provenance=raw_archive(base,arm)
  assert x['arm']==arm and not x['originalRequiredHistoricalGatePass'] and x['actualPreviouslyFailedClosedStateRepeat']
  assert x['actualNativeWasmOpenMatches']==104 and x['actualNativeWasmOpenAllExact'] and x['actualPublicOpenResourcePinsPreserved']
  assert x['actualNewNativeOpenCount']==40 and x['actualOldNativeOpenCount']==64
  assert all(r['same'] and r['actualNative']==r['priorActualWasm'] for r in x['actualOpenComparisons']) and len(x['actualOpenComparisons'])==104
  old=x['actualComparisonToUnchangedOldPins'];mode={(m['width'],m['mode']):m['actualRows']for m in x['actualAllOriginalModeObservations']}
  closed=old['93'];assert closed['actualClosedMatchesEarlierFailedHash'] and closed['actualClosedOpenAllLedgerEqual'] and closed['actualFirstClosedOpenDifference']==40
  v=dict(provenance=provenance,closed93End=closed['actualClosedFinalHash'],cases=[])
  for w,h,day,steps,first,hydration in ((93,79,0,512,72,24),(300,300,30,160,80,16),(450,450,12,160,48,16)):
   d=old[str(w)];prev=mode[w,'previous'];cur=mode[w,'current'];actual_open=[r['actualNative']for r in x['actualOpenComparisons']if r['width']==w]
   assert len(prev)==len(cur)==len(actual_open)==steps//8
   assert d['oldCurrentPrefixMatches'] and d['oldCurrentLedgerMatches'] and not d['oldCurrentFinalPinMatches'] and not d['oldPreviousFinalPinMatches']
   assert d['actualFirstPreviousCurrentDifference']==first and d['actualFirstCurrentHydratedDifference']==hydration and d['actualDeferredKillTallies']==[1,0]
   assert prev[3][0]==cur[3][0]==d['oldCurrentPrefix'] and prev[-1][2]==cur[-1][2]==d['oldCurrentLedger']
   assert (actual_open[-1][2],actual_open[-1][3])==(d['actualHydratedFinalHash'],d['actualHydratedFinalLedger'])
   v['cases'].append(dict(width=w,height=h,day=day,steps=steps,firstMealDifference=first,firstHydrationDifference=hydration,currentPrefix=d['oldCurrentPrefix'],currentLedger=d['oldCurrentLedger'],previousEnd=d['actualPreviousFinalHash'],currentEnd=d['actualCurrentFinalHash'],openPrefix=actual_open[3][2],openEnd=d['actualHydratedFinalHash'],openLedger=d['actualHydratedFinalLedger']))
  out['arms'][arm]=v
 return (json.dumps(out,indent=2)+'\n').encode()
def generate(old,source,base):
 rust=(old/'replay.rs').read_bytes();js=(old/'engine-replay.cjs').read_bytes()
 assert git(rust)=='3ba680cf4bb886159f7c2b0e31b883e7a76fcc74'and git(js)=='ed825efeeb236c62a3f28b6da7b02abca0589347'
 # Both original test bodies and the sole actual replay function remain exact;
 # only the original default condition gains an explicit disjoint option arm.
 cfg=b'#[cfg(not(feature="soil-wet-upward-mineral"))]'
 cfg_new=b'#[cfg(not(any(feature="soil-wet-upward-mineral", feature="grass-root-organic-mineral")))]'
 assert rust.count(cfg)==1
 marker=b'fn replay(w:i32,h:i32,day:u32,steps:u32,early:bool,hydrated:bool,open:bool)'
 assert rust.count(marker)==1
 rs_new=rust.replace(cfg,cfg_new,1).replace(marker,(P/'native-contract.rs').read_bytes()+marker,1)
 assert rs_new.replace((P/'native-contract.rs').read_bytes(),b'',1).replace(cfg_new,cfg,1)==rust
 # Defer optional selection until after original cases and assertions declared;
 # default native-only/native-WASM call path has no mode and is unchanged.
 marker=b'if(nativeOnly){'
 assert js.count(marker)==1
 js_new=js.replace(marker,(P/'js-option-selector.cjs').read_bytes()+marker,1)
 assert js_new.replace((P/'js-option-selector.cjs').read_bytes(),b'',1)==js
 pp=pins(base)
 for dest,data in [('crate/src/replay.rs',rs_new),('tests/engine-replay.cjs',js_new),('tests/organic-root-replay-pins.json',pp)]:
  f=source/dest;f.parent.mkdir(parents=True,exist_ok=True);f.write_bytes(data)
 patch=''
 for dest,a,b in [('crate/src/replay.rs',rust,rs_new),('tests/engine-replay.cjs',js,js_new),('tests/organic-root-replay-pins.json',b'',pp)]:
  patch+=f'diff --git a/{dest} b/{dest}\n'
  if not a:patch+='new file mode 100644\n'
  patch+=''.join(difflib.unified_diff(a.decode().splitlines(True),b.decode().splitlines(True),fromfile='a/'+dest if a else '/dev/null',tofile='b/'+dest,n=3))
 (P/'option-contract.patch').write_text(patch)
 return pp
if __name__=='__main__':
 if sys.argv[1]=='pins':
  sys.stdout.buffer.write(pins(Path(sys.argv[2])))
 elif sys.argv[1]=='prepare':
  generate(Path(sys.argv[2]),Path(sys.argv[3]),Path(sys.argv[4]))
 else:raise ValueError(sys.argv)
