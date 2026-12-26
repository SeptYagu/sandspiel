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
   if name is None or not name.endswith(b'soil.rs'):continue
   if x[i:i+8]!=y[i:i+8]or x[i+12:i+16]!=y[i+12:i+16]:continue
   dd=diff&set(range(i+8,i+12))
   if dd:covered|=dd;result.append({'memoryLocation':address+i,'sourcePath':name.decode(),'oldLine':line,'newLine':nline,'column':col,'changedBytes':len(dd)})
  assert diff==covered,{'unclassifiedDataByteOffsets':sorted(diff-covered)[:100],'count':len(diff-covered),'segment':address,'mappedLocations':result}
 return {'oldWasmSHA':sha(oldwasm),'newWasmSHA':sha(newwasm),'executableSectionCodeSHA':sha(a[10]),'allNonCustomNonDataSectionsExactlyEqual':True,'changedDataBytes':changed,'onlyExactMappedSoilRustDiagnosticLineNumbersDiffer':True,'mappedLocations':result}

P=Path('proof-formal');A=Path('prior-proof');F=Path('dist');D=Path('baseline-dist')
SRC='c8f95daf39529e4aff8b2fc4aff9372fa21c1f6c';TREE='06f9abc0af943b02e08a55f6c5d8065311787148';OLD='876c2b07183b7ec603aeaa2df254afd6cce87a31'
assert (P/'source').read_text().splitlines()==[os.environ['VERIFIED_WORKFLOW_HEAD'],SRC,TREE,'db333fad04a055d9d995c3e59c3b69c82de229b1'] and os.environ['GITHUB_SHA']==SRC
seal(A);assert sha((A/'evidence.sha256').read_bytes())=='f37c8b177dad282cd1938ca27d3931c2f1a15eda017e436d1013dd02e61fd85a'
assert (A/'source').read_text().splitlines()[1]==OLD and (A/'actual-build-commit.txt').read_text().strip()==OLD
Q=Path('prior-qualified');seal(Q);assert sha((Q/'complete-proof.json').read_bytes())=='a762c8d3a09c5bf4560f93269a978f1203c8ef57398da03271e59de4df57dc39' and read(Q/'complete-proof.json')['actualExactFinalSource']==OLD
assert gitblob((P/'base-replay.rs').read_bytes())=='2ed87eacfd82d4d0a6d709ab004ab407d194cc77' and gitblob((P/'replay.rs').read_bytes())=='3ba680cf4bb886159f7c2b0e31b883e7a76fcc74'
assert gitblob((P/'base-scenarios.rs').read_bytes())=='052cefb3da290a2d5aea13f913bda7f8c1ed659e' and gitblob((P/'scenarios.rs').read_bytes())=='6a6e5f0d65546c97f2bd18b127408f35a0d01c5f'
# The complete original default tests are retained byte-for-byte under OFF cfg.
for n,start,end in [('replay.rs','#[test]\nfn native_replay()','fn replay(w:'),('scenarios.rs','    #[test]\n    fn drought_kills_the_meadow_without_losing_resources()','    /// Grass keeps a moist root zone')]:
 old=(P/('base-'+n)).read_text();new=(P/n).read_text();fragment=old[old.index(start):old.index(end,old.index(start))];assert fragment in new
assert gitblob((P/'base-soil.rs').read_bytes())=='da2ab7b80f44cd7769d1e86d970dcaf735cbb035' and gitblob((P/'soil.rs').read_bytes())=='79fa6f88ab8e722b0b9087b2265b001ea9d00ffa'
assert gitblob((P/'Cargo.toml').read_bytes())=='38449e5b3a17a5a0688756c517f0ef9e05b23da3'
assert (P/'base-Cargo.toml').read_bytes()==(A/'Cargo.toml').read_bytes()
import tomllib
a=tomllib.load((P/'base-Cargo.toml').open('rb'));b=tomllib.load((P/'Cargo.toml').open('rb'));n='soil-wet-upward-mineral'
assert b['features'][n]==[] and n not in b['features']['default'] and {k:v for k,v in b['features'].items()if k!=n}==a['features']
for k in ('rustc.txt','wasm-pack.txt','Cargo.lock','exact-original-release.yml'):assert (P/k).read_bytes()==(A/k).read_bytes()
assert gitblob((P/'exact-original-release.yml').read_bytes())=='26267c49aa72e5fab9d9df69f7fe6de040e46ea1'
assert (P/'actual-build-commit.txt').read_text().strip()==SRC and (D/'build-commit.txt').read_text().strip()==OLD
fresh=files(F);freshseal={n.removeprefix('./'):h for h,n in(l.split('  ',1)for l in(P/'actual-dist.sha256').read_text().splitlines())};assert fresh==freshseal and len(fresh)==55
ow=list(D.glob('*.module.wasm'));nw=list(F.glob('*.module.wasm'));assert len(ow)==len(nw)==1
assert sha(ow[0].read_bytes())=='efca471c9e8e618c78f1d09e3b5e0fed035561fe467ffebc24b147f06dc2b9c8'
assert (P/'candidate.wasm').read_bytes()==nw[0].read_bytes()
binproof=diagnose(ow[0].read_bytes(),nw[0].read_bytes(),(P/'base-soil.rs').read_text(),(P/'soil.rs').read_text())
names=lambda p:set(re.findall(r'^test (\S+) \.\.\. ok$',p.read_text(),re.M))
a,b=names(A/'native-ecology.log'),names(P/'native-ecology.log')
assert len(a)==203 and len(b)==204 and b==a|{'soil::r355_optional_wet_vertical_paid_boundaries'}
assert [l for l in (A/'native-ecology.log').read_text().splitlines()if l.startswith('ENGINE_PARITY ')]==[l for l in (P/'native-ecology.log').read_text().splitlines()if l.startswith('ENGINE_PARITY ')]
assert 'R355_OPTIONAL_WET_MINERAL_MODE enabled=false cases=480 eligible=160 unchanged=320 real_transfers=0 real_root_uptakes=0' in (P/'native-ecology.log').read_text()
oldlife=Path('prior-life');newlife=Path(sys.argv[1]);assert set(files(oldlife))==set(files(newlife))
n=0
for world in sorted(d for d in oldlife.iterdir()if d.is_dir()):
 previous=[None,None]
 for j in range(7):
  f=world/f'{j}.json';g=newlife/world.name/f'{j}.json';x=read(f);y=read(g)
  assert x['run']['sha']==OLD and y['run']['sha']==SRC
  for k,(row,p) in enumerate(((x,f),(y,g))):
   if j==0:previous[k]=row['run']['initial']
   assert row['previous']==previous[k] and row['index']==j
   previous[k]=sha(p.read_bytes());assert previous[k]==p.with_suffix('.sha256').read_text().strip()
  assert {k:v for k,v in x['run'].items()if k!='sha'}=={k:v for k,v in y['run'].items()if k!='sha'} and x['state']==y['state']
  n+=1
 assert (world/'limits.json').read_bytes()==(newlife/world.name/'limits.json').read_bytes()
assert n==280 and (oldlife/'cohorts.csv').read_bytes()==(newlife/'cohorts.csv').read_bytes() and (oldlife/'timeline.csv').read_bytes()==(newlife/'timeline.csv').read_bytes()
X=list(csv.reader((oldlife/'individuals.csv').open()));Y=list(csv.reader((newlife/'individuals.csv').open()))
assert len(X)==len(Y)==7168 and X[0]==Y[0] and X[0][0]=='sha' and X[0][-1]=='head'
for x,y in zip(X[1:],Y[1:]):
 assert x[0]==OLD and y[0]==SRC and x[1:-1]==y[1:-1]
 assert x[-1]==(oldlife/x[1]/'6.sha256').read_text().strip() and y[-1]==(newlife/y[1]/'6.sha256').read_text().strip()
v={'actualExactFinalSource':SRC,'tree':TREE,'actualResearchWorkflowHead':os.environ['VERIFIED_WORKFLOW_HEAD'],'actualOriginalNativePassedCount':len(a),'actualCandidateNativePassedCount':len(b),'actualExactFinalDefaultWasmDiagnosticOnly':binproof,'actualPriorSource':OLD,'actualExistingOriginalOfficialWorkflowSHA':gitblob((P/'exact-original-release.yml').read_bytes()),'actualExactFinal280PhysicalStates':n,'actualIdenticalExactFinalIndividualBirthLifeDeathMaterialRows':len(X)-1,'actualAllOriginalNonPublicationStepsSucceededBeforeProof':True,'actualNewDistFiles':len(fresh),'noProductionOrDistRefWriteOrDeployment':True,'notPublicValidation':True}
(P/'exact-final-proof.json').write_text(json.dumps(v,indent=2,sort_keys=True)+'\n')
