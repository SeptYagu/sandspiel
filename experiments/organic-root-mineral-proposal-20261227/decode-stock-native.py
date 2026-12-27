#!/usr/bin/env python3
"""Recover exact already archived #113 native comparator and check all raw."""
from pathlib import Path
import sys,hashlib,json,base64,zipfile,io
sha=lambda b:hashlib.sha256(b).hexdigest()
git=lambda b:hashlib.sha1(b'blob '+str(len(b)).encode()+bytes([0])+b).hexdigest()
d=Path(sys.argv[1]);kind=sys.argv[2];out=Path(sys.argv[3]);assert not out.exists()
b=(d/'manifest.json').read_bytes();assert git(b)=='cfa9f30350eea4d79e4ca9f621113b5370d5ee16'
m=json.loads(b)
aid,size,zsha={
 'wet-300':(17978705189,70644,'67370c5edc4ebfa7fecfef8eb397bb6d2ebee0ff18f7bbb949d2c0d1c18916a0'),
 'grass-300':(17978406042,93104,'7a3cce6feb8e51d262a82b7b7aa8e46663649e3129a324626214dc5ae43e35bf')
}[kind]
a=next(x for x in m['actualOriginalZIPs']if x['artifactId']==aid)
assert a['name']=='native-real-100-mother-stock-'+kind
raw=base64.b64decode((d/a['encodedPath']).read_bytes(),validate=False)
assert len(raw)==size==a['raw']['bytes'] and sha(raw)==a['raw']['sha256']==zsha and git(raw)==a['raw']['git']
with zipfile.ZipFile(io.BytesIO(raw)) as z:
 assert z.testzip() is None and set(z.namelist())==set(a['entries']) and len(z.namelist())==12
 for f in z.infolist():
  p=Path(f.filename);assert not p.is_absolute()and'..'not in p.parts
  q=z.read(f);s=a['entries'][f.filename];assert len(q)==s['bytes'] and sha(q)==s['sha256'] and git(q)==s['git']
 seal=z.read('evidence.sha256').decode().splitlines();assert len(seal)==11
 for line in seal:
  h,k=line.split(None,1);k=k.strip().removeprefix('./');assert sha(z.read(k))==h
 actual=z.read('actual-field/actual-native-lineage.ndjson');terminal=z.read('actual-field/actual-terminal-trial.json')
 rows=[json.loads(l)for l in actual.splitlines()]
 assert rows[-1]['kind']=='actual-complete' and rows[-1]['arm']=='stock' and rows[-1]['physicalParityAllActualDailyRows']==True
 daily=[r for r in rows if r['kind']in('actual-native-D0','actual-native-day')];assert len(daily)==40
 out.write_bytes(actual)
 print(json.dumps(dict(artifactId=aid,rawZipSHA256=sha(raw),selectedSHA256=sha(actual),selectedBytes=len(actual),terminalSHA256=sha(terminal),actualNativeDailyRows=len(daily),map=kind),indent=2))
