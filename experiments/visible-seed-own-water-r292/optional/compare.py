"""Independent source-option proof. No new ecology gate or production writes."""
from pathlib import Path
from hashlib import sha256,sha1
import json,re,os,sys
A,B=map(Path,sys.argv[1:]);modes=('old','off','reference','on');P={m:A/('r292e-opt-'+m)for m in modes}
DG=lambda b:sha256(b).hexdigest()
def blob(p):
 b=p.read_bytes();return sha1(b'blob '+str(len(b)).encode()+b'\0'+b).hexdigest()
def seal(p):
 d={}
 for line in (p/'evidence.sha256').read_text().splitlines():
  h,n=line.split('  ./',1);assert n not in d and '..' not in Path(n).parts and not Path(n).is_absolute() and DG((p/n).read_bytes())==h;d[n]=h
 assert set(d)=={x.relative_to(p).as_posix()for x in p.rglob('*')if x.is_file()}-{'evidence.sha256'}
 return d
def sections(data):
 assert data[:8]==b'\0asm\1\0\0\0';i=8;out={}
 def n():
  nonlocal i
  a=0;s=0
  while True:
   b=data[i];i+=1;a|=(b&127)<<s;s+=7
   if b<128:return a
 while i<len(data):
  k=data[i];i+=1;size=n();v=data[i:i+size];i+=size;assert len(v)==size
  if k:assert k not in out;out[k]={'bytes':size,'sha256':DG(v)}
 assert i==len(data)
 return out
rows={};base='e691d9b8286973b7db7fabbdb0cdee76afe473a6';ref='59266f4e89bc3b5eee23c982adc638ab0dba74bd';bs='57f57f82a8405bdc81485942d1718a8d19e8733a';rs='28b7bd130329ad99f10dc5aa403519248b0eabf6';cs='8b03290c7771d85b931ec545c415339787b56234';cargob='4bfda35c274d3db48be9f62e002091c1bea04746';cargoc='8f5105615df08e5f315cffdf7c9a6a62ff3fbea1'
for m,p in P.items():
 seal(p);assert (p/'source').read_text().splitlines()==[os.environ['GITHUB_SHA'],base,ref,m]
 assert blob(p/'botany.rs')=={'old':bs,'off':cs,'reference':rs,'on':cs}[m];assert blob(p/'lib.rs')=='28eb8e2a7c4b2f9fff2b55ad94d6393591e25407'
 assert blob(p/'Cargo.toml')==(cargob if m in ('old','reference')else cargoc)
 assert DG((p/'Cargo.lock').read_bytes())=='d9da96469540b2ca4a8849c567ef226e497addfd6c091976cdddef195b525dff'
 log=(p/'native-full.log').read_text();counts=re.findall(r'^test result: ok\.\s+(\d+) passed; 0 failed;',log,re.M);assert len(counts)==1
 parity=(p/'native-parity.txt').read_bytes();assert len(parity.splitlines())==104
 f=json.loads((p/'actual-wasm-fixture.json').read_bytes());assert f['mode']==m and f['actualActive']==(m in ('on','reference'));assert len(f['cases'])==6
 if m in ('old','off'):
  assert 'Reviewed native checkpoints match' in (p/'default-native-review.log').read_text() and (p/'default-wasm-replay.log').stat().st_size>0
 else:assert 'test result: ok. 1 passed; 0 failed' in (p/'native-targeted.log').read_text()
 wasm=(p/'actual.wasm').read_bytes();rows[m]={'nativePassed':int(counts[0]),'actualNative104SHA':DG(parity),'wasmSHA':DG(wasm),'wasmSections':sections(wasm),'wasmFixtures':f['cases'],'imports':sorted(f['imports'],key=lambda q:json.dumps(q,sort_keys=True)),'exports':sorted(f['exports'],key=lambda q:json.dumps(q,sort_keys=True))}
for k in ('imports','exports'):assert all(rows[m][k]==rows['old'][k]for m in modes)
pairs={}
for a,b in [('old','off'),('reference','on')]:
 x,y=rows[a],rows[b]
 assert x['nativePassed']==y['nativePassed'] and x['actualNative104SHA']==y['actualNative104SHA'] and x['wasmFixtures']==y['wasmFixtures']
 assert (P[a]/'native-parity.txt').read_bytes()==(P[b]/'native-parity.txt').read_bytes()
 pairs[a+'-'+b]={'native104ByteEqual':True,'actualWasmSixCasesEqual':True,'actualABIEqual':True,'allExecutableSectionEqual':x['wasmSections'].get(10)==y['wasmSections'].get(10),'entireWasmEqual':x['wasmSHA']==y['wasmSHA'],'changedWasmSections':sorted(i for i in set(x['wasmSections'])|set(y['wasmSections']) if x['wasmSections'].get(i)!=y['wasmSections'].get(i))}
assert rows['old']['wasmFixtures'][0]['actualGerminated'] is False and rows['reference']['wasmFixtures'][0]['actualGerminated'] is True
(B/'summary.json').write_text(json.dumps({'source':os.environ['GITHUB_SHA'],'masterBase':base,'actualPriorActiveReference':ref,'featureOnlyExplicitOptIn':'carried-visible-seed','unchangedDefaultBehaviorProvenByOriginalNativeAndWasm':True,'actualIndependentOptInProof':True,'notDefaultEcologyImprovement':True,'noDeployment':True,'pairs':pairs,'modes':rows},indent=2,sort_keys=True)+'\n')
