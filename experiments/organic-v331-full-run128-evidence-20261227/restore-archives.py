#!/usr/bin/env python3
"""Restore exactly one original archive per actual #128 source proof from ordered normal size ranges."""
from pathlib import Path
import json,base64,hashlib,sys
D=Path(__file__).resolve().parent;out=Path(sys.argv[1]);out.mkdir(parents=True,exist_ok=True)
m=json.loads((D/'manifest.json').read_text())
h=lambda b:hashlib.sha256(b).hexdigest()
g=lambda b:hashlib.sha1(('blob '+str(len(b))+'\0').encode()+b).hexdigest()
for x in m['newOriginals']:
 chunks=[];offset=0
 for p in x['parts']:
  assert p['offset']==offset
  e=(D/p['file']).read_bytes();assert len(e)==p['encodedSize'] and h(e)==p['encodedSha256'] and g(e)==p['encodedGitBlob']
  b=base64.b64decode(e,validate=False);assert len(b)==p['rawSize'] and h(b)==p['rawSha256']
  chunks.append(b);offset+=len(b)
 b=b''.join(chunks)
 assert len(b)==x['rawSize'] and h(b)==x['rawSha256'] and g(b)==x['rawGit']
 dest=out/(x['name']+'.zip');dest.write_bytes(b)
 print(x['artifactId'],len(b),h(b))
