#!/usr/bin/env python3
"""Read only the exact original stock-wet native field artifact already
permanently frozen in #113; verify all original bytes before selected extraction."""
from pathlib import Path
import sys,hashlib,json,base64,zipfile,io
sha=lambda b:hashlib.sha256(b).hexdigest()
git=lambda b:hashlib.sha1(b'blob '+str(len(b)).encode()+bytes([0])+b).hexdigest()
d=Path(sys.argv[1]);out=Path(sys.argv[2]);assert not out.exists()
b=(d/'manifest.json').read_bytes();assert git(b)=='cfa9f30350eea4d79e4ca9f621113b5370d5ee16'
m=json.loads(b)
a=next(x for x in m['actualOriginalZIPs']if x['artifactId']==17978705189)
assert a['name']=='native-real-100-mother-stock-wet-300'
raw=base64.b64decode((d/a['encodedPath']).read_bytes(),validate=False)
assert len(raw)==70644==a['raw']['bytes']
assert sha(raw)==a['raw']['sha256']=='67370c5edc4ebfa7fecfef8eb397bb6d2ebee0ff18f7bbb949d2c0d1c18916a0'
assert git(raw)==a['raw']['git']
with zipfile.ZipFile(io.BytesIO(raw)) as z:
 assert z.testzip() is None
 assert set(z.namelist())==set(a['entries']) and len(z.namelist())==12
 for f in z.infolist():
  p=Path(f.filename);assert not p.is_absolute()and'..'not in p.parts
  q=z.read(f);s=a['entries'][f.filename]
  assert len(q)==s['bytes'] and sha(q)==s['sha256']and git(q)==s['git']
 seal=z.read('evidence.sha256').decode().splitlines();assert len(seal)==11
 for line in seal:
  h,k=line.split(None,1);k=k.strip().removeprefix('./');assert sha(z.read(k))==h
 actual=z.read('actual-field/actual-native-lineage.ndjson')
 terminal=z.read('actual-field/actual-terminal-trial.json')
 assert sha(terminal)=='666767d36119904e7461c00fa012d1abf5257512d5c83da1959f65ffc67894c9'
 rows=[json.loads(l)for l in actual.splitlines()]
 assert rows[-1]['kind']=='actual-complete' and rows[-1]['arm']=='stock' and rows[-1]['physicalParityAllActualDailyRows']==True
 daily=[r for r in rows if r['kind']in('actual-native-D0','actual-native-day')];assert len(daily)==40
 for r in daily[5:21]:assert r['lineage']['maternalLiveIndividualCount']==100 and r['lineage']['directF0SeedCountByNormalDeadline']==208
 out.write_bytes(actual)
 print(json.dumps(dict(scope='exact original #113 stock wet native actual reference',artifactId=a['artifactId'],rawZipSHA256=sha(raw),selectedSHA256=sha(actual),selectedBytes=len(actual),terminalSHA256=sha(terminal),actualNativeDailyRows=len(daily)),indent=2))
