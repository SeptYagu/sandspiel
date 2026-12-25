"""Independent actual default-OFF original chain, exact optional ON and no-default proof."""
from pathlib import Path
import json,hashlib,os,difflib,struct
sha=lambda b:hashlib.sha256(b).hexdigest()
read=lambda p:json.loads(p.read_bytes())
def files(d):return {f.relative_to(d).as_posix():sha(f.read_bytes())for f in d.rglob('*')if f.is_file()}
def seal(d):
 m=files(d);manifest={n.removeprefix('./'):h for h,n in(l.split('  ',1)for l in(d/'evidence.sha256').read_text().splitlines())}
 assert{k:v for k,v in m.items()if k!='evidence.sha256'}==manifest;return m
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
   if name is None or not name.endswith(b'species.rs'):continue
   if x[i:i+8]!=y[i:i+8]or x[i+12:i+16]!=y[i+12:i+16]:continue
   dd=diff&set(range(i+8,i+12))
   if dd:covered|=dd;result.append({'memoryLocation':address+i,'sourcePath':name.decode(),'oldLine':line,'newLine':nline,'column':col,'changedBytes':len(dd)})
  assert diff==covered,{'unclassifiedDataByteOffsets':sorted(diff-covered)[:100],'count':len(diff-covered),'segment':address,'mappedLocations':result}
 return {'oldWasmSHA':sha(oldwasm),'newWasmSHA':sha(newwasm),'executableSectionCodeSHA':sha(a[10]),'allNonCustomNonDataSectionsExactlyEqual':True,'changedDataBytes':changed,'onlyExactMappedSpeciesRustDiagnosticLineNumbersDiffer':True,'mappedLocations':result}
P=Path('proof-option-summary');SRC='12d2434678dbd2cefd65f52856a7c9ed2c05b459';TREE='324d263c82726897045c9dfaa5e1279104970e4d';BASE='f45d22c12864417bfb07dfbb4140eed3c09a8f0b';WF=os.environ['GITHUB_SHA']
off=Path('new-off-proof');on=Path('new-on-proof')
for d in (off,on):seal(d)
assert (off/'source').read_text().splitlines()==[WF,SRC,TREE,BASE]
assert (on/'source').read_text().splitlines()==[WF,SRC,TREE,BASE,'on']
assert (off/'species.rs').read_bytes()==(on/'species.rs').read_bytes()
assert (off/'Cargo.toml').read_bytes()==(on/'Cargo.toml').read_bytes()
gitblob=lambda x:hashlib.sha1(('blob '+str(len(x))+'\0').encode()+x).hexdigest()
assert gitblob((off/'species.rs').read_bytes())=='84bdfd51f2ad7307cf785a3f632108f54eeaed4a'
assert gitblob((off/'Cargo.toml').read_bytes())=='efa564b89b09f98ffcde779121f052171300d2a4'
oldsource=Path('.old-source/crate/src/species.rs').read_text();newsource=(off/'species.rs').read_text()
oldruntime=oldsource
newruntime=newsource
feature='#[cfg(feature="seed-open-side-clearance")]'
helper_start=newruntime.index('// A smaller effective seed collision')
helper_end=newruntime.index('pub fn update_seed',helper_start)
helper=newruntime[helper_start:helper_end]
call='    #[cfg(feature="seed-open-side-clearance")]\n    if cell.species==Species::Seed&&below==Species::Seed&&release_blocked_seed_side(cell,&mut api){return;}\n'
newruntime=newruntime.split('\n#[cfg(all(test,feature="seed-open-side-clearance"))]\n',1)[0]
assert newruntime.replace(helper,'').replace(call,'').rstrip()==oldruntime.rstrip()
newcargo=(off/'Cargo.toml').read_text()
oldcargo=Path('.old-source/crate/Cargo.toml').read_text()
diff=list(difflib.ndiff(oldcargo.splitlines(),newcargo.splitlines()))
assert not any(x.startswith('- ')for x in diff)
assert len([x for x in diff if x.startswith('+ ')])==2 and '+ seed-open-side-clearance = []' in diff
import tomllib
d=tomllib.loads(newcargo);assert d['features']['seed-open-side-clearance']==[] and 'seed-open-side-clearance' not in d['features']['default']
assert (off/'verified.txt').is_file() and (off/'actual-build-commit.txt').read_text().strip()==SRC
oldwasm=wasmfile(Path('old-public-dist'));newwasm=wasmfile(Path('new-off-dist'));onwasm=on/'actual.wasm'
assert sha(oldwasm.read_bytes())=='36c078caed3937b6fb9be0949dcf26800f8fbe24a978b086261fd0ef89fe9dbd'
physical=0
oldlife=Path('old-life');newlife=Path('new-off-life')
assert set(files(oldlife))==set(files(newlife))
for season in sorted(d for d in oldlife.iterdir()if d.is_dir()):
 prev=[None,None]
 for i in range(7):
  x=read(season/f'{i}.json');y=read(newlife/season.name/f'{i}.json')
  assert x['run']['sha']==BASE and y['run']['sha']==SRC
  for z,d,idx in [(x,season,0),(y,newlife/season.name,1)]:
   if i==0:prev[idx]=z['run']['initial']
   assert z['previous']==prev[idx]and z['index']==i
   prev[idx]=sha((d/f'{i}.json').read_bytes());assert prev[idx]==(d/f'{i}.sha256').read_text().strip()
  assert {k:v for k,v in x['run'].items()if k!='sha'}=={k:v for k,v in y['run'].items()if k!='sha'}
  assert x['state']==y['state'];physical+=1
 assert (season/'limits.json').read_bytes()==(newlife/season.name/'limits.json').read_bytes()
assert physical==280 and (oldlife/'cohorts.csv').read_bytes()==(newlife/'cohorts.csv').read_bytes() and (oldlife/'timeline.csv').read_bytes()==(newlife/'timeline.csv').read_bytes()
a,b=read(off/'actual-wasm-boundaries.json'),read(on/'actual-wasm-boundaries.json')
assert a['policy']=='off' and b['policy']=='on' and a['actualABIMatches'] and b['actualABIMatches']
assert (a['actualNativeFullEngineWasmEqual'],a['actualWholeSeedSideMoves'],a['actualOtherCasesNeutral'])==(88,0,88)
assert (b['actualNativeFullEngineWasmEqual'],b['actualWholeSeedSideMoves'],b['actualOtherCasesNeutral'])==(88,40,48)
assert a['oldWasmSHA']==b['oldWasmSHA']==sha(oldwasm.read_bytes())and a['newWasmSHA']==sha(newwasm.read_bytes())and b['newWasmSHA']==sha(onwasm.read_bytes())
assert all(r['actualWholeStateEqual']for r in a['rows'])
assert all(r['actualWholeStateEqual']==(r['mode']not in(0,1,2,7,10))for r in b['rows'])
native={'actualOFFNativeFullEngineControls':88,'actualONNativeFullEngineControls':88,'actualONDirectNativeControls':11,'actualONWholeSideMoves':40,'actualOtherCasesNeutral':48}
onout=read(on/'native-outcome.json');assert onout['actualNoOtherOriginalTestsFailed'] and onout['actualOriginalFailedTests'] in ([],['replay::native_replay'])
p=read(on/'actual-wasm-parity.json');assert p['actualNativeWasmParity']==104 and p['actualRows']==(on/'native-parity.txt').read_text().splitlines() and p['actualBrushDebitsAndUndo']
proj=diagnose(oldwasm.read_bytes(),newwasm.read_bytes(),oldsource,newsource)
(P/'summary.json').write_text(json.dumps({'source':SRC,'tree':TREE,'workflowHead':WF,
 'actualExactlySameDefault280PhysicalStatesAndWholeCohortTimeline':physical,'actualCompleteOriginalDefaultOFFNonPublicationGatesPassed':True,
 'actualNativeBoundaryComparison':native,'actualONOriginalNativeOutcome':onout,'actualNativeWasmONParity':104,
 'actualOldOFFWasm':proj,'actualWasmBoundaries':[a,b],'noDeployment':True},indent=2,sort_keys=True)+'\n')
