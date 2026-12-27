#!/usr/bin/env python3
"""Passive structural byte diagnosis of actual failed OFF exact comparison.
Read-only: no WASM mutation, no gate change, no runtime/CI action.
"""
from pathlib import Path
import hashlib,struct,json,re,collections
root=Path('sand-shared-bed-priority-source-original-20261227')
patch=Path('sand-shared-bed-last-unit-priority-candidate-20261227.patch').read_text()
sha=lambda b:hashlib.sha256(b).hexdigest()
git=lambda b:hashlib.sha1(b'blob '+str(len(b)).encode()+bytes([0])+b).hexdigest()
assert sha(patch.encode())=='41b3323c4a754235de10a2deec4c38471c5471a013eaa8daab92751fdc0617b6'
paths=[Path('sand-r390-r391-r392-evidence-20261227/public-v330/867aef13b9199a2a132b.module.wasm'),Path('sand-shared-bed-priority-run-52111215189/shared-bed-priority-off/actual.wasm')]
bs=[p.read_bytes() for p in paths]
assert [sha(b) for b in bs]==['87c818e03d87c709eb87b3eeb3b474c7579de770cd76b3e88d8b4858f950744d','6cb2d9266fba3067015da1a6dbd9e915a4c798828b50e07e4d91d3c450af509c']
assert len(bs[0])==len(bs[1])==208104
def leb(b,i,signed=False):
 n=0;k=0
 while True:
  x=b[i];i+=1;n|=(x&127)<<k;k+=7
  if not x&128:
   if signed and x&64:n-=1<<k
   return n,i
def sections(b):
 i=8;assert b[:8]==b'\x00asm\x01\x00\x00\x00'
 out=[]
 while i<len(b):
  t=b[i];size,q=leb(b,i+1);end=q+size;data=b[q:end]
  assert len(data)==size
  name=''
  if t==0:n,k=leb(data,0);name=data[k:k+n].decode()
  out.append(dict(id=t,name=name,bytes=size,sha256=sha(data),offset=q,end=end));i=end
 assert i==len(b)
 return out
def segments(b,section):
 n,i=leb(b,section['offset']);out=[]
 for j in range(n):
  flags,i=leb(b,i);assert flags==0
  assert b[i]==0x41
  addr,i=leb(b,i+1,True);assert b[i]==0xb
  size,i=leb(b,i+1);payload=b[i:i+size];assert len(payload)==size
  out.append((addr,i,payload));i+=size
 assert i==section['end']
 return out
sec0,sec1=map(sections,bs)
assert len(sec0)==len(sec1)==13
sect=[]
for a,b in zip(sec0,sec1):
 assert {k:v for k,v in a.items() if k!='sha256'}=={k:v for k,v in b.items() if k!='sha256'}
 sect.append(dict(id=a['id'],name=a['name'],bytes=a['bytes'],oldSHA256=a['sha256'],offSHA256=b['sha256'],identical=a==b))
assert [x['id'] for x in sect if not x['identical']]==[11]
s0,s1=[segments(b,next(x for x in sc if x['id']==11)) for b,sc in zip(bs,[sec0,sec1])]
assert [(m,i,len(v)) for m,i,v in s0]==[(m,i,len(v)) for m,i,v in s1]
def sources():
 out={}
 expected={
  'crate/src/botany.rs':('31fb7542bd415be46864545720be5a4d1ce141e9','340b6880d2503c34bae1fb39de19244527f7b785'),
  'crate/src/shared_bed.rs':('4b9a1cdae6081dca3c8350a4a36f294c410bc9ca','7dcf4e5c9748fd27edc330c341385899d0bb3e9d')}
 for path,(oldgit,newgit) in expected.items():
  original=(root/path).read_bytes();assert git(original)==oldgit
  original_lines=original.decode().splitlines(keepends=True)
  body=patch.split('diff --git a/'+path+' b/'+path+'\n',1)[1].split('\ndiff --git ',1)[0]
  if not body.endswith('\n'):body+='\n'
  lines=body.splitlines(keepends=True);new=[];p=0;line_map={};hunks=0
  i=2
  while i<len(lines):
   h=re.match(r'^@@ -(\d+),(\d+) \+(\d+),(\d+) @@',lines[i]);assert h,lines[i]
   start,oldn,newstart,newn=map(int,h.groups());i+=1;hunks+=1
   while p<start-1:new.append(original_lines[p]);p+=1;line_map[p]=len(new)
   assert p==start-1 and len(new)==newstart-1
   used_old=used_new=0
   while i<len(lines) and not lines[i].startswith('@@ '):
    line=lines[i];i+=1;kind=line[0];content=line[1:]
    if kind in ' -':
     assert original_lines[p]==content,(path,p,line,original_lines[p]);p+=1;used_old+=1
    if kind in ' +':
     new.append(content);used_new+=1
    if kind==' ':line_map[p]=len(new)
    assert kind in ' +-'
   assert (used_old,used_new)==(oldn,newn),(path,used_old,used_new,oldn,newn)
  while p<len(original_lines):new.append(original_lines[p]);p+=1;line_map[p]=len(new)
  bb=''.join(new).encode();assert git(bb)==newgit,(path,git(bb),newgit)
  out[path.removeprefix('crate/')]=(original_lines,new,line_map,oldgit,newgit,hunks)
 return out
src=sources()
diff=[i for i,(a,b) in enumerate(zip(*bs)) if a!=b]
assert len(diff)==71
records={}
for offset in diff:
 matches=[]
 for o in range(offset-11,offset-7):
  ptr,n,line,col=struct.unpack_from('<IIII',bs[0],o)
  ptr2,n2,line2,col2=struct.unpack_from('<IIII',bs[1],o)
  if (ptr,n,col)==(ptr2,n2,col2) and line!=line2 and 0<n<100 and 0<col<250:
   for addr,_,payload in s0:
    if addr<=ptr<addr+len(payload) and ptr+n<=addr+len(payload):
     name=payload[ptr-addr:ptr-addr+n].decode(errors='replace')
     if name in src:matches.append((o,name,ptr,n,line,line2,col))
 assert len(matches)==1,(offset,matches)
 o,name,ptr,n,line,line2,col=matches[0]
 old,new,mapping,oldgit,newgit,hunks=src[name]
 assert mapping[line]==line2,(name,line,line2,mapping.get(line))
 assert old[line-1]==new[line2-1],(name,line,line2)
 r=records.setdefault(o,dict(recordFileOffset=o,filename=name,filenameMemoryAddress=ptr,filenameLength=n,originalLine=line,newLine=line2,column=col,sourceLineSHA256=sha(old[line-1].encode()),differentByteOffsets=[]))
 r['differentByteOffsets'].append(offset)
assert len(records)==69
assert sorted(x for r in records.values() for x in r['differentByteOffsets'])==diff
result=dict(scope='actual failed OFF byte-exact diagnosis, no binary edits or release',
 publicSHA256=sha(bs[0]),actualOffSHA256=sha(bs[1]),bytes=len(bs[0]),sections=sect,
 differingBytes=len(diff),allActualByteChangesIdentifiedAsSourceLocationLineFields=True,
 sourceLocationRecordCount=len(records),countsBySourceAndDelta=[dict(file=k[0],delta=k[1],count=n) for k,n in sorted(collections.Counter((r['filename'],r['newLine']-r['originalLine']) for r in records.values()).items())],
 originalAndCandidateSourceBlobProof=[dict(file=k,oldGit=v[3],newGit=v[4],hunks=v[5]) for k,v in src.items()],
 actualRecords=list(records.values()),offExactGate='failed unchanged',codeSectionIdentical=True,
 boundary='Actual OFF binary is not byte-identical. All actual differences are location line values pointing to identical original code lines; the production code section and all other sections match. No inferred release waiver; no synthetic replacement or rewritten binary.')
print(json.dumps(result,indent=2))
