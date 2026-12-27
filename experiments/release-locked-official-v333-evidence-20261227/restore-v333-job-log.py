#!/usr/bin/env python3
"""Restore the exact decoded GitHub official #333 job log from the three
lossless compressed original ranges; independently verify every seal."""
from pathlib import Path
import base64,hashlib,json,sys
D=Path(sys.argv[1]);out=Path(sys.argv[2]);assert not out.exists()
H=lambda b:hashlib.sha256(b).hexdigest()
m=json.loads((D/'v333-official-job-log-lz-manifest.json').read_bytes())
assert (m['run'],m['job'])==(52177510405,161346959203)
assert m['rawUTF8Bytes']==6565149 and m['rawSHA256']=='a320171edad0842f0ed42bc86ddf9e5bd3fdfe986eb66f9e1138af3660caa7e5'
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
