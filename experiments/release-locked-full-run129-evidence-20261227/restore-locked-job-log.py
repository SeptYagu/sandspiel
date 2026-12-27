#!/usr/bin/env python3
"""Restore the exact decoded GitHub locked #129 job log from the four
lossless compressed original ranges; independently verify every seal."""
from pathlib import Path
import base64,hashlib,json,sys
D=Path(sys.argv[1]);out=Path(sys.argv[2]);assert not out.exists()
H=lambda b:hashlib.sha256(b).hexdigest()
m=json.loads((D/'locked-job-log-lz-manifest.json').read_bytes())
assert (m['run'],m['job'])==(52172863449,161331840535)
assert m['rawUTF8Bytes']==6579311 and m['rawSHA256']=='cf28e454626dfaa94b647b1fd6a3088087247c3304a71454f9860cd91b1a1ef9'
parts=[]
for r in m['parts']:
 p=D/r['path'];raw=p.read_bytes();assert len(raw)==r['storedBytes'] and raw.endswith(b'\n')
 b=base64.b64decode(raw[:-1],validate=True);assert r['offset']==sum(map(len,parts)) and len(b)==r['compressedBytes'] and H(b)==r['compressedSHA256'];parts.append(b)
compressed=b''.join(parts);assert len(compressed)==m['compressedBytes'] and H(compressed)==m['compressedSHA256']
i=0;data=bytearray()
while i<len(compressed):
 typ=compressed[i];i+=1
 if typ==0:
  n=int.from_bytes(compressed[i:i+2],'little');i+=2;assert n and i+n<=len(compressed)
  data+=compressed[i:i+n];i+=n
 elif typ==1:
  distance=int.from_bytes(compressed[i:i+3],'little');n=int.from_bytes(compressed[i+3:i+5],'little');i+=5
  assert 1<=distance<=len(data) and n>=8
  for _ in range(n):data.append(data[-distance])
 else:raise ValueError('unknown compression token')
 assert len(data)<=m['rawUTF8Bytes']
assert len(data)==m['rawUTF8Bytes'] and H(data)==m['rawSHA256'];data.decode('utf-8',errors='strict')
out.write_bytes(data);print(len(data),H(data))
