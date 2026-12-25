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
import sys
p=Path('proof');old=Path('prior-dist');w=wasmfile(old);new=p/'default.wasm'
assert sha(w.read_bytes())=='36c078caed3937b6fb9be0949dcf26800f8fbe24a978b086261fd0ef89fe9dbd'
v=diagnose(w.read_bytes(),new.read_bytes(),(p/'base-fauna.rs').read_text(),(p/'fauna.rs').read_text())
a=Path('prior-source/native-ecology.log').read_text();b=(p/'native-full.log').read_text();import re
names=lambda s:set(re.findall(r'^test (\S+) \.\.\. ok$',s,re.M))
x,y=names(a),names(b);assert len(x)==200 and y==x|{'fauna::actual_early_detrital_mineral_opt_in_pays_real_spare_before_same_brood'},(len(x),len(y),sorted(x-y),sorted(y-x))
native=(p/'native-parity.txt').read_text().splitlines();assert len(native)==104
assert native==[l for l in a.splitlines()if l.startswith('ENGINE_PARITY ')]
raw=read(p/'actual-wasm-parity.json');assert raw['actualRows']==native and raw['actualNativeWasmParity']==104
(p/'default-proof.json').write_text(json.dumps({'actualDefaultSource':'15a6ec1c2245fceb7490f677d17dd20d0ba0c722','actualExistingNativeNames':len(x),'actualNewNativeTargetedName':1,'actualOriginal104NativeWasmCheckpointsEqual':True,'actualWasmBinary':v,'actualNoFullFormalBrowserOrPublicationClaim':True},indent=2,sort_keys=True)+'\n')
