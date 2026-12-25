"""Read-only exact executable/data relocation proof for two immutable official WASM builds."""
import difflib,struct,collections,hashlib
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
def ins(b,p):
 start=p;op=b[p];p+=1;arg=[]
 def u():
  nonlocal p
  v,p=leb(b,p);arg.append(v);return v
 def sg():
  nonlocal p
  v,p=leb(b,p,True);arg.append(v);return v
 if op in(2,3,4,6,0xd0):sg()
 elif op in(0x0c,0x0d,0x10,0x12,0x14,0x20,0x21,0x22,0x23,0x24,0x25,0x26,0x3f,0x40,0xd2):u()
 elif op in(0x11,0x13):u();u()
 elif op==0x0e:
  n=u()
  for _ in range(n+1):u()
 elif op==0x1c:
  n=u();arg.append(tuple(b[p:p+n]));p+=n
 elif 0x28<=op<=0x3e:u();u()
 elif op in(0x41,0x42):sg()
 elif op in(0x43,0x44):
  n=4 if op==0x43 else 8;arg.append(b[p:p+n].hex());p+=n
 elif op==0xfc:
  sub=u()
  if sub in(8,10,12,14):u();u()
  elif sub in(9,11,13,15,16,17):u()
  else:assert 0<=sub<=7,('unexpected fc',sub,start)
 elif op in(0x00,0x01,0x05,0x0b,0x0f,0x1a,0x1b,0xd1)or 0x45<=op<=0xc4:pass
 else:raise ValueError(('unhandled opcode',hex(op),start))
 return p,(op,tuple(arg),start,p)
def funcs(code):
 n,p=leb(code,0);out=[]
 for fi in range(n):
  sz,p=leb(code,p);end=p+sz;nl,p=leb(code,p);locals=[]
  for _ in range(nl):
   count,p=leb(code,p);typ=code[p];p+=1;locals.append((count,typ))
  ops=[]
  while p<end:p,v=ins(code,p);ops.append(v)
  assert p==end;out.append((locals,ops))
 assert p==len(code);return out
def globals_(data):
 n,p=leb(data,0);r=[]
 for i in range(n):
  t,m=data[p:p+2];p+=2;ops=[]
  while True:
   p,x=ins(data,p);ops.append(x)
   if x[0]==0x0b:break
  r.append((t,m,ops))
 assert p==len(data);return r

def verify(old,new,oldsource,newsource):
 oldsha=hashlib.sha256(old).hexdigest();newsha=hashlib.sha256(new).hexdigest()
 a=sections(old);b=sections(new);assert set(a)==set(b)
 assert all(a[k]==b[k]for k in a if k not in(6,10,11))
 # Finite, independently inspected static layout for these exact compiled binaries.
 # This is artifact verification, not a product rule or a geometric heuristic.
 assert oldsha=='73973a6286ddf31ea8657ab144abf8cabcb77c5b27e54e5870228786d1145ca1'
 assert newsha=='9f34f6f6f0a945918aa6afdd2dff57a2471c2be6535bd86d500529bf1d77d7b1'
 def r(x):
  y=x-1048576
  if y<2060:return x
  if y<2229:return x+32
  if y<2232:return None
  if y<2264:return x-172
  if y<2289:return x-3
  if y<2290:return None
  if x<1060380+669:return x-4
  if x<1060380+673:return None
  if x<=1062600:return x-8
  return x
 # All function local declarations, opcodes, types, branch/call indexes and
 # constants must match, except witnessed static-address relocation.
 F=funcs(a[10]);G=funcs(b[10]);assert len(F)==len(G)==245
 total=changes=0
 def ops(aa,bb):
  nonlocal total,changes
  assert len(aa)==len(bb)
  for (o,x,_,_),(q,y,_,_)in zip(aa,bb):
   assert o==q
   z=list(x);k=0 if o==0x41 else 1 if 0x28<=o<=0x3e else None
   if k is not None and 1048576<=x[k]<=1062600:z[k]=r(x[k])
   assert tuple(z)==y,(o,x,y,z)
   total+=1;changes+=x!=y
 for (al,aa),(bl,bb)in zip(F,G):
  assert al==bl;ops(aa,bb)
 assert (total,changes)==(92049,1399)
 instructions=total;relocatedInstructions=changes
 ag=globals_(a[6]);bg=globals_(b[6]);assert len(ag)==len(bg)==3
 for (t,m,x),(tt,mm,y)in zip(ag,bg):
  assert (t,m)==(tt,mm);ops(x,y)
 assert changes-relocatedInstructions==2
 # Compare every byte of initialized data after the layout bijection; only
 # dropped bytes proven zero padding and real static pointer/Location fields
 # may differ. No arbitrary exemptions or output selection.
 sa=segments(a[11]);sb=segments(b[11])
 ma={x+i:c for x,d in sa for i,c in enumerate(d)}
 mb={x+i:c for x,d in sb for i,c in enumerate(d)}
 mapped={r(k):v for k,v in ma.items()if r(k)is not None}
 gone=[(k,v)for k,v in ma.items()if r(k)is None]
 assert gone==[(1050805,0),(1050806,0),(1050807,0),(1050865,0),(1061049,0),(1061050,0),(1061051,0),(1061052,0)]
 assert (len(ma),len(mb),len(mapped))==(13434,13426,13426)
 assert mapped.keys()==mb.keys()
 mismatch={k for k,v in mapped.items()if v!=mb[k]};cover=set();assert len(mismatch)==40
 oldlines=oldsource.splitlines();newlines=newsource.splitlines()
 lines={i+k+1:j+k+1 for i,j,n in difflib.SequenceMatcher(None,oldlines,newlines,autojunk=False).get_matching_blocks()for k in range(n)}
 def bs(m,x,n):return bytes(m[k]for k in range(x,x+n))
 def word(m,x):return struct.unpack('<I',bs(m,x,4))[0]
 diagnostics=[]
 for addr,data in sa:
  for x in range(addr+(-addr)%4,addr+len(data)-15,4):
   y=r(x)
   if y is None or not(mismatch&set(range(y+8,y+12))):continue
   try:
    p,n,l,c=struct.unpack('<IIII',bs(ma,x,16));q,nn,ll,cc=struct.unpack('<IIII',bs(mb,y,16))
    if not(0<n<=200 and n==nn and c==cc and lines.get(l)==ll and r(p)==q):continue
    name=bs(ma,p,n)
    if not(name.endswith(b'fauna.rs')and name==bs(mb,q,nn)):continue
   except (KeyError,struct.error):continue
   dd=mismatch&set(range(y+8,y+12));assert not(dd&cover)
   cover|=dd;diagnostics.append({'oldAddress':x,'newAddress':y,'file':name.decode(),'oldLine':l,'newLine':ll,'column':c})
 assert len(diagnostics)==37
 pointers=[];address_words=0
 # All contiguous four-byte static words, including unaligned address-like
 # words, must agree under the same relocation. No unexplained pointer change.
 for addr,data in sa:
  for x in range(addr,addr+len(data)-3):
   y=r(x)
   if y is None or any(r(x+i)!=y+i for i in range(4)):continue
   p=word(ma,x);q=word(mb,y)
   if 1048576<=p<=1062600:
    address_words+=1;assert r(p)==q
    if p!=q:
     dd=mismatch&set(range(y,y+4));assert dd
     if x in(1062048,1062052,1062056):
      assert not(dd&cover);cover|=dd;pointers.append({'oldAddress':x,'newAddress':y,'oldPointer':p,'newPointer':q})
     else:
      # A pointer word belonging to a relocated Location's identical
      # string/record bytes can be covered by its matching old mapped bytes.
      assert not(dd-cover),(x,y,p,q,dd-cover)
 assert address_words==584
 assert len(pointers)==3 and cover==mismatch
 return {'oldWasmSHA':oldsha,'newWasmSHA':newsha,'allOtherNonCustomSectionsEqual':True,'functions':len(F),'instructions':instructions,'staticAddressRelocatedInstructions':relocatedInstructions,'staticAddressRelocatedGlobals':changes-relocatedInstructions,'oldDataBytes':len(ma),'newDataBytes':len(mb),'removedZeroPaddingBytes':len(gone),'allDataBytesAccounted':True,'actualRustLocationLineChanges':diagnostics,'actualStaticPointerWordChanges':pointers,'allContiguousAddressLikeWordsVerified':address_words,'unexplained':0}
