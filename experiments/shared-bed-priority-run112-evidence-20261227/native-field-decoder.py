#!/usr/bin/env python3
"""Passive proposal: verify existing and new actual raw archives, extract only
the chosen genuine initial state and actual daily/D1 reference files."""
from pathlib import Path
import sys, json, hashlib, base64, tarfile, io
sha=lambda b:hashlib.sha256(b).hexdigest()
def git(b):return hashlib.sha1(b'blob '+str(len(b)).encode()+bytes([0])+b).hexdigest()
def raw_members(encoded,archive,expected):
 b=base64.b64decode(encoded.read_bytes(),validate=False)
 assert len(b)==archive['bytes'] and sha(b)==archive['sha256'] and git(b)==archive['git']
 out={}
 with tarfile.open(fileobj=io.BytesIO(b),mode='r:xz') as t:
  for f in t.getmembers():
   assert f.isfile() and not Path(f.name).is_absolute() and '..' not in Path(f.name).parts
   assert f.name not in out and f.name in expected
   data=t.extractfile(f).read();s=expected[f.name]
   assert len(data)==s['bytes'] and sha(data)==s['sha256'] and git(data)==s['git'],f.name
   out[f.name]=data
 assert set(out)==set(expected)
 return out
new,old,arm,name,out=sys.argv[1:];new,old,out=map(Path,(new,old,out));assert arm in ('stock','priority') and name in ('grass-300','wet-300')
out.mkdir(exist_ok=False)
manifest=json.loads((new/'manifest.json').read_text())
def bundle(label):
 a=manifest['bundles'][label]
 return raw_members(new/a['encodedPath'],a['compressed'],a['members'])
opening=bundle('native-opening-d1')
cycle=bundle('normal-cycle')
base='sand-shared-bed-priority-native-openings-20261227/'+arm+'-'+name+'/'
paths=[base+x for x in ['opening.json','cells.bin','birth.bin','temperature.bin','wind.bin','burn.bin']]
(out/'opening').mkdir()
for p in paths:(out/'opening'/Path(p).name).write_bytes(opening[p])
d1='sand-shared-bed-priority-native-d1-20261227/'+arm+'-'+name+'-state.json'
(out/'d1.json').write_bytes(opening[d1])
if arm=='stock':
 b=(old/'manifest.json').read_bytes()
 assert git(b)=='3b9772230cfa00cbf830bbd5bf3354bb2309d5af'
 m=json.loads(b)
 archived=raw_members(old/'actual-data.tar.xz.b64',m['xzArchive'],m['rawOriginalMembers'])
 p='sand-mite-100mother-continuous-stock-'+name+'-actual-20261227.ndjson'
 # Actual stock original from independently retained earlier research; no new fake baseline.
 data=archived[p]
else:data=cycle['sand-shared-bed-priority-normal-cycle-52111215189/'+name+'-actual.ndjson']
(out/'actual-wasm-daily.ndjson').write_bytes(data)
rows=[json.loads(l) for l in data.splitlines()]
assert rows[-1]['kind']=='real-compute'
meta=json.loads((out/'opening'/'opening.json').read_bytes());day1=json.loads((out/'d1.json').read_bytes())
assert rows[0]['engine']==meta['engine']==day1['engine']==arm
assert rows[0]['wasmSha256']==meta['wanted']==day1['wanted']
assert rows[0]['opening']==meta['opening']==day1['opening'] and rows[0]['birthOpening']==meta['birthOpening']==day1['birthOpening']
assert len(meta['founders'])==len(set(meta['founders']))==100
ref=next(r for r in rows if r.get('tick')==day1['tick'])
assert ref['cellsSha']==day1['cellsSha'] and ref['birthSha']==day1['birthSha']
harness=(new/'native-mother-field-test.rs').read_bytes()
s=next(x for x in manifest['payload'] if x['path']=='native-mother-field-test.rs')
assert len(harness)==s['bytes'] and sha(harness)==s['sha256'] and git(harness)==s['git']
print(json.dumps(dict(scope='actual original fixture and exact actual references verified',arm=arm,map=name,originalDailySHA256=sha(data),harnessSHA256=sha(harness),opening=meta['opening'],birth=meta['birthOpening'],day1=day1['cellsSha']),indent=2))
