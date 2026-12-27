#!/usr/bin/env python3
"""Select only the real #116 grass candidate archive, verify all originals."""
from pathlib import Path
import sys,hashlib,json,base64,io,zipfile
sha=lambda b:hashlib.sha256(b).hexdigest()
git=lambda b:hashlib.sha1(b'blob '+str(len(b)).encode()+bytes([0])+b).hexdigest()
p=Path(sys.argv[1]);dest=Path(sys.argv[2]);assert not dest.exists();dest.mkdir()
b=(p/'manifest.json').read_bytes();assert git(b)=='0e104425a6bc6f0006ba917ae7c12ece65b7282c'
m=json.loads(b);a=next(z for z in m['actualOriginalZIPs']if z['artifactId']==17981420500)
raw=base64.decodebytes((p/a['encodedPath']).read_bytes())
assert len(raw)==104392==a['raw']['bytes'] and sha(raw)==a['raw']['sha256']=='384ce427bce77e5707dce31e2a2ce749c534d7d16a8aba746a96c887fb819761'
assert git(raw)==a['raw']['git']
with zipfile.ZipFile(io.BytesIO(raw))as z:
 assert z.testzip()is None and len(z.namelist())==16 and set(z.namelist())==set(a['entries'])
 for f in z.infolist():
  n=Path(f.filename);assert not n.is_absolute()and'..'not in n.parts
  q=z.read(f);v=a['entries'][f.filename];assert len(q)==v['bytes']and sha(q)==v['sha256']and git(q)==v['git']
 seal=z.read('evidence.sha256').decode().splitlines();assert len(seal)==15
 for l in seal:
  h,k=l.split(None,1);assert sha(z.read(k.strip().removeprefix('./')))==h
 selected=z.read('actual-field/actual-native-lineage.ndjson');trial=z.read('actual-field/actual-terminal-trial.json');r=json.loads(trial)['records']
 rows=[json.loads(l)for l in selected.splitlines()]
 assert rows[-1]['kind']=='actual-complete' and rows[-1]['arm']=='organic-mineral'
 assert rows[-1]['actualPaidOrganicMinerals']==129
 assert len([x for x in rows if x['kind']in('actual-native-D0','actual-native-day')])==40
 ids=[i for i,x in enumerate(r)if x['species']=='Seed'and x['parent']is not None and x['parent']<100 and x['finish']is not None and x['finish'][1]=='Eaten']
 assert len(ids)==262
 (dest/'native-reference.ndjson').write_bytes(selected);(dest/'terminal-trial.json').write_bytes(trial)
 print(json.dumps(dict(artifactId=17981420500,rawSHA256=sha(raw),nativeReferenceSHA256=sha(selected),terminalTrialSHA256=sha(trial),
  realF0EatenSeedIds=len(ids),dailyRows=40),indent=2))
