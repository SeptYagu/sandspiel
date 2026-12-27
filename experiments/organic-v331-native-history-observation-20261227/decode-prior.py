#!/usr/bin/env python3
"""Decode only sealed distinct prior #124 originals and actual WASM history."""
from pathlib import Path
import json,sys,hashlib,base64,zipfile,io,re
P=Path(sys.argv[1]);arm=sys.argv[2];out=Path(sys.argv[3]);assert arm in ('root','second') and not out.exists();out.mkdir()
def meta(b):return dict(bytes=len(b),sha256=hashlib.sha256(b).hexdigest(),git=hashlib.sha1(b'blob '+str(len(b)).encode()+b'\0'+b).hexdigest())
m0=(P/'manifest.json').read_bytes();assert meta(m0)['git']=='eb62509fb035a8f1d28fb2edc91dbdc6d591018b'
m=json.loads(m0);assert m['run']==52150728475 and not m['actualOverallQualification'] and m['actualOFFCurrentPublicBytesExact']
known={'root':(17992194395,264251,'7186977c56847929838503f28100eb3368fdebdaa5aa907763a04077576b6cfe','c730e072716704299b2929ca740a21ff46eb245cef341d187884dd333badf609','4d18057a73bbe65a9fc42be610919e0b874f8da2647791033f1d9c8b9b11d0a2'),
'second':(17992042487,271739,'83b3c3027ba411830bbe7d6264b330920ef9accf244d977dbfbb0d1598ab1dff','13568be85188a0fef8f7ba1d653f467521c64010f395f93f1d7abbd9902954d5','90a414b4d43a16e0bc74cb56d9194d8229275155debc15a57ecb5f80d5fdb94c')}
id,n,s,w,closed=known[arm];a=m['actualArchives'][arm];assert a['artifactId']==id and a['actualJobStatus']=='failure'
b64=(P/a['encoded']).read_bytes();assert meta(b64)==a['encodedReceipt'];b=base64.decodebytes(b64);assert meta(b)==a['rawZIP'] and len(b)==n and meta(b)['sha256']==s
with zipfile.ZipFile(io.BytesIO(b))as z:
 assert z.testzip()is None and set(z.namelist())==set(a['entries'])
 for name in z.namelist():
  q=Path(name);assert not q.is_absolute() and '..'not in q.parts
  assert meta(z.read(name))==a['entries'][name]
 seal=z.read('evidence.sha256').decode().splitlines();assert len(seal)==a['innerSealCount']
 for l in seal:
  h,k=l.split(None,1);assert meta(z.read(k.strip().removeprefix('./')))['sha256']==h
 assert meta(z.read('actual.wasm'))['sha256']==w
 st=dict(x.split('=',1)for x in z.read('status.txt').decode().splitlines());assert st['native-replay']=='101'and st['native-suite']=='101'and st['historical-replay']=='1'and st['paired-replay']=='1'and st['wasm-pack']=='0'
 native=z.read('native-replay.log').decode();assert f'left: "{closed}"'in native and 'right: "a18f61ccd934d35abcf448e18f7bca9bab0efaf022a109d0cb203ce3d4c491b2"'in native
 native_rows=[x.split()for x in native.splitlines()if x.startswith('ENGINE_PARITY ')]
 assert len(native_rows)==64 and [(int(x[1]),int(x[2]))for x in native_rows]==[(93,t)for t in range(8,513,8)]
(out/'old-actual-native-open93.log').write_text('\n'.join(' '.join(x)for x in native_rows)+'\n')
name=f'historical-{arm}.json';hist=(P/name).read_bytes();assert meta(hist)==m['files'][name]
x=json.loads(hist);assert x['arm']==arm and x['actualWasmSHA256']==w and x['actualAvailableNativeSamples']==64 and x['actualMatchedNativeSamples']==64 and not x['actualNativeMismatches']
rows=[v for q in x['actual']for v in q['actualRows']];assert len(rows)==104
assert [v['actualNativeRow']for v in rows if v['actualNativeRow']is not None]==[q[3:]for q in native_rows]
assert x['actualMissingNative']==[[width,t]for width in (300,450)for t in range(8,161,8)]
assert all(q['allOldResourcePinsMatch']and q['oldLedgerMatch']for q in x['actual'])
(out/'actual-wasm-history.json').write_bytes(hist)
d=dict(arm=arm,sourceRun=52150728475,actualArtifactId=id,actualRawZIP=meta(b),actualPriorNativeOpen93Samples=64,actualPriorWasmSamples=104,actualPriorNativeMissing=40,actualPriorFailedClosedHash=closed,actualPriorWasmSHA256=w,
 actualNewNativeObservationRequired=True,oldNativeLogReceipt=meta((out/'old-actual-native-open93.log').read_bytes()),actualWasmHistoryReceipt=meta(hist),priorOriginalJobStatus=st)
(out/'prior-identity.json').write_text(json.dumps(d,indent=2)+'\n');print(json.dumps(d,indent=2))
