#!/usr/bin/env python3
"""Actual locked #129 readback, not publication or a substitute for it."""
from pathlib import Path
import hashlib,io,json,re,stat,sys,zipfile
H=lambda b:hashlib.sha256(b).hexdigest()
J=lambda b:hashlib.sha1(('blob '+str(len(b))+'\0').encode()+b).hexdigest()
REC=lambda b:dict(bytes=len(b),sha256=H(b),git=J(b))
source='b3c50469510db35da72c80f4edbbe55bfe9caf03'
tree='b2d64abc6c85461ecbc43b87c6914ae123d0b2d4'
parent='4872e678fdd0607415f48e8ce4585baf0b5827c9'
wf='704b152de9867e802fc8023af51ced863cf7d114'
WASM='867aef13b9199a2a132b.module.wasm'
raw=Path(sys.argv[1]).read_bytes();assert H(raw)==sys.argv[2] and len(raw)==int(sys.argv[3])
prior=Path(sys.argv[4]);assert H(prior.read_bytes())=='4d42d26f9c4ba3657f3c7ffb4e4443750e2d7001694030bf0d42fdf2ba6a2d12'
priorNative=Path(sys.argv[5])
def verify_seal(z,n,prefix=''):
 seal={}
 for l in z.read(n).decode().splitlines():
  h,f=re.fullmatch(r'([a-f0-9]{64})  \./(.+)',l).groups()
  assert f not in seal;seal[f]=h;assert H(z.read(prefix+f))==h
 return seal
def resource(z,n):
 if n not in z.namelist():return None
 lines=z.read(n).decode().splitlines()
 def group(label):
  if label not in lines:return []
  i=lines.index(label);j=next((j for j in range(i+1,len(lines))if lines[j].startswith('/sys/fs/cgroup/')),len(lines));return lines[i+1:j]
 def fields(label):
  return {k:int(v)for l in group(label)if len(l.split())==2 for k,v in [l.split()]if v.isdigit()}
 return dict(raw=REC(z.read(n)),actualUTCTimestamp=lines[0],actualCpuMax=group('/sys/fs/cgroup/cpu.max'),actualCpuStat=fields('/sys/fs/cgroup/cpu.stat'),actualMemoryCurrent=group('/sys/fs/cgroup/memory.current'),actualMemoryPeak=group('/sys/fs/cgroup/memory.peak'),actualProcPrefix=lines[:5])
with zipfile.ZipFile(io.BytesIO(raw))as z,zipfile.ZipFile(prior)as old:
 names=z.namelist();assert len(names)==len(set(names))
 assert all(not Path(n).is_absolute() and '..'not in Path(n).parts and not n.endswith('/')for n in names)
 assert all(not stat.S_ISLNK(i.external_attr>>16)for i in z.infolist())
 seal=verify_seal(z,'evidence.sha256');assert set(names)==set(seal)|{'evidence.sha256'}
 prov=dict(l.split('=',1)for l in z.read('provenance.txt').decode().splitlines()if '='in l)
 assert [prov[x]for x in ('source','sourceTree','sourceParent','formalWorkflowBlob','researchHead')]==[source,tree,parent,wf,'35f16166c772aa39dfbd0a0193593ed2b9196d19']
 assert [prov[x]for x in ('noPublication','noDeployment','originalAllPrepublishGatesPassed','publicV331WasmByteExact')]==['true']*4
 assert z.read('Cargo.lock')==old.read('Cargo.lock') and REC(z.read('Cargo.lock'))==dict(bytes=13263,sha256='a70fee1f7582c1e1be6b099a11bc65d85bbaedac690da15b8034f067a23befdd',git='cabfbbdb1fc7a135f589bac0bb34b2a50a720b5c')
 assert z.read('pnpm-lock.yaml')==old.read('pnpm-lock.yaml') and REC(z.read('pnpm-lock.yaml'))==dict(bytes=446181,sha256='1e093629398ce630300726c24ce4c50e7dc6b9efec0dd00fbd3837a146b28e11',git='61c926573d0168859674e2a7416eadc1b15f011e')
 ds={n.removeprefix('dist/') for n in names if n.startswith('dist/')}
 assert len(ds)==55==int(prov['staticFileCount'])
 dsSeal=verify_seal(z,'qualified-release-dist.sha256','dist/');assert set(dsSeal)==ds
 assert z.read('release-default-wasm.sha256')==b'87c818e03d87c709eb87b3eeb3b474c7579de770cd76b3e88d8b4858f950744d  dist/867aef13b9199a2a132b.module.wasm\n'
 assert z.read('dist/'+WASM)==old.read('dist/'+WASM) and REC(z.read('dist/'+WASM))==dict(bytes=208104,sha256='87c818e03d87c709eb87b3eeb3b474c7579de770cd76b3e88d8b4858f950744d',git='89c4c5bcc1b9f747bb4c7332e4bb537816e070f1')
 assert len([n for n in ds if n.endswith('.module.wasm')])==1
 index=z.read('dist/index.html');assert source.encode()in index and b'v0.1.129'in index and z.read('dist/build-commit.txt')==source.encode()+b'\n'
 assert not any(n.endswith('.map')for n in ds)
 css=re.search(rb'/styles\.[a-f0-9]{16}\.css',index);assert css and z.read('dist'+css.group().decode())==z.read('dist/styles.css')
 refs=re.findall(rb'(?:src|href)=["\'](/[^"\']+?\.(?:js|css))["\']',index);assert refs and all(t[1:].decode()in ds for t in refs)
 native=z.read('native-ecology.log').decode();actual=[l for l in native.splitlines()if l.startswith('ENGINE_PARITY ')];assert len(actual)==104 and '\n'.join(actual)+'\n'==priorNative.read_text()
 bench=[l for l in native.splitlines()if 'perf_empty_world_tick_stays_cheap' in l and ('... ok'in l or 'FAILED'in l)];assert len(bench)==1 and '... ok'in bench[0]
 results=[l for l in native.splitlines()if l.startswith('test result:')];assert len(results)==1 and results[0].startswith('test result: ok. 222 passed; 0 failed; 21 ignored;')
 before,after=resource(z,'resource-before.txt'),resource(z,'resource-after.txt');delta={k:after['actualCpuStat'][k]-v for k,v in before['actualCpuStat'].items()if k in after['actualCpuStat']}
 print(json.dumps(dict(scope='Actual full independent locked preflight #129, no production action or actual publication',rawZIP=REC(raw),originalMembers=len(names),innerSealCount=len(seal),actualProvenance=prov,allOriginalPrepublishGatesPassed=True,defaultWasmByteExactActualPrior=True,actualWasm=REC(z.read('dist/'+WASM)),exactLockCargo=REC(z.read('Cargo.lock')),exactLockPnpm=REC(z.read('pnpm-lock.yaml')),actualDistCount=len(ds),actualAll55SameJobSeal=dsSeal,actualDistFileIdentities={n:REC(z.read('dist/'+n))for n in sorted(ds)},actualPriorSharedDistExact=sum(z.read('dist/'+n)==old.read('dist/'+n)for n in ds if 'dist/'+n in old.namelist()),actualNativeSummary=results,actualNative104SamePrior=True,actualOriginalDebugBench=bench,actualResourceBefore=before,actualResourceAfter=after,actualCgroupCountersDelta=delta,allInnerEntries={n:REC(z.read(n))for n in sorted(names)}),indent=2))
