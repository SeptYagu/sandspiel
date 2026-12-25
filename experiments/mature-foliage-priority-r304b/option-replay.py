"""Read-only optional-source proof, independent of the new six ordinary fields."""
from pathlib import Path
import json,hashlib,os,difflib,struct,runpy
P=Path('proof-option-summary');SRC='457143efb0dd5cfbc080abf7fe1e5fe2b1f6b557';TREE='8aef7596d5b92be0dda832123de7ac2ca48dd0d1';BASE='16654dfd8c15b3325cb6ade18f3d31e8762a1f9e';DIRECT='e7512c735606cfb09571598bc6275bbeedb38203';WF='06ddcee7a649600a66b5cbfbb3e7240f9bbc03eb';REPLAY=os.environ['GITHUB_SHA']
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
# Immutable member locks from each original artifact ZIP, independently
# matched before this read-only evidence replay; no compiler is invoked.
locks=read(Path(__file__).with_name('artifact-lock.json'))
for directory,expected in locks.items():assert files(Path(directory))==expected,directory
off=Path('new-off-proof');on=Path('new-on-proof');direct=Path('old-direct-proof');oldsrc=Path('.old-source/crate/src/fauna.rs').read_text()
assert(off/'source').read_text().splitlines()==[WF,SRC,TREE,BASE]
assert(on/'source').read_text().splitlines()==[WF,SRC,TREE,BASE,'on']
assert(direct/'source').read_text().splitlines()[1]==DIRECT
for d in(off,on,direct):seal(d)
assert(off/'verified.txt').is_file()and(direct/'verified.txt').is_file()
assert(off/'fauna.rs').read_bytes()==(on/'fauna.rs').read_bytes()
assert(off/'Cargo.toml').read_bytes()==(on/'Cargo.toml').read_bytes()
source=(off/'fauna.rs').read_text();directsrc=(direct/'fauna.rs').read_text()
def runtime(s):return s[:s.index('#[cfg(test)]\nmod tests {')]
block='''// Only charge living foliage the energy actually received; the
        // original consumer cap and real water/mineral transfer are unchanged.
        #[cfg(feature="grazing-capacity-conservation")]
        let bite=24u8.min(100u8.saturating_sub(a.ra));
        #[cfg(not(feature="grazing-capacity-conservation"))]
        let bite=24;'''
assert runtime(source).count(block)==1
assert runtime(source).replace(block,'let bite=24;')==runtime(oldsrc)
assert runtime(source).replace(block,block.split('        #[cfg(feature="grazing-capacity-conservation")]')[0]+'        let bite=24u8.min(100u8.saturating_sub(a.ra));')==runtime(directsrc)
toml=(off/'Cargo.toml').read_text();assert toml.replace('# Explicit opt-in intact foliage capacity; the ecological default is unchanged.\ngrazing-capacity-conservation = []\n','')==Path('.old-source/crate/Cargo.toml').read_text()
old=wasmfile(Path('v310-dist'));new=wasmfile(Path('new-off-dist'));directwasm=wasmfile(Path('old-direct-dist'));onwasm=on/'actual.wasm'
assert sha(old.read_bytes())=='706e6c974c4821a9cdd3c24d18b27005c9128308167e579ddcf52b3cecdc98a6'
ob=read(off/'actual-production-foliage-capacity.json');nb=read(on/'actual-wasm-boundary.json');db=read(direct/'actual-production-foliage-capacity.json')
assert ob['mode']=='off'and ob['exactABIMatched']and all(r['actualRetainedEnergy']==0 for r in ob['rows'])
assert nb['mode']=='on'and nb['exactABIMatched']and sum(r['actualRetainedEnergy']>0 for r in nb['rows'])==9
assert nb['rows']==db['rows']
assert ob['oldWasmSHA']==nb['oldWasmSHA']==sha(old.read_bytes())and ob['newWasmSHA']==sha(new.read_bytes())and nb['newWasmSHA']==sha(onwasm.read_bytes())and db['newWasmSHA']==sha(directwasm.read_bytes())
oldlife=Path('v310-life');newlife=Path('new-off-life')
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
assert (on/'native-parity.txt').read_bytes()==(on/'direct-native-parity.txt').read_bytes()
assert 'grazing_capacity_option_preserves_legacy_and_limits_only_actual_consumption ... ok'in(on/'native-full.log').read_text()and'grazing_capacity_option_preserves_legacy_and_limits_only_actual_consumption ... ok'in(off/'native-ecology.log').read_text()
e0=diagnose(old.read_bytes(),new.read_bytes(),oldsrc,source);e1=runpy.run_path(str(Path(__file__).with_name('relocation-verify.py')))['verify'](directwasm.read_bytes(),onwasm.read_bytes(),directsrc,source)
(P/'summary.json').write_text(json.dumps({'source':SRC,'tree':TREE,'originalWorkflowHead':WF,'verificationWorkflowHead':REPLAY,'originalRun':51754488213,'originalRunConclusion':'failure','originalStrictSummaryJob':160006046393,'originalStrictSummaryFailure':'non-data executable section differs, 6','originalDecodedFailureLogSHA':'5d0fde027c665682c5db2b43ec267f2337b65e3b797c57dd62b6512c189910dd','exactPriorDirectSource':DIRECT,'defaultPhysicalStatesEqualV310':physical,'defaultOFFOriginalCompleteFormalPassed':True,'actualOptionalONBoundarySameAsPriorDirect':True,'actualOFFBoundarySameAsV310':True,'oldAndONBinaryProjection':e1,'oldAndOFFBinaryProjection':e0,'noDeployment':True},indent=2,sort_keys=True)+'\n')
