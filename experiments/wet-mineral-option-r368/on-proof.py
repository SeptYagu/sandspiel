"""Actual ON exact-final-source qualification, compare to independently sealed original mode."""
from pathlib import Path
import hashlib,json,re,os,struct
P=Path('proof');A=Path('prior');O=Path('old-modes');C=Path('verified-modes')
def sha(b):return hashlib.sha256(b).hexdigest()
def blob(b):return hashlib.sha1(('blob '+str(len(b))+'\0').encode()+b).hexdigest()
def read(p):return json.loads(p.read_bytes())
assert (P/'source').read_text().splitlines()[1:]==['c8f95daf39529e4aff8b2fc4aff9372fa21c1f6c','06f9abc0af943b02e08a55f6c5d8065311787148','db333fad04a055d9d995c3e59c3b69c82de229b1']
old=(O/'on.wasm').read_bytes();new=(P/'on.wasm').read_bytes()
assert sha(old)=='3d1af0601c64fe44f10e72871207ad93d9d9fc9decd68a296cd5ab884771bcab'
c=read(C/'summary.json');assert sha((C/'summary.json').read_bytes())=='0f1edb48c8be223ef5ad5b6d0781855f012a97989b3cdbc904df912dd20fa9b2'
assert c['actualExactSource']=='9e82b34603d8d1a3c6c59276a8072363b79a1c71' and c['actualOldONWholeNativeStillFailedAndRetained']['failed']==2
assert c['actualMissingNativeFullTickAndImmutableWasmProof']['actualNativeWasmFullTicksPerMode']==480 and c['actualMissingNativeFullTickAndImmutableWasmProof']['actualNativeDirectControlsPerMode']==480
assert c['actualSameSourceNewONReplayNativeWasmParity104']['actualNativeWasmParity']==104
native=read(P/'on-actual-parity.json');assert native['actualNativeWasmParity']==104 and native['actualRows']==c['actualSameSourceNewONReplayNativeWasmParity104']['actualRows']
names=lambda p:set(re.findall(r'^test (\S+) \.\.\. ok$',p.read_text(),re.M))
a,b=names(A/'native-ecology.log'),names(P/'on-native-full.log');assert len(a)==203 and len(b)==204 and b==a|{'soil::r355_optional_wet_vertical_paid_boundaries'}
def controls(p):
 return [json.loads(l[len('R355_OPTIONAL_MODE_ROW '):])for l in p.read_text().splitlines()if l.startswith('R355_OPTIONAL_MODE_ROW ')]
current=controls(P/'on-native-full.log');previous=controls(O/'on-native-full.log')
assert len(current)==len(previous)==480 and current==previous
assert 'test result: FAILED. 200 passed; 2 failed; 21 ignored' in (O/'on-native-full.log').read_text()
assert 'R368_WET_MINERAL_DROUGHT actualWaterRows=2 peak=74 remaining=38 totalMaterialChecks=3601' in (P/'on-native-full.log').read_text()
assert 'R368_WET_MINERAL_DROUGHT actualWaterRows=0 peak=0 remaining=0 totalMaterialChecks=3601' in (P/'on-native-full.log').read_text()
src=Path('.r368-proof/experiments/quarter-bridge-source-r365/formal-proof.py').read_bytes()
assert blob(src)=='522fd348acff723847019a465240fa0eb3f1413d'
prefix=src.decode().split("P=Path('proof-formal');",1);assert len(prefix)==2;ns={}
exec(compile(prefix[0],'original-sealed-diagnostic-functions','exec'),ns)
sources={('src/'+n).encode():((A/('base-'+n)).read_text(),(P/n).read_text())for n in ['lib.rs','botany.rs','fauna.rs','lifetime.rs']}
a,b=ns['sections'](old),ns['sections'](new)
assert set(a)==set(b) and all(a[k]==b[k]for k in a if k!=11),'changed executable, ABI or non-data section needs independent investigation'
m,n=ns['segments'](a[11]),ns['segments'](b[11]);assert [(i,len(x))for i,x in m]==[(j,len(y))for j,y in n]
special=None
try:strict=ns['diagnose_multi'](old,new,sources)
except AssertionError:
 # Exactly the same known source-indexing location changed by R365,
 # now measured on the separately compiled feature ON data layout;
 # no generalized column- or address-difference exemption.
 def get(mem,p,l):
  for addr,x in mem:
   if addr<=p and p+l<=addr+len(x):return x[p-addr:p-addr+l]
 candidates=[]
 for (addr,x),(_,y) in zip(m,n):
  for off in range((-addr)%4,len(x)-15,4):
   xx=struct.unpack_from('<IIII',x,off);yy=struct.unpack_from('<IIII',y,off)
   if xx[2:]!=(566,90) or yy[2:]!=(570,31) or xx[:2]!=yy[:2] or xx[1]!=13:continue
   if get(m,xx[0],xx[1])==get(n,yy[0],yy[1])==b'src/botany.rs':candidates.append((addr,x,y,off,xx,yy))
 assert len(candidates)==1
 addr,x,y,off,xx,yy=candidates[0]
 oldline,newline=[s.splitlines()[i-1]for s,i in zip(sources[b'src/botany.rs'],[566,570])]
 assert oldline[89:92]==newline[30:33]=='[j]'
 assert oldline.strip()=='let target=[ns[3],ns[1],ns[2]].iter().flatten().copied().find(|&j|u.cells[j].species==Species::Empty);'
 assert newline.strip()=='if u.cells[j].species!=Species::Empty{return false;}'
 assert sources[b'src/botany.rs'][1].splitlines()[570:573]==['                    #[cfg(test)] if quarter_bridge::blocks_whole(u,j){return false;}','                    true','                });']
 payload=b[11];assert new.count(payload)==1 and payload.count(y)==1;pos=new.find(payload)+payload.find(y)+off
 assert new[pos:pos+16]==y[off:off+16]
 derived=new[:pos+8]+x[off+8:off+16]+new[pos+16:]
 changed=[i for i,(u,v)in enumerate(zip(derived,new))if u!=v];assert changed==[pos+8,pos+12] and len(derived)==len(new)
 strict=ns['diagnose_multi'](old,derived,sources)
 special={'sameExactSourceToken':'[j]','memoryAddress':addr+off,'actualRawByteOffsets':changed,'oldLine':566,'oldColumn':90,'newLine':570,'newColumn':31,'derivedRemainderIsNotActualBinary':True}
total=sum(sum(u!=v for u,v in zip(x,y))for (_,x),(_,y)in zip(m,n))
assert total==strict['changedDataBytes']+(2 if special else 0)
v={'actualExactFinalSource':(P/'source').read_text().splitlines()[1],'actualOldImmutableONSource':'9e82b34603d8d1a3c6c59276a8072363b79a1c71','actualOriginalOFFNativeCount':203,'actualNewONFullNativePassed':204,'actualNewONNativeWasm104RowsExactlyPriorIndependentVerifiedON':True,'actualDirect480NativeControlsExactlyPriorON':True,'actualPriorStrictW0AndClosedDroughtReviewedONIntentTestNowPassed':True,'actualOldOriginalONFailureRetained':True,'actualNewONWasmSHA':sha(new),'actualOriginalONWasmSHA':sha(old),'actualAllNonDataSectionsIncludingCodeABIExact':True,'actualDataAddressesLengthsExact':True,'actualAllMappedDiagnosticBytes':total,'actualKnownSpecialDiagnosticCoordinate':special,'actualUnmodifiedStrictRemainder':strict,'actualRetainedPrior480EachModeFullNativeWasmEvidence':c['actualMissingNativeFullTickAndImmutableWasmProof'],'noReplayedOrdinaryFieldsOrProductPublication':True}
(P/'actual-final-on-proof.json').write_text(json.dumps(v,indent=2,sort_keys=True)+'\n')
