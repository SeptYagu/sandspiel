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

P=Path('proof-formal');A=Path('prior-proof');F=Path('dist');D=Path('baseline-dist');R=Path('prior-r361-native');S=Path('prior-r361-summary')
SRC='876c2b07183b7ec603aeaa2df254afd6cce87a31';TREE='20bafaf431f5ed95394b76344680b51128e7e05f';OLD='487829c2306577b865e9ca0add3657da7ddad113'
assert (P/'source').read_text().splitlines()==[os.environ['VERIFIED_WORKFLOW_HEAD'],SRC,TREE,OLD] and os.environ['GITHUB_SHA']==SRC
seal(A);seal(R)
assert sha((R/'evidence.sha256').read_bytes())=='fa7f5b04d4f8bd4209131bb2d31496103e84c8d077bb55f0eb60edc30984291d'
assert sha((S/'summary.json').read_bytes())=='59d279ca85bfa1028f5ba576b8c606de46b63a473cf18a11aa5766ef3fc54226'
assert sha((A/'evidence.sha256').read_bytes())=='0926f6268f19f19f01c18a80cfbd66038efc33b06312e465399dec078fd8f24b'
assert (A/'source').read_text().splitlines()[1]==OLD and (A/'actual-build-commit.txt').read_text().strip()==OLD
assert (R/'source').read_text().splitlines()[:2]==['b46c254cb4f71d7861210bead1244a2f5bd63e22',OLD]
exact={'lib.rs':'447d431697786f8ea43892fb9fe13acd1435f5d4','botany.rs':'08ce1bf17f11e753e3e129266396d8f5dca47437','fauna.rs':'ffadd368e42c3583b48396cffe624b318435f372','lifetime.rs':'bc3e020a00f501543970995650772cb7c1d61884','quarter_bridge.rs':'8142c9213775de9ab9aeeacbe45f52117baf84bb','r361_quarter_field.rs':'1ed0ded27315057cae38d097a3ef39d1acc8eb85'}
for n,g in exact.items():assert (P/n).read_bytes()==(R/n).read_bytes() and gitblob((P/n).read_bytes())==g
assert (P/'Cargo.toml').read_bytes()==(A/'Cargo.toml').read_bytes()
for n in ('rustc.txt','wasm-pack.txt','Cargo.lock','exact-original-release.yml'):assert(P/n).read_bytes()==(A/n).read_bytes()
assert gitblob((P/'exact-original-release.yml').read_bytes())=='26267c49aa72e5fab9d9df69f7fe6de040e46ea1'
assert (P/'actual-build-commit.txt').read_text().strip()==SRC and (D/'build-commit.txt').read_text().strip()==OLD
fresh=files(F);freshseal={n.removeprefix('./'):h for h,n in(l.split('  ',1)for l in(P/'actual-dist.sha256').read_text().splitlines())};assert fresh==freshseal
ow=list(D.glob('*.module.wasm'));nw=list(F.glob('*.module.wasm'));assert len(ow)==len(nw)==1
assert sha(ow[0].read_bytes())=='4bad9c8fdeeb3671c3654930b1e31a5ce281176f2e36eff1ceedcec4ec652376'
srcs={('src/'+n).encode():((P/('base-'+n)).read_text(),(P/n).read_text())for n in ['lib.rs','botany.rs','fauna.rs','lifetime.rs']}
binproof=diagnose_multi(ow[0].read_bytes(),nw[0].read_bytes(),srcs)
names=lambda p:set(re.findall(r'^test (\S+) \.\.\. ok$',p.read_text(),re.M))
a,b=names(A/'native-ecology.log'),names(P/'native-ecology.log')
assert len(a)==201 and b==names(R/'native-full.log')==a|{'botany::quarter_bridge::tests::actual_paid_packet_current_terminal_bridge_and_neutrals','botany::quarter_bridge::tests::actual_paid_quarter_collision_food_root_and_husk_material'}
assert [l for l in (A/'native-ecology.log').read_text().splitlines()if l.startswith('ENGINE_PARITY ')]==[l for l in (P/'native-ecology.log').read_text().splitlines()if l.startswith('ENGINE_PARITY ')]
for tag in ['R361_CURRENT_PAID actualFundingPairs=416 paid=192 neutral=224 fullNativeCurrentTerminalPairs=32','R361_PHYSICAL actualPaidRoots=32 actualQuarterMeals=32 actualMineralRecombined=32']:assert tag in (P/'native-ecology.log').read_text()
# Current ordinary product remains OFF. Four real independently measured
# source experiments are archived, not rerun or treated as public behavior.
q=read(S/'summary.json');assert q['actualOriginalR360DefaultRawNotRerun'] and q['actualIndependentQuarterPhysicsResearchNotPublic']
f=q['actualFourNewCandidateFields'];assert len(f)==4 and all(v['actualWithinNormalDirectF0Target'] for v in f)
assert sorted(v['actualPriorDefaultCandidateMetrics']['actualTrueFounderDirectGrassSeedsWithinNormalAssignedLife'][1]for v in f)==[1003,1032,1091,1099]
assert all(v['actualSource'][1]==OLD and v['actualTrueOpening100F0Identical'] for v in f)
oldlife=Path('prior-life');newlife=Path(sys.argv[1]);assert set(files(oldlife))==set(files(newlife))
n=0
for world in sorted(d for d in oldlife.iterdir()if d.is_dir()):
 previous=[None,None]
 for j in range(7):
  f1=world/f'{j}.json';g=newlife/world.name/f'{j}.json';x=read(f1);y=read(g)
  assert x['run']['sha']==OLD and y['run']['sha']==SRC
  for k,(row,p) in enumerate(((x,f1),(y,g))):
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
v={'actualExactFinalSource':SRC,'tree':TREE,'actualResearchWorkflowHead':os.environ['VERIFIED_WORKFLOW_HEAD'],'actualOriginalNativePassedCount':len(a),'actualCandidateNativePassedCount':len(b),'allSixOriginalActualR361NativeSourceBlobsExactlyEqual':exact,'actualExactFinalDefaultWasmDiagnosticOnly':binproof,'actualPriorSource':OLD,'actualExistingOriginalOfficialWorkflowSHA':gitblob((P/'exact-original-release.yml').read_bytes()),'actualExactFinal280PhysicalStates':n,'actualIdenticalExactFinalIndividualBirthLifeDeathMaterialRows':len(X)-1,'actualAllOriginalNonPublicationStepsSucceededBeforeProof':True,'actualNewDistFiles':len(fresh),'actualFourPriorTrueSeedResultsRetainedButTestOnly':q,'noProductionOrDistRefWriteOrDeployment':True,'notPublicValidation':True}
(P/'exact-final-proof.json').write_text(json.dumps(v,indent=2,sort_keys=True)+'\n')
