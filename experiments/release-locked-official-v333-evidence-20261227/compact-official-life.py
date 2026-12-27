#!/usr/bin/env python3
"""Retain original official raw ZIP losslessly by reusing the already archived
identical compressed members from exact #129 preflight raw ZIP. No generated
individual/ecology data and no claim that separately executed ZIPs were equal."""
import base64,hashlib,io,json,struct,sys,zipfile
from pathlib import Path
H=lambda b:hashlib.sha256(b).hexdigest()
J=lambda b:hashlib.sha1(('blob '+str(len(b))+'\0').encode()+b).hexdigest()
REC=lambda b:dict(bytes=len(b),sha256=H(b),git=J(b))
B64=lambda b:base64.b64encode(b).decode()
UN=lambda s:base64.b64decode(s,validate=True)
PRE='173c762ba62f2d51854a73e28060129e1b3cbdcd3816a83c1ae9627be06e1fe6'
ACT='36b2e3dc10b3e901165876e8de28345d5114344d54db2654bc7c2091796c43da'
def members(raw):
 with zipfile.ZipFile(io.BytesIO(raw))as z:
  assert len(z.namelist())==len(set(z.namelist()))==603
  assert all(not i.is_dir() and i.flag_bits==8 for i in z.infolist())
  info=sorted(z.infolist(),key=lambda i:i.header_offset)
  assert info[0].header_offset==0
  for n,i in enumerate(info):
   off=i.header_offset;assert raw[off:off+4]==b'PK\x03\x04'
   namelen,extralen=struct.unpack_from('<HH',raw,off+26)
   start=off+30+namelen+extralen;end=start+i.compress_size
   tail=(info[n+1].header_offset if n+1<len(info)else z.start_dir)
   descriptor=raw[end:tail];assert len(descriptor)==16 and descriptor[:4]==b'PK\x07\x08'
   yield i.filename,raw[off:start],raw[start:end],descriptor
def emit(prior,actual):
 assert H(prior)==PRE and H(actual)==ACT
 old={n:dat for n,hdr,dat,desc in members(prior)}
 with zipfile.ZipFile(io.BytesIO(actual))as z:central=actual[z.start_dir:]
 rows=[]
 for n,h,d,t in members(actual):
  assert old[n]==d
  rows.append(dict(path=n,compressed=REC(d),header=B64(h),descriptor=B64(t)))
 p=dict(scope='actual official #333 original LIFE ZIP compact raw restoration recipe; all 603 compressed member byte sequences exact already frozen preflight #129; official local headers, data descriptors, complete central directory and member order preserved separately',actualOriginalArtifact=18002932537,preflightExactArchiveCommit='ee90c68b79a4b18c6403b1f59eec20c86457f9a7',preflightOriginalArtifact=18000169787,prior=REC(prior),actual=REC(actual),members=rows,centralDirectory=B64(central))
 assert restore(prior,p)==actual
 return p
def restore(prior,p):
 assert H(prior)==PRE and REC(prior)==p['prior']
 old={n:d for n,h,d,t in members(prior)};out=bytearray()
 for r in p['members']:
  d=old[r['path']];assert REC(d)==r['compressed']
  out+=UN(r['header']);out+=d;out+=UN(r['descriptor'])
 out+=UN(p['centralDirectory']);actual=bytes(out)
 assert len(p['members'])==len(old)==603==len({r['path']for r in p['members']})
 assert H(actual)==ACT and REC(actual)==p['actual']
 with zipfile.ZipFile(io.BytesIO(actual))as z:
  assert z.testzip() is None
 return actual
if __name__=='__main__':
 mode=sys.argv[1];prior=Path(sys.argv[2]).read_bytes()
 if mode=='seal':
  actual=Path(sys.argv[3]).read_bytes();p=emit(prior,actual);print(json.dumps(p,separators=(',',':'),ensure_ascii=False))
 elif mode=='restore':
  p=json.loads(Path(sys.argv[3]).read_bytes());out=Path(sys.argv[4]);assert not out.exists();out.write_bytes(restore(prior,p))
 else:raise SystemExit('seal or restore')
