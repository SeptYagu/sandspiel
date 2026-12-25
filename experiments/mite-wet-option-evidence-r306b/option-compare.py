"""Read-only optional-source proof, independent of the new six ordinary fields."""
from pathlib import Path
import json,hashlib,os,difflib,struct
P=Path('proof-option-summary');SRC='5cb81060dec156b9c3192f00fdd579b1a1d6621c';TREE='826e480b79b182483c8b572a928661675d4957f6';BASE='457143efb0dd5cfbc080abf7fe1e5fe2b1f6b557';WF=os.environ['GITHUB_SHA'];OLDWF='b9e55346f127148a42388e19d25cf4448476baf7'
sha=lambda b:hashlib.sha256(b).hexdigest()
read=lambda p:json.loads(p.read_bytes())
def files(d):return {f.relative_to(d).as_posix():sha(f.read_bytes())for f in d.rglob('*')if f.is_file()}
def seal(d):
 m=files(d);manifest={n:h for h,n in(l.split('  ./',1)for l in(d/'evidence.sha256').read_text().splitlines())};assert{k:v for k,v in m.items()if k!='evidence.sha256'}==manifest;return m
def wasmfile(d):
 p=list(d.glob('*.module.wasm'));assert len(p)==1;return p[0]
def leb(b,p,signed=False):
 v=0;shift=0
 while True:
  q=b[p];p+=1;v|=(q&127)<<shift;shift+=7
  if not q&128:
   if signed and q&64:v-=1<<shift
   return v,p
def sections(b):
 assert b[:8]==b'\0asm\1\0\0\0';p=8;d={}
 while p<len(b):
  k=b[p];p+=1;n,p=leb(b,p);x=b[p:p+n];p+=n
  if k!=0:assert k not in d;d[k]=x
 assert p==len(b);return d
def segments(data):
 n,p=leb(data,0);out=[]
 for _ in range(n):
  f,p=leb(data,p);assert f in(0,2)
  if f==2:m,p=leb(data,p);assert m==0
  assert data[p]==0x41;p+=1;offset,p=leb(data,p,True);assert data[p]==0x0b;p+=1;n,p=leb(data,p)
  out.append((offset,data[p:p+n]));p+=n
 assert p==len(data);return out
def diagnose(oldwasm,newwasm,oldsource,newsource):
 a,b=sections(oldwasm),sections(newwasm);assert set(a)==set(b)
 for k in a:
  if k!=11:assert a[k]==b[k],('non-data executable section differs',k)
 mapping={}
 A=oldsource.splitlines();B=newsource.splitlines()
 for i,j,n in difflib.SequenceMatcher(None,A,B,autojunk=False).get_matching_blocks():
  for k in range(n):mapping[i+k+1]=j+k+1
 old=segments(a[11]);new=segments(b[11]);assert len(old)==len(new)
 result=[];changed=0
 for (address,x),(newaddr,y)in zip(old,new):
  assert address==newaddr and len(x)==len(y)
  diff={i for i,(p,q)in enumerate(zip(x,y))if p!=q};changed+=len(diff);covered=set()
  # A static Rust Location is file pointer, string length, line and column.
  # Only line numbers of source lines proven identical by exact source mapping
  # may differ. File path bytes, pointer, column and all other data stay exact.
  for i in range((-address)%4,len(x)-15,4):
   if not any(i+8<=j<i+12 for j in diff):continue
   po,ln,line,col=struct.unpack_from('<IIII',x,i);pn,nl,nline,ncol=struct.unpack_from('<IIII',y,i)
   if (po,ln,col)!=(pn,nl,ncol)or mapping.get(line)!=nline:continue
   name=None
   for start,mem in old:
    if start<=po and po+ln<=start+len(mem):name=mem[po-start:po-start+ln];break
   if name is None or not name.endswith(b'fauna.rs'):continue
   if x[i:i+8]!=y[i:i+8]or x[i+12:i+16]!=y[i+12:i+16]:continue
   dd=diff&set(range(i+8,i+12))
   if dd:covered|=dd;result.append({'memoryLocation':address+i,'sourcePath':name.decode(),'oldLine':line,'newLine':nline,'column':col,'changedBytes':len(dd)})
  assert diff==covered,{'unclassifiedDataByteOffsets':sorted(diff-covered)[:100],'count':len(diff-covered),'segment':address,'mappedLocations':result}
 return {'oldWasmSHA':sha(oldwasm),'newWasmSHA':sha(newwasm),'executableSectionCodeSHA':sha(a[10]),'allNonCustomNonDataSectionsExactlyEqual':True,'changedDataBytes':changed,'onlyExactMappedFaunaRustDiagnosticLineNumbersDiffer':True,'mappedLocations':result}
off=Path('new-off-proof');on=Path('new-on-proof');oldsrc=Path('.old-source/crate/src/fauna.rs').read_text()
assert(off/'source').read_text().splitlines()==[OLDWF,SRC,TREE,BASE]
assert(on/'source').read_text().splitlines()==[WF,SRC,TREE,BASE,'on']
oldon=Path('old-on-proof')
for d in(off,on,oldon):seal(d)
assert (oldon/'source').read_text().splitlines()==[OLDWF,SRC,TREE,BASE,'on']
assert sha((oldon/'evidence.sha256').read_bytes())=='06f868d561fffd03903d00952304f4507a05fa1d0b090d99933a54c37734dcf7'
oldlog=(oldon/'native-full.log').read_text()
assert 'test result: FAILED. 194 passed; 1 failed; 21 ignored'in oldlog
assert [x for x in oldlog.splitlines()if x.startswith('test ')and x.endswith(' ... FAILED')]==['test replay::native_replay ... FAILED']
assert [x for x in oldlog.splitlines()if x.startswith('MITE_SATIETY_REAL_CASE ')]==(on/'native-satiety.log').read_text().splitlines()
assert [x for x in oldlog.splitlines()if x.startswith('ENGINE_PARITY ')]==(on/'original-93-parity.txt').read_text().splitlines()
parity=read(on/'actual-wasm-parity.json')
assert parity['actualNativeWasmParity']==104 and parity['actualBrushDebitsAndUndo']
assert parity['actualRows']==(on/'native-parity.txt').read_text().splitlines()
assert len(parity['actualRows'])==104 and len((on/'original-93-parity.txt').read_text().splitlines())==64 and len((on/'remaining-parity.txt').read_text().splitlines())==40
assert (on/'original-93-parity.txt').read_bytes()+(on/'remaining-parity.txt').read_bytes()==(on/'native-parity.txt').read_bytes()

assert(off/'verified.txt').is_file()
assert(off/'fauna.rs').read_bytes()==(on/'fauna.rs').read_bytes()
assert(off/'Cargo.toml').read_bytes()==(on/'Cargo.toml').read_bytes()
source=(off/'fauna.rs').read_text()
gitblob=lambda x:hashlib.sha1(('blob '+str(len(x))+'\0').encode()+x).hexdigest()
assert gitblob((off/'fauna.rs').read_bytes())=='884f0bcba3d7c3d544c904dbe7b55b98d7259e63'
assert gitblob((off/'Cargo.toml').read_bytes())=='5ac1add7877c4a4396921fcf79612f8ff25e566f'
def runtime(s):return s[:s.index('#[cfg(test)]\nmod tests {')]
block='''    // The independently measured hydrated-sated arm changes deliberate
    // pursuit only; original feeding, thirst, wandering and brood remain.
    #[cfg(feature="mite-sated-wet-foraging")]
    let pursue=pursue&&!(c.species==Species::Mite&&!hungry&&water(a.rb)>0);
'''
assert runtime(source).count(block)==1 and runtime(source).replace(block,'')==runtime(oldsrc)
toml=(off/'Cargo.toml').read_text()
assert toml.replace('# Explicit opt-in: hydrated satiated mites do not deliberately seek food.\nmite-sated-wet-foraging = []\n','')==Path('.old-source/crate/Cargo.toml').read_text()
old=wasmfile(Path('v311-dist'));new=wasmfile(Path('new-off-dist'));onwasm=on/'actual.wasm'
assert sha(old.read_bytes())=='f17b99013bd65e0277073a53fcd4090d8a7ba6ef098676436cd91d86b21ef24a'
ob=read(off/'actual-wet-satiety-boundary.json');nb=read(on/'actual-wasm-boundary.json')
assert ob['mode']=='off'and ob['exactABIMatched']and len(ob['rows'])==40 and all(r['actualUnchangedAllEight']for r in ob['rows'])
assert nb['mode']=='on'and nb['exactABIMatched']and len(nb['rows'])==40 and nb['actualChangedWetSatedPositions']>0
assert all(r['actualUnchangedAllEight']for r in nb['rows']if r['case']!='wet-sated')
assert ob['oldWasmSHA']==nb['oldWasmSHA']==sha(old.read_bytes())and ob['newWasmSHA']==sha(new.read_bytes())and nb['newWasmSHA']==sha(onwasm.read_bytes())
def native(d):
 a=[json.loads(x[len('MITE_SATIETY_REAL_CASE '):])for x in(d/'native-satiety.log').read_text().splitlines()if x.startswith('MITE_SATIETY_REAL_CASE ')]
 assert len(a)==40;return {(x['seed'],x['case']):x for x in a}
a,b=native(off),native(on);assert a.keys()==b.keys();changed=0
for k in a:
 x,y=a[k],b[k];assert x['material']==y['material']
 if x['case']=='wet-sated':
  assert x['target']==1 and y['target']==0
  changed+=x['cells']!=y['cells']
 else:assert x==y,k
assert changed>0
oldlife=Path('v311-life');newlife=Path('new-off-life')
assert set(files(oldlife))==set(files(newlife))
physical=0
for season in sorted(d for d in oldlife.iterdir()if d.is_dir()):
 prev=[None,None]
 for i in range(7):
  x=read(season/f'{i}.json');y=read(newlife/season.name/f'{i}.json')
  assert x['run']['sha']==BASE and y['run']['sha']==SRC
  for z,d,idx in[(x,season,0),(y,newlife/season.name,1)]:
   if i==0:prev[idx]=z['run']['initial']
   assert z['previous']==prev[idx]and z['index']==i
   prev[idx]=sha((d/f'{i}.json').read_bytes());assert prev[idx]==(d/f'{i}.sha256').read_text().strip()
  assert {k:v for k,v in x['run'].items()if k!='sha'}=={k:v for k,v in y['run'].items()if k!='sha'}
  assert x['state']==y['state'];physical+=1
 assert (season/'limits.json').read_bytes()==(newlife/season.name/'limits.json').read_bytes()
assert physical==280
assert(oldlife/'cohorts.csv').read_bytes()==(newlife/'cohorts.csv').read_bytes()and(oldlife/'timeline.csv').read_bytes()==(newlife/'timeline.csv').read_bytes()
proj=diagnose(old.read_bytes(),new.read_bytes(),oldsrc,source)
(P/'summary.json').write_text(json.dumps({'source':SRC,'tree':TREE,'workflowHead':WF,'originalIndependentPreflightWorkflowHead':OLDWF,'originalIntentionalONFixedDefaultReplayFailurePreserved':True,'actualIntentionalOnNativeWasmParity':104,'previousNativeParityReused':64,'newNativeParitySamples':40,'defaultPhysicalStatesEqualV311':physical,'defaultOFFOriginalCompleteFormalPassed':True,'actualNativeCases':40,'actualChangedWetSatedNativeCases':changed,'unchangedOtherNativeCases':32,'actualWasmCases':40,'actualChangedWetSatedWasmCases':nb['actualChangedWetSatedPositions'],'unchangedOtherWasmCases':32,'oldAndOFFBinaryProjection':proj,'noDeployment':True},indent=2,sort_keys=True)+'\n')
