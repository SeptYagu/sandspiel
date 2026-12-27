#!/usr/bin/env python3
"""Materialize existing genuine compiled WASM and original actual native log observations.
New optional JS test may execute a distinct full contract against these exact prior bytes.
No claim of new native measurements or compilation; no old outcome reclassification.
"""
import base64,hashlib,io,json,re,sys,zipfile
from pathlib import Path
A,B,OUT=map(Path,sys.argv[1:4]);arm=sys.argv[4]
assert arm in ('off','root','second')
def sha(b):return hashlib.sha256(b).hexdigest()
def git(b):return hashlib.sha1(('blob '+str(len(b))+'\0').encode()+b).hexdigest()
def archive(p,sz,digest):
 b=base64.b64decode(p.read_bytes());assert len(b)==sz and sha(b)==digest
 z=zipfile.ZipFile(io.BytesIO(b));names=z.namelist();assert len(names)==len(set(names))
 seals=dict((l[68:],l[:64])for l in z.read('evidence.sha256').decode().splitlines())
 assert set(names)==set(seals)|{'evidence.sha256'}
 assert all(sha(z.read(n))==h for n,h in seals.items())
 return z
a_exp={'off':(17992263968,227613,'41123bebc1aad1d5e29ed399d0a067c444d26befe465953947670483aeb3c54d','87c818e03d87c709eb87b3eeb3b474c7579de770cd76b3e88d8b4858f950744d'),
'root':(17992194395,264251,'7186977c56847929838503f28100eb3368fdebdaa5aa907763a04077576b6cfe','c730e072716704299b2929ca740a21ff46eb245cef341d187884dd333badf609'),
'second':(17992042487,271739,'83b3c3027ba411830bbe7d6264b330920ef9accf244d977dbfbb0d1598ab1dff','13568be85188a0fef8f7ba1d653f467521c64010f395f93f1d7abbd9902954d5')}[arm]
z=archive(A/f'r124-{arm}.zip.b64',a_exp[1],a_exp[2])
assert b'candidateTree=4b880c6688b60e2bc7978a9e19c02879269ebaaa' in z.read('provenance.txt')
wasm=z.read('actual.wasm');assert sha(wasm)==a_exp[3] and z.read('wasm.sha256').decode().strip()==a_exp[3]
assert (b'native-replay=0\n' if arm=='off' else b'native-replay=101\n') in z.read('status.txt')
def records(b):
 rows=[x for x in b.decode().splitlines() if x.startswith('ENGINE_PARITY ')]
 assert all(re.fullmatch(r'ENGINE_PARITY \d+ \d+ [0-9a-f]{64} [0-9a-f]{64} \d+ \d+',x)for x in rows)
 return rows
original=z.read('native-replay.log');rows=records(original);new=[]
m=dict(arm=arm,actualCompiledRun=52150728475,actualCompiledArtifact=a_exp[0],actualCompiledArchiveSHA=a_exp[2],wasmSHA=a_exp[3],wasmBytes=len(wasm),wasmGit=git(wasm),actualOriginalNativeLogGit=git(original),actualOriginalNativeSampleCount=len(rows),actualMissingNativeSampleCount=0,actualOriginalFixedHistorySucceeded=(arm=='off'))
if arm!='off':
 ex={'root':(17993108071,62850,'2728f7b949a410db6db0982a2a06575f1316acf24becf891f1ebe2a476c31ba2'),'second':(17992844580,62872,'8d3af95311d16410cc584b366ed8b709b254a15583a539e259a42cb5fcfae1f9')}[arm]
 y=archive(B/f'r125-{arm}.zip.b64',ex[1],ex[2])
 newer=y.read('native-observer.log');new=records(newer)
 assert len(rows)==64 and len(new)==40
 d=json.loads(y.read('actual-history-observation.json'));assert d['actualNativeWasmOpenMatches']==104 and not d['originalRequiredHistoricalGatePass']
 # Reconstruct only a parity-input view of the actual original measurements;
 # do not create invented test log lines or infer a single native result.
 def vals(line):
  _,w,t,s,l,W,N=line.split();return [int(w),int(t),s,l,int(W),int(N)]
 assert [vals(line) for line in rows+new]==[r['actualNative'] for r in d['actualOpenComparisons']]
 m.update(actualMissingNativeRun=52153330582,actualMissingNativeArtifact=ex[0],actualMissingArchiveSHA=ex[2],actualMissingNativeLogGit=git(newer),actualMissingNativeSampleCount=len(new))
assert [tuple(map(int,l.split()[1:3]))for l in rows+new]==[(w,t)for w,steps in ((93,512),(300,160),(450,160))for t in range(8,steps+1,8)]
OUT.mkdir(parents=True,exist_ok=True);(OUT/'actual-prior.wasm').write_bytes(wasm)
data=('\n'.join(rows+new)+'\n').encode();(OUT/'actual-native-original-lines.log').write_bytes(data)
m.update(actualPriorCompleteNativeLines=104,actualNativeInputSHA=sha(data),actualNativeInputGit=git(data),notNewNativeMeasurement=True,notNewWasmCompilation=True)
print(json.dumps(m,indent=2))
