#!/usr/bin/env python3
"""Read actual final #128 original artifact only after it exists. No new work."""
from pathlib import Path
import hashlib,json,re,sys,zipfile,io,collections
P=Path(sys.argv[1]);expected=sys.argv[2];W=Path(sys.argv[3]);L=Path(sys.argv[4]);R=Path(sys.argv[5])
H=lambda b:hashlib.sha256(b).hexdigest()
J=lambda b:hashlib.sha1(('blob '+str(len(b))+'\0').encode()+b).hexdigest()
def receipt(b):return dict(bytes=len(b),sha256=H(b),git=J(b))
raw=P.read_bytes();assert H(raw)==expected
with zipfile.ZipFile(io.BytesIO(raw))as z:
 names=z.namelist();assert len(names)==len(set(names))
 assert all(not Path(n).is_absolute() and '..' not in Path(n).parts and not n.endswith('/') for n in names)
 seals={}
 for l in z.read('evidence.sha256').decode().splitlines():
  m=re.fullmatch(r'([a-f0-9]{64})  \./(.+)',l);assert m;mhash,n=m.groups();assert n not in seals;seals[n]=mhash
 assert set(names)==set(seals)|{'evidence.sha256'} and all(H(z.read(n))==v for n,v in seals.items())
 proof=dict(scope='actual isolated complete #128 original proof ZIP independent readback (not publication); if partial evidence exists, absence remains unmeasured',rawZIP=receipt(raw),actualInnerSealCount=len(seals),entries={n:receipt(z.read(n))for n in sorted(names)})
 prov=dict(l.split('=',1)for l in z.read('provenance.txt').decode().splitlines()if '='in l) if 'provenance.txt'in names else {}
 proof['actualProvenance']=prov
 if prov:
  assert prov['source']=='4872e678fdd0607415f48e8ce4585baf0b5827c9'
  assert prov['sourceTree']=='9d7e4ef89431763f7522146fb5e951cd2976c887'and prov['sourceParent']=='cf73d78a2c3fee45b278e8b75c3c3d4600ac9645'
  assert prov['formalWorkflowBlob']=='26267c49aa72e5fab9d9df69f7fe6de040e46ea1'
  assert prov['researchHead']=='35ee2dd93d60603f410e92a96f26ce9b215010af'
  assert prov['noPublication']=='true'and prov['noDeployment']=='true'
 def parse_resources(n):
  if n not in names:return None
  lines=z.read(n).decode().splitlines()
  def group(label):
   if label not in lines:return []
   at=lines.index(label);end=next((i for i in range(at+1,len(lines))if lines[i].startswith('/sys/fs/cgroup/')),len(lines))
   return lines[at+1:end]
  def fields(label):
   return {k:int(v)for l in group(label)if len(l.split())==2 for k,v in [l.split()]if v.isdigit()}
  return dict(actualRawReceipt=receipt(z.read(n)),actualUTCTimestamp=lines[0]if lines else None,
     actualCpuMax=group('/sys/fs/cgroup/cpu.max'),actualCpuStat=fields('/sys/fs/cgroup/cpu.stat'),
     actualMemoryCurrent=group('/sys/fs/cgroup/memory.current'),actualMemoryPeak=group('/sys/fs/cgroup/memory.peak'),actualProcPrefix=lines[:5])
 before=parse_resources('resource-before.txt');after=parse_resources('resource-after.txt')
 proof['actualWholeJobResourceBefore']=before;proof['actualWholeJobResourceAfter']=after
 if before and after:
  b=before['actualCpuStat'];a=after['actualCpuStat']
  proof['actualCgroupCountersDelta']={k:a[k]-v for k,v in b.items() if k in a}
  # Cgroup usage includes all runner steps + overhead, not an inferred
  # exclusive test time or hardware-only performance metric.
 if 'native-ecology.log' in names:
  lines=z.read('native-ecology.log').decode().splitlines()
  result=[l for l in lines if l.startswith('test result:')]
  bench=[l for l in lines if 'perf_empty_world_tick_stays_cheap' in l and ('... ok' in l or 'FAILED' in l)]
  parity=[l for l in lines if l.startswith('ENGINE_PARITY ')]
  proof.update(actualNativeSummary=result,actualOriginalDebugBenchReceipts=bench,actualNativeOpenSamples=len(parity))
  if prov.get('originalAllPrepublishGatesPassed')=='true':
   assert len(result)==1 and result[0].startswith('test result: ok. 222 passed; 0 failed; 21 ignored;')
   assert any('... ok' in l for l in bench)
   prior=(R/'off'/'actual-new-native-lines.log').read_text()
   assert len(parity)==104 and '\n'.join(parity)+'\n'==prior
   proof['actualDebugFullNative104SameExplicitDefaultResearch']=True
 if 'Cargo.lock'in names:
  assert z.read('Cargo.lock')==L.read_bytes() and H(z.read('Cargo.lock'))=='a70fee1f7582c1e1be6b099a11bc65d85bbaedac690da15b8034f067a23befdd'
  proof['actualCargoLockByteExactPrior']=True
 if 'pnpm-lock.yaml'in names:
  proof['actualPnpmLockReceipt']=receipt(z.read('pnpm-lock.yaml'))
  proof['actualPnpmLockMatchesPriorRun119']=H(z.read('pnpm-lock.yaml'))=='1e093629398ce630300726c24ce4c50e7dc6b9efec0dd00fbd3837a146b28e11'
 dists=[n for n in names if n.startswith('dist/')];proof['actualDistFileCount']=len(dists)
 if prov.get('originalAllPrepublishGatesPassed')=='true':
  assert len(dists)==55 and int(prov['staticFileCount'])==len(dists)
  assert z.read('dist/build-commit.txt')==b'4872e678fdd0607415f48e8ce4585baf0b5827c9\n'
  assert b'4872e678fdd0607415f48e8ce4585baf0b5827c9' in z.read('dist/index.html')
  mods=[n for n in dists if n.endswith('.module.wasm')];assert len(mods)==1
  wasm=z.read(mods[0]);assert wasm==W.read_bytes() and len(wasm)==208104 and H(wasm)=='87c818e03d87c709eb87b3eeb3b474c7579de770cd76b3e88d8b4858f950744d'
  assert not any(n.endswith('.map')for n in dists)
  css=re.search(rb'/styles\.[0-9a-f]{16}\.css',z.read('dist/index.html'));assert css and z.read('dist'+css.group().decode())==z.read('dist/styles.css')
  assert prov['publicV331WasmByteExact']=='true'
  proof.update(actualCandidateBuildMarkerVerified=True,actualDefaultBuiltWasm=receipt(wasm),actualDefaultBuiltWasmName=mods[0],actualExactPriorRealPublicWasmBytes=True,actualOriginalAllPrepublishGatesPassed=True,actualNoDeployment=True)
 print(json.dumps(proof,indent=2))
