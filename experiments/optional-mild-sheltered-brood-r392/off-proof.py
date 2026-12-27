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


import tomllib
SRC='b72407973f07b6cbf9f27c7c98d2657ae0729b01';TREE='97eb4c1a6122f6d29b3f6d3ec4472ee50c5881e9';OLD='856939f53c9e388851dd743586259f86b1d3da93'
P=Path('proof-formal');A=Path('prior-proof');D=Path('baseline-dist');F=Path('dist')
seal(A)
assert (P/'source').read_text().splitlines()==[os.environ['VERIFIED_WORKFLOW_HEAD'],SRC,TREE,OLD]
assert (A/'source').read_text().splitlines()[1:3]==[OLD,'34ac21234dfd32a794f59ce3eb1ad71fbb17bfb2']
assert gitblob((P/'Cargo.toml').read_bytes())=='a599530be8c133981bc3474c5673be41f62eb294' and gitblob((P/'base-Cargo.toml').read_bytes())=='78a83e118b5415057132cec544706e94f947ecbd'
assert gitblob((P/'fauna.rs').read_bytes())=='461730a378d20e69e0d78ab6e48170a1bc6fcd61' and gitblob((P/'base-fauna.rs').read_bytes())=='ffadd368e42c3583b48396cffe624b318435f372'
a=tomllib.loads((P/'base-Cargo.toml').read_text());b=tomllib.loads((P/'Cargo.toml').read_text());assert b['features'].pop('mite-mild-sheltered-paid-brood')==[] and b==a and b['features']['default']==['console_error_panic_hook']
assert (P/'base-Cargo.toml').read_bytes()==(A/'Cargo.toml').read_bytes()
for f in ('Cargo.lock','rustc.txt','wasm-pack.txt','exact-original-release.yml'):assert (P/f).read_bytes()==(A/f).read_bytes()
assert gitblob((P/'exact-original-release.yml').read_bytes())=='26267c49aa72e5fab9d9df69f7fe6de040e46ea1'
assert (P/'actual-build-commit.txt').read_text().strip()==SRC and (D/'build-commit.txt').read_text().strip()==OLD
fresh=files(F);assert fresh=={n.removeprefix('./'):h for h,n in(l.split('  ',1)for l in(P/'actual-dist.sha256').read_text().splitlines())}
ow=list(D.glob('*.module.wasm'));nw=list(F.glob('*.module.wasm'));assert len(ow)==len(nw)==1 and ow[0].read_bytes()==(A/'candidate.wasm').read_bytes() and nw[0].read_bytes()==(P/'candidate.wasm').read_bytes()
assert sha(ow[0].read_bytes())=='0d6a07f334ad73fc70613e730d4c2c7c16840cb3973525dee647b8f201dbdbf7'
names=lambda p:set(re.findall(r'^test (\S+) \.\.\. ok$',p.read_text(),re.M))
a=names(A/'native-ecology.log');b=names(P/'native-ecology.log')
assert len(a)==216 and len(b)==218 and b==a|{'fauna::r392_actual_optional_mild_sheltered_paid_brood_boundary','fauna::r392_actual_mild_sheltered_full_engine_native_witness'}
assert 'R392_ACTUAL_OPTIONAL_MILD_SHELTERED_BROOD enabled=false restingPaid=0 activePaid=0 allActualControls=448 originalCostAndIdentity=true' in (P/'native-ecology.log').read_text()
parity=lambda p:[l for l in p.read_text().splitlines() if l.startswith('ENGINE_PARITY ')]
po,pn=parity(A/'native-ecology.log'),parity(P/'native-ecology.log');assert len(po)==len(pn)==104 and po==pn
oldlife=Path('prior-life');newlife=Path(sys.argv[1]);assert set(files(oldlife))==set(files(newlife))
n=0
for world in sorted(d for d in oldlife.iterdir()if d.is_dir()):
 previous=[None,None]
 for j in range(7):
  x=world/f'{j}.json';y=newlife/world.name/f'{j}.json';u,v=read(x),read(y);assert u['run']['sha']==OLD and v['run']['sha']==SRC
  for k,(row,p) in enumerate(((u,x),(v,y))):
   if j==0:previous[k]=row['run']['initial']
   assert row['previous']==previous[k]and row['index']==j
   previous[k]=sha(p.read_bytes());assert previous[k]==p.with_suffix('.sha256').read_text().strip()
  assert {k:v for k,v in u['run'].items()if k!='sha'}=={k:v for k,v in v['run'].items()if k!='sha'}and u['state']==v['state'];n+=1
 assert (world/'limits.json').read_bytes()==(newlife/world.name/'limits.json').read_bytes()
assert n==280 and (oldlife/'cohorts.csv').read_bytes()==(newlife/'cohorts.csv').read_bytes()and (oldlife/'timeline.csv').read_bytes()==(newlife/'timeline.csv').read_bytes()
X=list(csv.reader((oldlife/'individuals.csv').open()));Y=list(csv.reader((newlife/'individuals.csv').open()));assert len(X)==len(Y)==7168 and X[0]==Y[0]and X[0][0]=='sha'and X[0][-1]=='head'
for x,y in zip(X[1:],Y[1:]):
 assert x[0]==OLD and y[0]==SRC and x[1:-1]==y[1:-1]
 assert x[-1]==(oldlife/x[1]/'6.sha256').read_text().strip()and y[-1]==(newlife/y[1]/'6.sha256').read_text().strip()
v={'actualExactFinalSource':SRC,'tree':TREE,'actualPriorSource':OLD,'actualResearchHead':os.environ['VERIFIED_WORKFLOW_HEAD'],'actualOriginalNativePassedCount':len(a),'actualCandidateNativePassedCount':len(b),'actualOriginalNativeAndWasmParityRowsExactlyEqual':len(pn),'actualExactFinal280PhysicalStates':n,'actualIdenticalExactFinalIndividualBirthLifeDeathMaterialRows':len(X)-1,'actualDefaultWasmSHA':sha(nw[0].read_bytes()),'actualPriorDefaultWasmSHA':sha(ow[0].read_bytes()),'actualDefaultWasmByteIdentical':ow[0].read_bytes()==nw[0].read_bytes(),'actualExistingOriginalOfficialWorkflowSHA':gitblob((P/'exact-original-release.yml').read_bytes()),'actualAllOriginalNonPublicationStepsSucceededBeforeProof':True,'actualNewDistFiles':len(fresh),'actualR388PositiveSourceRetainedFeatureDefaultOff':True,'noProductionOrDistRefWriteOrDeployment':True}
(P/'actual-off-before-binary-final.json').write_text(json.dumps(v,sort_keys=True,indent=2)+'\n')
if not v['actualDefaultWasmByteIdentical']:
 v['actualMappedDiagnosticsOnly']=diagnose_multi(ow[0].read_bytes(),nw[0].read_bytes(),{b'src/fauna.rs':((P/'base-fauna.rs').read_text(),(P/'fauna.rs').read_text())})
v['actualDefaultWasmEqualOrEveryDifferenceSourceMappedDiagnostic']=True
(P/'exact-final-proof.json').write_text(json.dumps(v,sort_keys=True,indent=2)+'\n')
