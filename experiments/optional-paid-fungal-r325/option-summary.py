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
 # The only changed source expressions that still execute identically
 # when the feature is OFF are known from exact original actual byte proof.
 # The location pointers remain the same; two array-index columns move into
 # the feature's else block. The other two expressions vary only the constant
 # spelled in the same default operation. No executable change is accepted.
 explicit={(643,32):(651,74),(643,43):(651,85),(645,32):(653,32),(646,39):(654,39)}
 expected_lines=[
  (643,'                        u.birth[j]=u.birth[i];',651,'                        if independent{lifecycle::born(u,j);}else{u.birth[j]=u.birth[i];}'),
  (645,'                        u.cells[j]=new_cell(Species::Fungus,20,pack(cw.max(1),cn-1),u.generation.wrapping_add(1));',653,'                        u.cells[j]=new_cell(Species::Fungus,child_e,pack(cw.max(1),cn-1),u.generation.wrapping_add(1));'),
  (646,'                        u.temperatures[j]=t;e-=10;',654,'                        u.temperatures[j]=t;e-=cost;')]
 for i,line,j,newline in expected_lines:assert A[i-1]==line and B[j-1]==newline
 for i,line in [(643,32),(643,43),(645,32),(646,39)]:
  j,col=explicit[i,line];assert A[i-1][line-1]==B[j-1][col-1]=='['
 old=segments(a[11]);new=segments(b[11]);assert len(old)==len(new)
 result=[];changed=0;explicit_seen=set()
 for (address,x),(newaddr,y)in zip(old,new):
  assert address==newaddr and len(x)==len(y)
  diff={i for i,(p,q)in enumerate(zip(x,y))if p!=q};changed+=len(diff);covered=set()
  # A static Rust Location is file pointer, string length, line and column.
  # Only line numbers of source lines proven identical by exact source mapping
  # may differ. File path bytes, pointer, column and all other data stay exact.
  for i in range((-address)%4,len(x)-15,4):
   if not any(i+8<=j<i+16 for j in diff):continue
   po,ln,line,col=struct.unpack_from('<IIII',x,i);pn,nl,nline,ncol=struct.unpack_from('<IIII',y,i)
   if (po,ln)!=(pn,nl):continue
   same=mapping.get(line)==nline and col==ncol;known=explicit.get((line,col))==(nline,ncol)
   if not (same or known):continue
   name=None
   for start,mem in old:
    if start<=po and po+ln<=start+len(mem):name=mem[po-start:po-start+ln];break
   if name is None or not name.endswith(b'botany.rs'):continue
   if x[i:i+8]!=y[i:i+8]:continue
   dd=diff&set(range(i+8,i+16))
   if dd:
    if known:explicit_seen.add((line,col))
    covered|=dd;result.append({'memoryLocation':address+i,'sourcePath':name.decode(),'oldLine':line,'newLine':nline,'oldColumn':col,'newColumn':ncol,'actualExactChangedSourceExpression':known,'changedBytes':len(dd)})
  assert diff==covered,{'unclassifiedDataByteOffsets':sorted(diff-covered)[:100],'count':len(diff-covered),'segment':address,'mappedLocations':result}
 assert explicit_seen==set(explicit)
 assert len(oldwasm)==len(newwasm)==207825 and sum(x!=y for x,y in zip(oldwasm,newwasm))==changed==22
 return {'oldWasmSHA':sha(oldwasm),'newWasmSHA':sha(newwasm),'executableSectionCodeSHA':sha(a[10]),'allNonCustomNonDataSectionsExactlyEqual':True,'changedDataBytes':changed,'actualTotalRawDifferentBytes':changed,'onlyExactMappedBotanyRustDiagnosticLineAndColumnLocationsDiffer':True,'actualOldAndNewWasmByteLength':len(oldwasm),'mappedLocations':result}
P=Path('proof-option-summary');SRC='fe87ae05f3628958dc3c56ad44ca286dbdfa5196';TREE='e62d28d5f2cced167b6e0d7a88b068929eec96d6';BASE='12d2434678dbd2cefd65f52856a7c9ed2c05b459';WF='3f8db55d619482f8e69188149e12787257a1c5e3';REVIEW=os.environ['GITHUB_SHA'];SHIPPING='26dbb6e1b7664ad53bda84ccddbb37ea78d86c88';SHIPPING_TREE='7ddec4b1f0d2b08586db08db2508aea3efcfafde'
off=Path('new-off-proof');on=Path('new-on-proof')
semantic=Path('new-on-semantic-proof')
for d in (off,on,semantic):seal(d)
assert sha((on/'evidence.sha256').read_bytes())=='ebd5871420ab9eae1a460a606da9f0db9385fd28da8b128b74ce080f7b1d011e'
assert (semantic/'source').read_text().splitlines()==[REVIEW,SHIPPING,SHIPPING_TREE,BASE,WF,SRC,TREE]
projection=read(semantic/'runtime-projection.json')
assert projection['oldSource']==SRC and projection['newActualSource']==SHIPPING and projection['onlyModeSpecificOriginalTestAndNewCfgTestHelper'] and projection['existingRuntimeLinePositionsIdentical'] and projection['oldOFFOriginalAssertionsRetained']
assert projection['actualChangedOldLinesInsideExistingCfgTestModule']==[942,967] and projection['cargoIdentical']
assert (on/'Cargo.lock').read_bytes()==(semantic/'Cargo.lock').read_bytes()
assert (on/'rustc.txt').read_bytes()==(semantic/'rustc.txt').read_bytes()
assert (off/'source').read_text().splitlines()==[WF,SRC,TREE,BASE]
assert (on/'source').read_text().splitlines()==[WF,SRC,TREE,BASE,'on']
assert (off/'botany.rs').read_bytes()==(on/'botany.rs').read_bytes()
assert (off/'Cargo.toml').read_bytes()==(on/'Cargo.toml').read_bytes()
gitblob=lambda x:hashlib.sha1(('blob '+str(len(x))+'\0').encode()+x).hexdigest()
assert gitblob((off/'botany.rs').read_bytes())=='f06f9ca5e05ed6952e0b253743bb7cc60be8e47b'
assert gitblob((off/'Cargo.toml').read_bytes())=='986acd98805d0e0824ee3124ac06531e256c40c5'
assert gitblob((semantic/'botany.rs').read_bytes())=='236900e953b72c26dba4600c33edc993f0211d03'
assert (semantic/'Cargo.toml').read_bytes()==(off/'Cargo.toml').read_bytes()
assert sha((semantic/'botany.rs').read_bytes())==projection['newBotanySHA256'] and sha((off/'botany.rs').read_bytes())==projection['oldBotanySHA256']
oldsource=Path('.old-source/crate/src/botany.rs').read_text();newsource=(off/'botany.rs').read_text()
oldblock='                        let p=u.cells[j].ra;\n                        let (cw,cn)=(water(p),nutrient(p));\n                        if cw==0 {wt-=1;}\n                        // Mycelium entering the neighboring substrate is\n                        // the same colony, not a reset of its lifespan.\n                        #[cfg(test)]\n                        super::lifetime::grow(u,i,j,Species::Fungus,false);\n                        u.birth[j]=u.birth[i];\n                        u.marks.write(j);\n                        u.cells[j]=new_cell(Species::Fungus,20,pack(cw.max(1),cn-1),u.generation.wrapping_add(1));\n                        u.temperatures[j]=t;e-=10;'
newblock='                        let p=u.cells[j].ra;\n                        let (cw,cn)=(water(p),nutrient(p));\n                        // The already eligible existing litter is used once.\n                        // Opt-in independent daughters receive 10 more actual\n                        // energy paid by the mature parent (post-pay >=35E).\n                        // Combined energy and real W/N are unchanged.\n                        #[cfg(feature="paid-fungal-litter-daughter")]\n                        let independent=matches!(stage,Stage::Mature)&&e>=55;\n                        #[cfg(not(feature="paid-fungal-litter-daughter"))]\n                        let independent=false;\n                        let cost=if independent{20}else{10};let child_e=if independent{30}else{20};\n                        if cw==0 {wt-=1;}\n                        // Ordinary vegetative tissue keeps its actual colony age.\n                        #[cfg(test)]\n                        super::lifetime::grow(u,i,j,Species::Fungus,independent);\n                        if independent{lifecycle::born(u,j);}else{u.birth[j]=u.birth[i];}\n                        u.marks.write(j);\n                        u.cells[j]=new_cell(Species::Fungus,child_e,pack(cw.max(1),cn-1),u.generation.wrapping_add(1));\n                        u.temperatures[j]=t;e-=cost;'
oldruntime=oldsource
newruntime=newsource.split('\n#[cfg(all(test,feature="paid-fungal-litter-daughter"))]\n',1)[0]
assert newruntime.count(newblock)==1 and newruntime.replace(newblock,oldblock).rstrip()==oldruntime.rstrip()
newcargo=(off/'Cargo.toml').read_text()
oldcargo=Path('.old-source/crate/Cargo.toml').read_text()
diff=list(difflib.ndiff(oldcargo.splitlines(),newcargo.splitlines()))
assert not any(x.startswith('- ')for x in diff)
assert len([x for x in diff if x.startswith('+ ')])==2 and '+ paid-fungal-litter-daughter = []' in diff
import tomllib
d=tomllib.loads(newcargo);assert d['features']['paid-fungal-litter-daughter']==[] and 'paid-fungal-litter-daughter' not in d['features']['default']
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
# Actual original individual life records also match, after strictly validating
# the expected source and hash-chain head columns against both real histories.
import csv
X=list(csv.reader((oldlife/'individuals.csv').open()));Y=list(csv.reader((newlife/'individuals.csv').open()))
assert len(X)==len(Y)==6856 and X[0]==Y[0]
assert X[0][0]=='sha' and X[0][-1]=='head'
for x,y in zip(X[1:],Y[1:]):
 assert x[0]==BASE and y[0]==SRC and x[1:-1]==y[1:-1]
 assert x[-1]==(oldlife/x[1]/'6.sha256').read_text().strip()
 assert y[-1]==(newlife/y[1]/'6.sha256').read_text().strip()

a,b=read(off/'actual-wasm-boundaries.json'),read(on/'actual-wasm-boundaries.json')
assert a['policy']=='off' and b['policy']=='on' and a['actualABIMatches'] and b['actualABIMatches']
assert a['actualNativeFullEngineWasmEqual']==b['actualNativeFullEngineWasmEqual']==768
assert a['actualPaidIndependentByMode']==[0]*8 and a['actualVegetativeOrOriginalColonizationByMode']==[25,25,25,25,0,0,25,0]
assert b['actualPaidIndependentByMode']==[25,0,0,0,0,0,25,0] and b['actualVegetativeOrOriginalColonizationByMode']==[0,25,25,25,0,0,0,0]
assert a['oldWasmSHA']==b['oldWasmSHA']==sha(oldwasm.read_bytes()) and a['newWasmSHA']==sha(newwasm.read_bytes()) and b['newWasmSHA']==sha(onwasm.read_bytes())
assert all(r['actualWholeStateEqual']for r in a['rows']) and len(a['rows'])==len(b['rows'])==768
assert all(r['actualWholeStateEqual']==(not r['actualPaidIndependent'])for r in b['rows'])
native={'actualOFFNativeFullEngineControls':768,'actualONNativeFullEngineControls':768,'actualONDirectNativeControls':768,'actualONWholePaidIndependentDaughters':50,'actualOtherCasesNeutral':718}
onout=read(semantic/'native-outcome.json');assert onout['actualNoOtherOriginalTestsFailed'] and onout['actualOriginalFailedTests']==['botany::tests::mycelium_preserves_colony_age_and_dormancy_does_not_rejuvenate']
assert onout['actualOriginalFailureRetained'] and onout['actualSupplementalIntendedONSemanticsPassed'] and onout['actualRealAssignedExpiryDormancyAndMaterialClosed']
assert onout['actualSupplementalContexts']==192 and onout['actualVegetativeSameAgeCohorts']>0 and onout['actualIndependentOwnAgeCohorts']>0
assert onout['actualNewSource']==SHIPPING and onout['actualTargetedOriginalNamedTestOFFPassed'] and onout['actualTargetedOriginalNamedTestONPassed'] and onout['actualModeSpecificTestPersistsInExactSource']
p=read(on/'actual-wasm-parity.json');assert p['actualNativeWasmParity']==104 and p['actualRows']==(on/'native-parity.txt').read_text().splitlines() and p['actualBrushDebitsAndUndo']
proj=diagnose(oldwasm.read_bytes(),newwasm.read_bytes(),oldsource,newsource)
(P/'summary.json').write_text(json.dumps({'source':SHIPPING,'tree':SHIPPING_TREE,'originalRuntimeIdenticalFullPreflightSource':SRC,'originalFullPreflightTree':TREE,'actualNewSourceTargetedModeTestProof':True,'actualRuntimeProjection':projection,'workflowHead':REVIEW,'originalActualWorkflowHead':WF,'oldOriginalFailurePreserved':True,'previousActualOffAndOnResultsNotRerun':True,
 'actualExactlySameDefault280PhysicalStatesAndWholeCohortTimeline':physical,'actualIdenticalDefaultIndividualBirthLifeDeathAndMaterialReceipts':len(X)-1,'actualIndividualSourceAndChainHeadsBothVerified':True,'actualCompleteOriginalDefaultOFFNonPublicationGatesPassedForRuntimeIdenticalOriginalSource':True,
 'actualNativeBoundaryComparison':native,'actualONOriginalNativeOutcome':onout,'actualNativeWasmONParity':104,
 'actualOldOFFWasm':proj,'actualWasmBoundaries':[a,b],'noDeployment':True},indent=2,sort_keys=True)+'\n')
