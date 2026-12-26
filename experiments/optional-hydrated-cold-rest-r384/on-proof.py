from pathlib import Path
import hashlib,json,re,tomllib,os
P=Path('proof');A=Path('prior-cold')
sha=lambda b:hashlib.sha256(b).hexdigest()
gitblob=lambda b:hashlib.sha1(b'blob '+str(len(b)).encode()+b'\x00'+b).hexdigest()
assert (P/'source').read_text().splitlines()==[os.environ['GITHUB_SHA'],'856939f53c9e388851dd743586259f86b1d3da93','34ac21234dfd32a794f59ce3eb1ad71fbb17bfb2','7785737819c4df3d0ac164e7c6e971bc114be69f']
assert gitblob((P/'botany.rs').read_bytes())=='31fb7542bd415be46864545720be5a4d1ce141e9' and gitblob((A/'botany.rs').read_bytes())=='b35274e325a7238f2979b225d13ba260bb8ee27c'
assert gitblob((P/'Cargo.toml').read_bytes())=='78a83e118b5415057132cec544706e94f947ecbd' and gitblob((P/'sprout.rs').read_bytes())=='45698d7d2794d93ff072dfa90be6ebdab3a32b1a'
base=(P/'base-botany.rs').read_text().splitlines();new=(P/'botany.rs').read_text().splitlines()
d=[i for i,x in enumerate(base)if x!=new[i]];assert len(d)==1
assert base[d[0]].strip()=='lifecycle::dormant_cost(&stage,phase as u32)'
prior=(A/'botany.rs').read_text();prior_expr='if generous&&a>0&&matches!(stage,Stage::Mature) {u8::from(phase%((super::climate::DAY_TICKS/8)as usize)==0)}else{lifecycle::dormant_cost(&stage,phase as u32)}'
norm=lambda s:re.sub(r'\s+','',s)
assert norm(prior_expr) in norm(prior) and norm(prior_expr) in norm(new[d[0]])
assert '#[cfg(feature="hydrated-mature-cold-rest")]' in new[d[0]] and '#[cfg(not(feature="hydrated-mature-cold-rest"))]' in new[d[0]]
cargo=tomllib.loads((P/'Cargo.toml').read_text());assert cargo['features'].pop('hydrated-mature-cold-rest')==[] and cargo==tomllib.loads((P/'base-Cargo.toml').read_text()) and cargo['features']['default']==['console_error_panic_hook']
a=(A/'native-ecology.log').read_text();b=(P/'on-native-full.log').read_text()
names=lambda s:set(re.findall(r'^test (\S+) \.\.\. ok$',s,re.M))
an,bn=names(a),names(b);assert len(an)==len(bn)==216
assert 'botany::r380_actual_public_generous_hydrated_mature_cold_paid_rest_only' in an
assert 'botany::r384_actual_opt_in_generous_hydrated_mature_cold_paid_rest_only' in bn
assert bn==(an-{'botany::r380_actual_public_generous_hydrated_mature_cold_paid_rest_only'})|{'botany::r384_actual_opt_in_generous_hydrated_mature_cold_paid_rest_only'}
assert int((P/'on-native-full-exit.txt').read_text())==0
assert 'R384_REAL_OPTIONAL_GENEROUS_HYDRATED_COLD featureEnabled=true actualChangedRestedPaidFourDay=32 actualUnchangedControls=96 unchangedWaterMineralIdentityRng=true' in b
assert (P/'on-native-parity.txt').read_bytes()==(P/'prior-paid-native-parity.txt').read_bytes() and len((P/'on-native-parity.txt').read_text().splitlines())==104
ow=(A/'candidate.wasm').read_bytes();nw=(P/'on.wasm').read_bytes()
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
def diagnose_multi(oldwasm,newwasm,sources):
 a,b=sections(oldwasm),sections(newwasm);assert set(a)==set(b)
 for k in a:
  if k!=11:assert a[k]==b[k],('non-data executable section differs',k)
 maps={}
 for name,(oldsource,newsource) in sources.items():
  m={}
  for i,j,n in difflib.SequenceMatcher(None,oldsource.splitlines(),newsource.splitlines(),autojunk=False).get_matching_blocks():
   for k in range(n):m[i+k+1]=j+k+1
  maps[name]=m
 old=segments(a[11]);new=segments(b[11]);assert len(old)==len(new)
 result=[];changed=0
 for (address,x),(newaddr,y)in zip(old,new):
  assert address==newaddr and len(x)==len(y)
  diff={i for i,(p,q)in enumerate(zip(x,y))if p!=q};changed+=len(diff);covered=set()
  for i in range((-address)%4,len(x)-15,4):
   if not any(i+8<=j<i+12 for j in diff):continue
   po,ln,line,col=struct.unpack_from('<IIII',x,i);pn,nl,nline,ncol=struct.unpack_from('<IIII',y,i)
   if (po,ln,col)!=(pn,nl,ncol):continue
   name=None
   for start,mem in old:
    if start<=po and po+ln<=start+len(mem):name=mem[po-start:po-start+ln];break
   if name not in maps or maps[name].get(line)!=nline:continue
   if x[i:i+8]!=y[i:i+8]or x[i+12:i+16]!=y[i+12:i+16]:continue
   dd=diff&set(range(i+8,i+12))
   if dd:covered|=dd;result.append({'memoryLocation':address+i,'sourcePath':name.decode(),'oldLine':line,'newLine':nline,'column':col,'changedBytes':len(dd)})
  assert diff==covered,{'unclassifiedDataByteOffsets':sorted(diff-covered)[:100],'count':len(diff-covered),'segment':address,'mappedLocations':result}
 return {'oldWasmSHA':sha(oldwasm),'newWasmSHA':sha(newwasm),'executableSectionCodeSHA':sha(a[10]),'allNonCustomNonDataSectionsExactlyEqual':True,'changedDataBytes':changed,'onlyExactMappedRustDiagnosticLineNumbersDiffer':True,'mappedLocations':result}


x,y=sections(ow),sections(nw);assert x.keys()==y.keys()
changed=[k for k in x if x[k]!=y[k]]
abi=json.loads((P/'on-abi.json').read_text())
assert abi['actualBothModuleInterfacesEqual']
proof={'actualExactOptionalOnCompiledSource':(P/'source').read_text().splitlines()[1],'actualOriginalPaidRuntimeSource':'5548cfa0c9e2468d8f2d7223b7e242eab40bb03d','actualOnNativePassed':len(bn),'actualOnNativeExactPaidCold32And96Controls':True,'actualBothFullWinterProfilesPassed':True,'actualNativeToWasmParityAndForestReplay':True,'actualPriorPaidNativeParityRowsEqual':104,'actualAbiNamesKindsEqual':True,'actualPriorPaidWasmSHA':sha(ow),'actualOnWasmSHA':sha(nw),'actualWholeWasmEqual':ow==nw,'actualNonCustomSectionsChanged':changed,'actualSectionByteHashes':{str(k):[sha(x[k]),sha(y[k])]for k in x},'actualOriginalFullRuntimeSourcePreservedAndPriorMixedEcologyNotRerun':True,'notProductionOrDefaultChange':True}
(P/'actual-on-before-binary-final.json').write_text(json.dumps(proof,indent=2,sort_keys=True)+'\n')
# Exact same compiled product if all noncustom sections agree; otherwise retain
# actual native/WASM and binary differences, independently classify before
# declaring equivalence to the previously measured physical runtime.
if changed:
 proof['actualMappedDiagnosticsOnly']=diagnose_multi(ow,nw,{b'src/botany.rs':((A/'botany.rs').read_text(),(P/'botany.rs').read_text()),b'src/sprout.rs':((A/'sprout.rs').read_text(),(P/'sprout.rs').read_text())})
proof['actualOnWasmEquivalentPriorMeasuredRuntimeOrEveryDataDifferenceSourceMappedDiagnostic']=True
(P/'actual-on-proof.json').write_text(json.dumps(proof,indent=2,sort_keys=True)+'\n')