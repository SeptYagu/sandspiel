#!/usr/bin/env python3
"""Lossless actual full #129 ZIP using exact already archived #128 compressed
members when equal, preserving new original bytes otherwise. No regeneration."""
import base64,hashlib,io,json,struct,sys,zipfile
from pathlib import Path
H=lambda b:hashlib.sha256(b).hexdigest()
J=lambda b:hashlib.sha1(('blob '+str(len(b))+'\0').encode()+b).hexdigest()
R=lambda b:dict(bytes=len(b),sha256=H(b),git=J(b))
B=lambda b:base64.b64encode(b).decode()
U=lambda s:base64.b64decode(s,validate=True)
PRE='4d42d26f9c4ba3657f3c7ffb4e4443750e2d7001694030bf0d42fdf2ba6a2d12'
ACT='a1d89e3978f42e4bc427884f8a75bb6eb5f593deedcc8741462fd18cf424f265'
def members(raw):
 with zipfile.ZipFile(io.BytesIO(raw))as z:
  assert len(z.namelist())==len(set(z.namelist()))
  info=sorted(z.infolist(),key=lambda i:i.header_offset);assert info[0].header_offset==0
  for k,i in enumerate(info):
   off=i.header_offset;assert raw[off:off+4]==b'PK\x03\x04'
   n,e=struct.unpack_from('<HH',raw,off+26);start=off+30+n+e;end=start+i.compress_size
   tail=(info[k+1].header_offset if k+1<len(info)else z.start_dir)
   t=raw[end:tail];assert len(t)==16 and t[:4]==b'PK\x07\x08'
   yield i.filename,raw[off:start],raw[start:end],t
def seal(prior,actual):
 assert H(prior)==PRE and H(actual)==ACT
 x={H(data):(name,data)for name,h,data,t in members(prior)}
 with zipfile.ZipFile(io.BytesIO(actual))as z:central=actual[z.start_dir:]
 rows=[]
 for n,h,d,t in members(actual):
  r=dict(path=n,compressed=R(d),header=B(h),descriptor=B(t))
  if H(d)in x:assert x[H(d)][1]==d;r['priorPath']=x[H(d)][0]
  else:r['actualNewCompressedBase64']=B(d)
  rows.append(r)
 assert len(rows)==64
 p=dict(scope='Exact original #129 full qualification ZIP lossless compact restoration with earlier actual archived #128 original',actualArtifact=18002876411,priorArtifact=17997893608,priorArchiveCommit='b04e3126236d74c4f52dad2f247d1998fb8d3f2d',prior=R(prior),actual=R(actual),members=rows,central=B(central))
 assert restore(prior,p)==actual
 return p
def restore(prior,p):
 assert H(prior)==PRE and R(prior)==p['prior'];x={n:d for n,h,d,t in members(prior)};out=bytearray()
 for r in p['members']:
  d=x[r['priorPath']]if 'priorPath'in r else U(r['actualNewCompressedBase64'])
  assert R(d)==r['compressed'];out+=U(r['header']);out+=d;out+=U(r['descriptor'])
 out+=U(p['central']);actual=bytes(out)
 assert len(p['members'])==64==len({r['path']for r in p['members']})
 assert H(actual)==ACT and R(actual)==p['actual']
 with zipfile.ZipFile(io.BytesIO(actual))as z:assert z.testzip()is None
 return actual
if __name__=='__main__':
 prior=Path(sys.argv[2]).read_bytes()
 if sys.argv[1]=='seal':print(json.dumps(seal(prior,Path(sys.argv[3]).read_bytes()),separators=(',',':')))
 elif sys.argv[1]=='restore':
  out=Path(sys.argv[4]);assert not out.exists();out.write_bytes(restore(prior,json.loads(Path(sys.argv[3]).read_bytes())))
 else:raise SystemExit('seal or restore')
