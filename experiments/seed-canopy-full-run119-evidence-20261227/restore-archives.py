#!/usr/bin/env python3
"""Restore the exact two original #119 ZIPs from the durable ordered parts."""
import sys
from pathlib import Path
import base64,hashlib,json
P=Path(__file__).resolve().parent
M=json.loads((P/'manifest.json').read_text())
out=Path(sys.argv[1]);out.mkdir(parents=True,exist_ok=True)
H=lambda b:hashlib.sha256(b).hexdigest()
for a in M['newOriginals']:
    raw=bytearray()
    for p in a['parts']:
        s=(P/p['file']).read_bytes()
        assert len(s)==p['encodedSize']
        assert hashlib.sha1(b'blob '+str(len(s)).encode()+b'\0'+s).hexdigest()==p['encodedGitBlob']
        b=base64.b64decode(s.strip(),validate=True)
        assert len(raw)==p['offset'] and len(b)==p['rawSize'] and H(b)==p['rawSha256']
        raw.extend(b)
    assert len(raw)==a['rawSize'] and H(raw)==a['rawSha256']
    f=out/(a['name']+'.zip')
    with f.open('xb') as w:w.write(raw)
    print(f.name,len(raw),H(raw))
