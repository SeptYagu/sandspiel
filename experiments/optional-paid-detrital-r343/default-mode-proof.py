"""Verify actual final source build only, no publication or physical deployment."""
from pathlib import Path
import csv,hashlib,json,os,re,sys
def sha(b):return hashlib.sha256(b).hexdigest()
def read(p):return json.loads(p.read_bytes())
def gitblob(b):return hashlib.sha1(('blob '+str(len(b))+'\0').encode()+b).hexdigest()
def files(d):return {p.relative_to(d).as_posix():sha(p.read_bytes())for p in d.rglob('*')if p.is_file()}
def seal(d):
 m=files(d);o={n.removeprefix('./'):h for h,n in(l.split('  ',1)for l in(d/'evidence.sha256').read_text().splitlines())}
 assert {k:v for k,v in m.items()if k!='evidence.sha256'}==o
 return m
import difflib,struct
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

P=Path('proof');A=Path('prior-mode')
seal(A)
old=(A/'control.wasm').read_bytes();new=(P/'off.wasm').read_bytes()
assert sha(old)=='6d373015185a1a769d67488aa9ce5480de93736f39b92a425d48f8525a8a18f6'
proof=diagnose(old,new,(P/'base-fauna.rs').read_text(),(P/'fauna.rs').read_text())
(P/'actual-default-equivalence.json').write_text(json.dumps(proof,indent=2,sort_keys=True)+'\n')
passed=lambda p:set(re.findall(r'^test (\S+) \.\.\. ok$',p.read_text(),re.M))
failed=lambda p:set(re.findall(r'^test (\S+) \.\.\. FAILED$',p.read_text(),re.M))
base=passed(A/'control-native-full.log');assert len(base)==200
results={}
for mode in ('off','energy','energy-mineral'):
 p=P/(mode+'-native-full.log');e=int((P/(mode+'-native-full-exit.txt')).read_text());c=int((P/(mode+'-cross-engine-exit.txt')).read_text());a=passed(p);b=failed(p)
 results[mode]={'actualFullNativeExit':e,'actualOriginalNativePassCount':len(a),'actualFailedTests':sorted(b),'actualMissingOldNames':sorted(base-a),'actualOriginalCrossEngineExit':c}
 assert a|b==base
(P/'actual-original-mode-outcomes.json').write_text(json.dumps(results,indent=2,sort_keys=True)+'\n')
assert all(v['actualFullNativeExit']==0 and not v['actualFailedTests'] and not v['actualMissingOldNames'] and v['actualOriginalCrossEngineExit']==0 for v in results.values()),results
assert (P/'off-native-parity.txt').read_bytes()==(A/'control-native-parity.txt').read_bytes()
for mode in results:assert read(P/(mode+'-actual-wasm-parity.json'))['actualNativeWasmParity']==104
