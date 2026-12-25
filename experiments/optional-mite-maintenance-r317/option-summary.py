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
   if name is None or not name.endswith(b'fauna.rs'):continue
   if x[i:i+8]!=y[i:i+8]or x[i+12:i+16]!=y[i+12:i+16]:continue
   dd=diff&set(range(i+8,i+12))
   if dd:covered|=dd;result.append({'memoryLocation':address+i,'sourcePath':name.decode(),'oldLine':line,'newLine':nline,'column':col,'changedBytes':len(dd)})
  assert diff==covered,{'unclassifiedDataByteOffsets':sorted(diff-covered)[:100],'count':len(diff-covered),'segment':address,'mappedLocations':result}
 return {'oldWasmSHA':sha(oldwasm),'newWasmSHA':sha(newwasm),'executableSectionCodeSHA':sha(a[10]),'allNonCustomNonDataSectionsExactlyEqual':True,'changedDataBytes':changed,'onlyExactMappedFaunaRustDiagnosticLineNumbersDiffer':True,'mappedLocations':result}
P=Path('proof-option-summary');SRC='f45d22c12864417bfb07dfbb4140eed3c09a8f0b';TREE='c9f4876c56df788372565469cd5a9c149a1ec559';BASE='e614268410156524599eac1d78f204b9e817d289';WF=os.environ['GITHUB_SHA']
off=Path('new-off-proof');on=Path('new-on-proof')
for d in (off,on):seal(d)
assert (off/'source').read_text().splitlines()==[WF,SRC,TREE,BASE]
assert (on/'source').read_text().splitlines()==[WF,SRC,TREE,BASE,'on']
assert (off/'fauna.rs').read_bytes()==(on/'fauna.rs').read_bytes()
assert (off/'Cargo.toml').read_bytes()==(on/'Cargo.toml').read_bytes()
gitblob=lambda x:hashlib.sha1(('blob '+str(len(x))+'\0').encode()+x).hexdigest()
assert gitblob((off/'fauna.rs').read_bytes())=='61dc3cf05305d5ab5b8f5cb73542f4801026ef99'
assert gitblob((off/'Cargo.toml').read_bytes())=='b6b225f3c8571b2929dc06729f50ee72483c0e24'
oldsource=Path('.old-source/crate/src/fauna.rs').read_text();newsource=(off/'fauna.rs').read_text()
block='''    // The independently measured, opt-in lower mild hydrated Mite debit
    // uses the existing payment clock. No resource or energy is granted.
    #[cfg(feature="mite-mild-hydrated-maintenance")]
    if c.species==Species::Mite && !resting && water(c.rb)>0 &&
        (super::botany::TEMP_MIN..=super::botany::TEMP_MAX).contains(&t) &&
        phase%stride==0 && (phase/stride)%2==0 && cost>=2 {
        cost-=1;
    }
'''
def runtime(s):return s[:s.index('#[cfg(test)]\nmod tests {')]
assert runtime(newsource).count(block)==1 and runtime(newsource).replace(block,'')==runtime(oldsource)
newcargo=(off/'Cargo.toml').read_text()
assert newcargo.replace('# Explicit opt-in: alternate existing mild hydrated Mite maintenance payments cost one less.\nmite-mild-hydrated-maintenance = []\n','')==Path('.old-source/crate/Cargo.toml').read_text()
assert (off/'verified.txt').is_file() and (off/'actual-build-commit.txt').read_text().strip()==SRC
oldwasm=wasmfile(Path('old-public-dist'));newwasm=wasmfile(Path('new-off-dist'));onwasm=on/'actual.wasm'
assert sha(oldwasm.read_bytes())=='f17b99013bd65e0277073a53fcd4090d8a7ba6ef098676436cd91d86b21ef24a'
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
assert (a['actualCases'],a['actualFiniteOneUnitPayments'],a['actualExhaustionDeferred'],a['actualOtherStateNeutral'])==(64,0,0,64)
assert (b['actualCases'],b['actualFiniteOneUnitPayments'],b['actualExhaustionDeferred'],b['actualOtherStateNeutral'])==(64,8,8,48)
assert a['oldWasmSHA']==b['oldWasmSHA']==sha(oldwasm.read_bytes())and a['newWasmSHA']==sha(newwasm.read_bytes())and b['newWasmSHA']==sha(onwasm.read_bytes())
assert all(r['actualWholeStateEqual']for r in a['rows'])
assert all(r['actualWholeStateEqual']==(r['mode']not in(0,7))for r in b['rows'])
native=read(P/'native-boundary-comparison.json');assert native=={'actualNativePairs':384,'actualOneUnit':48,'actualDeferredExhaustion':48,'actualNeutralOtherCases':288}
onout=read(on/'native-outcome.json');assert onout['actualNoOtherOriginalTestsFailed'] and onout['actualOriginalFailedTests'] in ([],['replay::native_replay'])
p=read(on/'actual-wasm-parity.json');assert p['actualNativeWasmParity']==104 and p['actualRows']==(on/'native-parity.txt').read_text().splitlines() and p['actualBrushDebitsAndUndo']
proj=diagnose(oldwasm.read_bytes(),newwasm.read_bytes(),oldsource,newsource)
(P/'summary.json').write_text(json.dumps({'source':SRC,'tree':TREE,'workflowHead':WF,
 'actualExactlySameDefault280PhysicalStatesAndWholeCohortTimeline':physical,'actualCompleteOriginalDefaultOFFNonPublicationGatesPassed':True,
 'actualNativeBoundaryComparison':native,'actualONOriginalNativeOutcome':onout,'actualNativeWasmONParity':104,
 'actualOldOFFWasm':proj,'actualWasmBoundaries':[a,b],'noDeployment':True},indent=2,sort_keys=True)+'\n')
