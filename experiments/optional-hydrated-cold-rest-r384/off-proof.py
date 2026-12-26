from pathlib import Path
import hashlib,json,csv,re,sys,os,tomllib,subprocess,collections
P=Path('proof-formal');A=Path('prior-proof');D=Path('baseline-dist');F=Path('dist');R=Path('r380-native');S=Path('r380-comparison')
SRC='856939f53c9e388851dd743586259f86b1d3da93';TREE='34ac21234dfd32a794f59ce3eb1ad71fbb17bfb2';POLICY_SRC='a358c7aedbac4c5c2dceeaefbee6bb47f7ad9d8c';POLICY_TREE='571815fb750f6408759a265614530c76779df744';OLD='7785737819c4df3d0ac164e7c6e971bc114be69f'
def sha(b):return hashlib.sha256(b).hexdigest()
def gitblob(b):return hashlib.sha1(b'blob '+str(len(b)).encode()+b'\x00'+b).hexdigest()
def files(p):return {str(n.relative_to(p)):sha(n.read_bytes())for n in p.rglob('*')if n.is_file()and not '.git' in n.parts}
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



def seal(p):
 for l in (p/'evidence.sha256').read_text().splitlines():
  h,n=l.split(None,1);assert sha((p/n.removeprefix('./')).read_bytes())==h
def read(p):return json.loads(p.read_bytes())
for p,h in [(A,'61361bf2170884405f729a14f06d59035761a63cf9e9b2b2e3e7cfbdc90e964f'),(R,'4b117c3111268dd4212ef89890f70eff3d18ccd706d45fc3702af3d783fc18dd')]:
 seal(p);assert sha((p/'evidence.sha256').read_bytes())==h
assert sha((S/'summary.json').read_bytes())=='874ee3ccc702b23eca7ba7ce327874004f1744580aea1ae3141b583ca21e5ab1'
assert (P/'source').read_text().splitlines()==[os.environ['VERIFIED_WORKFLOW_HEAD'],SRC,TREE,OLD]
assert (A/'source').read_text().splitlines()[1:3]==[OLD,'a2cf3b7d0cbc84e2a7eeb6ab7aad953ca1910e39']
assert (R/'source').read_text().splitlines()==['07db335ffad24fce9011b0df4a0619907bc5674b',POLICY_SRC,POLICY_TREE,'cold-rest']
assert gitblob((R/'botany.rs').read_bytes())=='b35274e325a7238f2979b225d13ba260bb8ee27c'
assert gitblob((P/'base-botany.rs').read_bytes())=='08ce1bf17f11e753e3e129266396d8f5dca47437'
assert gitblob((P/'botany.rs').read_bytes())=='31fb7542bd415be46864545720be5a4d1ce141e9'
old_sprout=(P/'base-sprout.rs').read_bytes();new_sprout=(P/'sprout.rs').read_bytes()
assert gitblob(old_sprout)=='faba9e5155f6ae8cb6dfc97328bee69979ff3399' and gitblob(new_sprout)=='45698d7d2794d93ff072dfa90be6ebdab3a32b1a'
split=b'#[cfg(test)]\nmod tests {'
assert old_sprout.count(split)==new_sprout.count(split)==1 and old_sprout.split(split)[0]==new_sprout.split(split)[0]
assert b'for generous in [false,true]' in new_sprout and b'let expected=if cfg!(feature="hydrated-mature-cold-rest")&&generous&&role==Plant {70}else{40};' in new_sprout
assert b'(role,expected,pack(2,1),birth)' in new_sprout and b's.u.cells[0].ra>expected' in new_sprout
assert (P/'seed_packet_payment.rs').read_bytes()==(A/'seed_packet_payment.rs').read_bytes()
for n,h in [('quarter_bridge.rs','e959601a554e68d31096a74614cbb78de7c258ee'),('lifetime.rs','da3f318f7717edf11690fb30ae1b90594504962a'),('shared_bed.rs','4b9a1cdae6081dca3c8350a4a36f294c410bc9ca')]:
 assert gitblob((P/n).read_bytes())==h and (P/n).read_bytes()==(A/n).read_bytes()
base=(P/'base-botany.rs').read_text();new=(P/'botany.rs').read_text()
oldlines=base.splitlines();newlines=new.splitlines()
delta=[i for i,l in enumerate(oldlines)if l!=newlines[i]]
assert len(delta)==1 and oldlines[delta[0]].strip()=='lifecycle::dormant_cost(&stage,phase as u32)'
line=newlines[delta[0]]
assert '#[cfg(feature="hydrated-mature-cold-rest")]' in line and 'if generous&&a>0&&matches!(stage,Stage::Mature)' in line
assert '#[cfg(not(feature="hydrated-mature-cold-rest"))] {lifecycle::dormant_cost(&stage,phase as u32)}' in line
assert '\n'.join(newlines[len(oldlines):]).lstrip().startswith('#[cfg(test)]\n#[test]\nfn r384_actual_opt_in_generous_hydrated_mature_cold_paid_rest_only')
assert gitblob((P/'base-Cargo.toml').read_bytes())=='38449e5b3a17a5a0688756c517f0ef9e05b23da3' and gitblob((P/'Cargo.toml').read_bytes())=='78a83e118b5415057132cec544706e94f947ecbd'
assert (P/'base-Cargo.toml').read_bytes()==(A/'Cargo.toml').read_bytes()
cargo=tomllib.loads((P/'Cargo.toml').read_text());assert cargo['features'].pop('hydrated-mature-cold-rest')==[] and cargo==tomllib.loads((P/'base-Cargo.toml').read_text())
assert cargo['features']['default']==['console_error_panic_hook']
for k in ('rustc.txt','wasm-pack.txt','Cargo.lock','exact-original-release.yml'):assert (P/k).read_bytes()==(A/k).read_bytes()
assert gitblob((P/'exact-original-release.yml').read_bytes())=='26267c49aa72e5fab9d9df69f7fe6de040e46ea1'
assert (P/'actual-build-commit.txt').read_text().strip()==SRC and (D/'build-commit.txt').read_text().strip()==OLD
prior_fields=read(S/'summary.json');assert prior_fields['actualSameOpeningOnlyColdReservePolicyChanged'] and prior_fields['actualQuarterExperimentsNotReplayed'] and len(prior_fields['actualFourNormalCoarseFields'])==4
assert {tuple(x['actualSource'][1:3])for x in prior_fields['actualFourNormalCoarseFields']}=={(OLD,'a2cf3b7d0cbc84e2a7eeb6ab7aad953ca1910e39'),(POLICY_SRC,POLICY_TREE)}
fresh=files(F);freshseal={n.removeprefix('./'):h for h,n in(l.split('  ',1)for l in(P/'actual-dist.sha256').read_text().splitlines())};assert fresh==freshseal
ow=list(D.glob('*.module.wasm'));nw=list(F.glob('*.module.wasm'));assert len(ow)==len(nw)==1
assert (A/'candidate.wasm').read_bytes()==ow[0].read_bytes() and sha(ow[0].read_bytes())=='0d6a07f334ad73fc70613e730d4c2c7c16840cb3973525dee647b8f201dbdbf7'
assert (P/'candidate.wasm').read_bytes()==nw[0].read_bytes()
names=lambda p:set(re.findall(r'^test (\S+) \.\.\. ok$',p.read_text(),re.M))
a,b=names(A/'native-ecology.log'),names(P/'native-ecology.log')
assert len(a)==215 and len(b)==216 and b==a|{'botany::r384_actual_opt_in_generous_hydrated_mature_cold_paid_rest_only'}
assert 'sprout::tests::established_tissues_pay_for_a_full_winter_without_rejuvenation' in b
assert 'R384_REAL_OPTIONAL_GENEROUS_HYDRATED_COLD featureEnabled=false actualChangedRestedPaidFourDay=0 actualUnchangedControls=128 unchangedWaterMineralIdentityRng=true' in (P/'native-ecology.log').read_text()
parity=lambda p:[l for l in p.read_text().splitlines()if l.startswith('ENGINE_PARITY ')]
po,pn=parity(A/'native-ecology.log'),parity(P/'native-ecology.log');assert len(po)==len(pn)==104 and po==pn
oldlife=Path('prior-life');newlife=Path(sys.argv[1]);assert set(files(oldlife))==set(files(newlife));n=0
for world in sorted(d for d in oldlife.iterdir()if d.is_dir()):
 previous=[None,None]
 for j in range(7):
  f=world/f'{j}.json';g=newlife/world.name/f'{j}.json';x=read(f);y=read(g)
  assert x['run']['sha']==OLD and y['run']['sha']==SRC
  for k,(row,p) in enumerate(((x,f),(y,g))):
   if j==0:previous[k]=row['run']['initial']
   assert row['previous']==previous[k] and row['index']==j
   previous[k]=sha(p.read_bytes());assert previous[k]==p.with_suffix('.sha256').read_text().strip()
  assert {k:v for k,v in x['run'].items()if k!='sha'}=={k:v for k,v in y['run'].items()if k!='sha'} and x['state']==y['state'];n+=1
 assert (world/'limits.json').read_bytes()==(newlife/world.name/'limits.json').read_bytes()
assert n==280 and (oldlife/'cohorts.csv').read_bytes()==(newlife/'cohorts.csv').read_bytes() and (oldlife/'timeline.csv').read_bytes()==(newlife/'timeline.csv').read_bytes()
X=list(csv.reader((oldlife/'individuals.csv').open()));Y=list(csv.reader((newlife/'individuals.csv').open()))
assert len(X)==len(Y)==7168 and X[0]==Y[0] and X[0][0]=='sha' and X[0][-1]=='head'
for x,y in zip(X[1:],Y[1:]):
 assert x[0]==OLD and y[0]==SRC and x[1:-1]==y[1:-1]
 assert x[-1]==(oldlife/x[1]/'6.sha256').read_text().strip() and y[-1]==(newlife/y[1]/'6.sha256').read_text().strip()
retained={'actualExactFinalSource':SRC,'tree':TREE,'actualResearchWorkflowHead':os.environ['VERIFIED_WORKFLOW_HEAD'],'actualOriginalNativePassedCount':len(a),'actualCandidateNativePassedCount':len(b),'actualDefaultWasmSHA':sha(nw[0].read_bytes()),'actualPriorDefaultWasmSHA':sha(ow[0].read_bytes()),'actualDefaultWasmByteIdentical':ow[0].read_bytes()==nw[0].read_bytes(),'actualPriorSource':OLD,'actualRetainedR380MeasuredPositiveMechanismDefaultOff':True,'actualR380FourRealProductionNormalCoarsePriorResults':prior_fields['actualTwoPairs'],'actualOriginalNativeAndWasmParityRowsExactlyEqual':len(pn),'actualExistingOriginalOfficialWorkflowSHA':gitblob((P/'exact-original-release.yml').read_bytes()),'actualExactFinal280PhysicalStates':n,'actualIdenticalExactFinalIndividualBirthLifeDeathMaterialRows':len(X)-1,'actualAllOriginalNonPublicationStepsSucceededBeforeProof':True,'actualNewDistFiles':len(fresh),'noProductionOrDistRefWriteOrDeployment':True,'notPublicValidation':True}
# Keep independently successful evidence even if the exact byte comparison
# detects differences requiring diagnostic attribution. Do not claim parity.
(P/'actual-off-before-binary-final.json').write_text(json.dumps(retained,indent=2,sort_keys=True)+'\n')
if not retained['actualDefaultWasmByteIdentical']:
 retained['actualMappedDiagnosticsOnly']=diagnose_multi(ow[0].read_bytes(),nw[0].read_bytes(),{b'src/botany.rs':(base,new),b'src/sprout.rs':(old_sprout.decode(),new_sprout.decode())})
retained['actualDefaultWasmEqualOrEveryDifferenceSourceMappedDiagnostic']=True
(P/'exact-final-proof.json').write_text(json.dumps(retained,indent=2,sort_keys=True)+'\n')
