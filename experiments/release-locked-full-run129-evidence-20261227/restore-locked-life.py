#!/usr/bin/env python3
from pathlib import Path
import base64,hashlib,json,sys,zipfile,io
D=Path(sys.argv[1]);out=Path(sys.argv[2]);assert not out.exists()
H=lambda b:hashlib.sha256(b).hexdigest()
m=json.loads((D/'locked-life-parts.json').read_bytes())
assert m['actualArtifact']==18000169787 and m['rawBytes']==2086578 and m['rawSHA256']=='173c762ba62f2d51854a73e28060129e1b3cbdcd3816a83c1ae9627be06e1fe6'
raw=bytearray()
for r in m['parts']:
 p=(D/r['path']).read_bytes();assert len(p)==r['storedBytes'] and p.endswith(b'\n') and r['offset']==len(raw)
 b=base64.b64decode(p[:-1],validate=True);assert len(b)==r['rawBytes'] and H(b)==r['rawSHA256'];raw+=b
assert len(raw)==m['rawBytes'] and H(raw)==m['rawSHA256']
with zipfile.ZipFile(io.BytesIO(raw))as z:assert z.testzip()is None and len(z.namelist())==603
out.write_bytes(raw);print(len(raw),H(raw))
