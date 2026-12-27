#!/usr/bin/env python3
"""Decode only exact actual #116 source and lineage, retaining original archive identity."""
from pathlib import Path
import sys,hashlib,json,base64,io,zipfile
sha=lambda b:hashlib.sha256(b).hexdigest()
git=lambda b:hashlib.sha1(b'blob '+str(len(b)).encode()+bytes([0])+b).hexdigest()
p=Path(sys.argv[1]);task=sys.argv[2];dest=Path(sys.argv[3]);assert not dest.exists();dest.mkdir()
meta={'grass-300':(17981420500,104392,'384ce427bce77e5707dce31e2a2ce749c534d7d16a8aba746a96c887fb819761','507da68b2a5a932c169cd32f6564c393d2c2db49d13fcd46dba99b4718709934','de4ceee595de709a5233f809f548d40d015f0f08f9be54bd0bd178e248e91fac',129),
 'wet-300':(17980134653,87125,'2dee7e538e2d8c25a645176eb65e79f5b7006eb03c8be68800d35596a43ef8d7','1102f6261faffc53910ba7d0809c980dda1ba33332d846e618330c775e1485f2','84d9ac0ca09af0123f7d27e761d1574c505b1d2efcaac384c5b9a4ce86880039',172)}
id,n,s,ref,trial,paid=meta[task]
b=(p/'manifest.json').read_bytes();assert git(b)=='0e104425a6bc6f0006ba917ae7c12ece65b7282c'
m=json.loads(b);a=next(z for z in m['actualOriginalZIPs']if z['artifactId']==id)
raw=base64.decodebytes((p/a['encodedPath']).read_bytes())
assert len(raw)==n==a['raw']['bytes']and sha(raw)==a['raw']['sha256']==s and git(raw)==a['raw']['git']
with zipfile.ZipFile(io.BytesIO(raw))as z:
 assert z.testzip() is None and len(z.namelist())==16 and set(z.namelist())==set(a['entries'])
 for f in z.infolist():
  x=Path(f.filename);assert not x.is_absolute() and '..'not in x.parts
  q=z.read(f);v=a['entries'][f.filename];assert len(q)==v['bytes']and sha(q)==v['sha256']and git(q)==v['git']
 seal=z.read('evidence.sha256').decode().splitlines();assert len(seal)==15
 for l in seal:
  h,k=l.split(None,1);assert sha(z.read(k.strip().removeprefix('./')))==h
 selected=z.read('actual-field/actual-native-lineage.ndjson');end=z.read('actual-field/actual-terminal-trial.json')
 assert sha(selected)==ref and sha(end)==trial
 rows=[json.loads(l)for l in selected.splitlines()];assert rows[-1]['kind']=='actual-complete' and rows[-1]['arm']=='organic-mineral' and rows[-1]['actualPaidOrganicMinerals']==paid
 assert len([x for x in rows if x['kind']in('actual-native-D0','actual-native-day')])==40
 (dest/'native-reference.ndjson').write_bytes(selected);(dest/'terminal-trial.json').write_bytes(end)
 print(json.dumps(dict(artifactId=id,rawSHA256=sha(raw),nativeReferenceSHA256=sha(selected),terminalTrialSHA256=sha(end),dailyRows=40,actualPaidOrganicMinerals=paid),indent=2))
