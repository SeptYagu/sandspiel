#!/usr/bin/env python3
"""Re-evaluate two existing immutable R362/R362b CI artifacts, without rebuilding or modifying any original input."""
import hashlib,json,re,subprocess,os,shutil
from pathlib import Path
ROOT=Path.cwd()
O=ROOT/'original-r362';D=ROOT/'original-r362b';E=ROOT/'evidence'
W=ROOT/'derived';P=W/'proof'
E.mkdir(exist_ok=True);P.mkdir(parents=True,exist_ok=True)
def sha(p):return hashlib.sha256(p.read_bytes()).hexdigest()
def verify(p,expected):
    m=p/'evidence.sha256'
    assert sha(m)==expected
    subprocess.run(['sha256sum','--strict','--check','evidence.sha256'],cwd=p,check=True)
    listed={l.split(maxsplit=1)[1].removeprefix('./') for l in m.read_text().splitlines()}
    assert listed=={q.relative_to(p).as_posix() for q in p.rglob('*') if q.is_file() and q!=m}
verify(O,'061c155292708f58a17ef51dd732f5d29fe1e0bffb0c556d04d19dc30aab6b6b')
verify(D,'c351e7ade081315deadbd27d76d6d83066dbb8bcb6392e5f63dd2aaf63ae5e4e')
oldhead='b46c254cb4f71d7861210bead1244a2f5bd63e22'
diagnostichead='125ef763c231d641005156e8d460c12a9b7a186f'
src='9e82b34603d8d1a3c6c59276a8072363b79a1c71'
tree='9368e1352c46e11f51b6ff4ac2ea6359af85951b'
base='487829c2306577b865e9ca0add3657da7ddad113'
assert (O/'source').read_text().splitlines()==[oldhead,src,tree,base]
assert (D/'source').read_text().splitlines()==[diagnostichead,src,tree,base]
assert (D/'original-failed-source').read_bytes()==(O/'source').read_bytes()
assert (D/'original-failed-evidence.sha256').read_bytes()==(O/'evidence.sha256').read_bytes()
assert sha(O/'off.wasm')=='54ac91cbebdc62ab6a2ecf2e26cde2e1f0211aa82f61d61fd669a6273dd610c0'
assert sha(O/'on.wasm')=='3d1af0601c64fe44f10e72871207ad93d9d9fc9decd68a296cd5ab884771bcab'
assert sha(D/'Cargo.lock')==sha(O/'Cargo.lock')=='a70fee1f7582c1e1be6b099a11bc65d85bbaedac690da15b8034f067a23befdd'
assert 'test result: FAILED. 200 passed; 2 failed; 21 ignored' in (O/'on-native-full.log').read_text()
assert 'DROUGHT remaining=38 peak=74' in (O/'on-native-full.log').read_text()
assert all(not (D/n).exists() for n in ['on-actual-complete-wasm-parity.json','actual-wet-mineral-mode-proof.json','summary.json'])
spec=[
 (D,'off-drought.log','R362B_ACTUAL_DROUGHT','scenarios::r362b_actual_full_drought_and_strict_zero_water_receipt',1,1),
 (D,'on-drought.log','R362B_ACTUAL_DROUGHT','scenarios::r362b_actual_full_drought_and_strict_zero_water_receipt',1,1),
 (D,'off-full-tick.log','R355_OPTIONAL_FULL_ENGINE','soil::r355_optional_full_engine_real_wet_mineral',480,1),
 (D,'on-full-tick.log','R355_OPTIONAL_FULL_ENGINE','soil::r355_optional_full_engine_real_wet_mineral',480,1),
 (D,'on-complete-native-parity.log','ENGINE_PARITY','replay::r362b_actual_on_replay_all_modes_readonly_receipt',104,1),
 (O,'off-direct.log','R355_OPTIONAL_MODE_ROW','soil::r355_optional_wet_vertical_paid_boundaries',480,1),
 (O,'on-native-full.log','R355_OPTIONAL_MODE_ROW',None,480,0)]
records=[]
for folder,n,tag,status,count,expected_prefixes in spec:
    b=(folder/n).read_bytes();lines=b.decode().splitlines(keepends=True)
    prefix='test '+status+' ... ' if status else None
    hits=[];old_count=0;changed=[];r=[]
    for i,line in enumerate(lines):
        if line.startswith(tag+' '):old_count+=1;hits.append(line.rstrip('\r\n'))
        elif tag+' ' in line:
            assert prefix and line.startswith(prefix+tag+' '),(n,i,line[:120])
            line=line[len(prefix):];hits.append(line.rstrip('\r\n'));changed.append(i+1)
        r.append(line)
    assert len(hits)==count and len(changed)==expected_prefixes and old_count==count-expected_prefixes
    for item in hits:
        if tag=='ENGINE_PARITY':
            assert re.fullmatch(r'ENGINE_PARITY (93|300|450) [0-9]+ [a-f0-9]{64} [a-f0-9]{64} [0-9]+ [0-9]+',item)
        else:assert isinstance(json.loads(item[len(tag)+1:]),dict)
    output=P/n;output.write_bytes(''.join(r).encode())
    records.append({'raw':folder.name+'/'+n,'rawSHA256':sha(folder/n),'derivedSHA256':sha(output),'actualTag':tag,'checkedRecords':count,'exactPrefixRemoved':prefix if changed else None,'changedOriginalOneBasedLineNumbers':changed,'allOtherBytesAndRecordOrderUnchanged':True})
actualOld=[l for l in (O/'on-native-full.log').read_text().splitlines() if l.startswith('ENGINE_PARITY ')]
actualNew=[l for l in (P/'on-complete-native-parity.log').read_text().splitlines() if l.startswith('ENGINE_PARITY ')]
assert len(actualOld)==64 and len(actualNew)==104 and actualNew[:64]==actualOld
for n in ['source','original-failed-source','original-failed-evidence.sha256']:shutil.copyfile(D/n,P/n)
CHECK=ROOT/'experiments/wet-mineral-option-r362'
DREVIEW=ROOT/'experiments/wet-mineral-option-r362b/review.py'
def gitblob(p):return hashlib.sha1(f'blob {p.stat().st_size}\0'.encode()+p.read_bytes()).hexdigest()
assert gitblob(CHECK/'on-parity.cjs')=='764b3dcb267ae3ab5f686849d1fb4a101d28c6a6'
assert gitblob(CHECK/'modes.cjs')=='fb90480e50dd8ade04d77523f5f961202dcde2d2'
assert gitblob(DREVIEW)=='c2e83580a59058945e225e13bf96ed7c4d66b4cd'
r={'actualOriginalSource':src,'actualOriginalTree':tree,'actualOriginalBase':base,'actualOriginalResearchHead':oldhead,'actualDiagnosticResearchHead':diagnostichead,'actualNewEvidenceOnlyResearchHead':os.environ['GITHUB_SHA'],'originalTwoFailuresBothRetained':True,'actualNative104Prefix64ExactlyEqual':True,'actualNormalizedLogWitnesses':records,'noOriginalArtifactMutationNoNewCompilerOrNativeFields':True,'originalNegativeDroughtThresholdRetained':True}
(E/'normalization.json').write_text(json.dumps(r,indent=2,sort_keys=True)+'\n')
def run(cmd,output):
    with (P/output).open('wb') as f,(E/(output+'.stderr')).open('wb') as err:
        p=subprocess.run(cmd,stdout=f,stderr=err,cwd=W)
    shutil.copyfile(P/output,E/output)
    assert p.returncode==0,(output,p.returncode)
run(['node',str(CHECK/'on-parity.cjs'),str(O/'on.wasm'),str(P/'on-complete-native-parity.log')],'on-actual-complete-wasm-parity.json')
run(['node',str(CHECK/'modes.cjs'),str(O/'off.wasm'),str(O/'on.wasm'),str(P/'off-full-tick.log'),str(P/'on-full-tick.log'),str(P/'off-direct.log'),str(P/'on-native-full.log')],'actual-wet-mineral-mode-proof.json')
subprocess.run(['python3',str(DREVIEW)],cwd=W,check=True)
shutil.copyfile(P/'summary.json',E/'summary.json')
print('R362C ACTUAL immutable WASM comparison 104 and full480 OFF/ON/direct; prior native failures remain.')
