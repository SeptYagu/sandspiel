"""Actual paired independent source mode proof; no production writes or doubled ordinary field runs."""
import hashlib,json,re,sys,os
from pathlib import Path
A,B=map(Path,sys.argv[1:]);modes=('old','off','reference','on');L=json.loads(Path(__file__).with_name('prior-mode-lock.json').read_text());prior='bf55ff10037f1c8585c09df5fcbec2cb1787bb8e'
D=lambda b:hashlib.sha256(b).hexdigest()
def blob(p):
 b=p.read_bytes();return hashlib.sha1(b'blob '+str(len(b)).encode()+b'\0'+b).hexdigest()
def seal(p):
 m={n.removeprefix('./'):h for h,n in (x.split('  ',1)for x in (p/'evidence.sha256').read_text().splitlines())}
 assert set(m)=={x.relative_to(p).as_posix()for x in p.rglob('*')if x.is_file()}-{'evidence.sha256'}
 assert all(D((p/n).read_bytes())==h for n,h in m.items());return m
def sections(b):
 assert b[:8]==b'\0asm\1\0\0\0';i=8;r={}
 def num():
  nonlocal i
  v=0;s=0
  while True:
   x=b[i];i+=1;v|=(x&127)<<s;s+=7
   if x<128:return v
 while i<len(b):
  k=b[i];i+=1;l=num();v=b[i:i+l];i+=l;assert len(v)==l
  if k:assert k not in r;r[k]=dict(bytes=l,sha256=D(v))
 assert i==len(b);return r
base='01f8c764a9173f761471e63532b999fafbbb6e50';ref='9860b1944930b17bf220cc165407e2491a7a7808';opt='8956b80ef63b25a28d56d2c345ff95e5d166c5b1'
tree={'old':'faca855b665f7d79cede2525c017ca23e4cf1025','reference':'2ad19f6c40cfd208984272b92b94da032c935585','off':'d90d88551bb9bcb2d82befb007393e1e4b59a28e','on':'d90d88551bb9bcb2d82befb007393e1e4b59a28e'}
bot={'old':'8b03290c7771d85b931ec545c415339787b56234','reference':'3c88286b81ab324537f3b886ff212988b27926dd','off':'6b209108893616e51355844171ee7edfe9ac6f1d','on':'6b209108893616e51355844171ee7edfe9ac6f1d'}
life={'old':'361297253d4f84ad3a357f67e83bb9c2f5370219','reference':'3bf94c928cb6d19f3425dded1bea6a0c9453bfa4','off':'7db64f242ab86fe99ab4f25fad1bfa9be9e28801','on':'7db64f242ab86fe99ab4f25fad1bfa9be9e28801'}
R={}
for m in modes:
 p=A/('r294-option-mode-'+m);assert seal(p)==L[m]['originalMembers'];assert (p/'source').read_text().splitlines()==L[m]['sourceLines']==[prior,base if m=='old'else ref if m=='reference'else opt,tree[m],m]
 assert blob(p/'botany.rs')==bot[m] and blob(p/'lifetime.rs')==life[m] and blob(p/'lib.rs')=='28eb8e2a7c4b2f9fff2b55ad94d6393591e25407'
 assert blob(p/'Cargo.toml')==('8f5105615df08e5f315cffdf7c9a6a62ff3fbea1' if m in ('old','reference')else 'da0ffafe377948f2bf9a09a385d940e4739d2e4a')
 assert D((p/'Cargo.lock').read_bytes())=='d9da96469540b2ca4a8849c567ef226e497addfd6c091976cdddef195b525dff'
 active=m in ('reference','on');native=(p/'native-full.log').read_text();assert re.search(rf'^test result: ok\.\s+{193 if active else 192} passed; 0 failed;',native,re.M)
 if active:assert 'test result: ok. 1 passed; 0 failed' in (p/'native-targeted.log').read_text()
 else:assert 'Reviewed native checkpoints match' in (p/'default-native-review.log').read_text()
 if m=='on':assert re.search(r'^test result: ok\..*0 failed;', (p/'combined-native.log').read_text(),re.M)
 parity=(p/'native-parity.txt').read_bytes();assert len(parity.splitlines())==104
 f=json.loads((B/(m+'.json')).read_bytes());assert f['mode']==m and f['active']==active
 assert len(f['results'])==6 and sum(r['moved']for r in f['results'])==(3 if active else 0)
 wasm=(p/'actual.wasm').read_bytes();R[m]={'nativePassed':193 if active else 192,'native104SHA':D(parity),'wasmSHA':D(wasm),'sections':sections(wasm),'imports':sorted(f['imports'],key=lambda q:json.dumps(q,sort_keys=True)),'exports':sorted(f['exports'],key=lambda q:json.dumps(q,sort_keys=True)),'fixtures':f['results']}
for k in ('imports','exports'):assert all(R[m][k]==R['old'][k]for m in modes)
pairs={}
for a,b in [('old','off'),('reference','on')]:
 x,y=R[a],R[b];assert x['native104SHA']==y['native104SHA'] and x['fixtures']==y['fixtures'] and x['nativePassed']==y['nativePassed']
 pairs[a+'-'+b]={'native104ByteEqual':True,'actualWasmSixCasesEqual':True,'ABIEqual':True,'executableCodeSectionEqual':x['sections'][10]==y['sections'][10],'entireWasmEqual':x['wasmSHA']==y['wasmSHA'],'changedSections':sorted(k for k in set(x['sections'])|set(y['sections'])if x['sections'].get(k)!=y['sections'].get(k))}
(B/'summary.json').write_text(json.dumps({'source':os.environ['GITHUB_SHA'],'originalCompileWorkflow':prior,'originalCompileRun':51698656239,'originalModeFiles':L,'correctedFixtureSHA':D(Path(__file__).with_name('fixture.cjs').read_bytes()),'newCompilation':False,'exactOptionalSource':opt,'activeReference':ref,'baseline':base,'defaultOff':True,'noDeployment':True,'pairs':pairs,'modes':R},indent=2,sort_keys=True)+'\n')
