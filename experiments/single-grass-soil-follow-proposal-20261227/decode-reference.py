#!/usr/bin/env python3
"""Decode exact prior #121 actual native comparator; do not rerun old fields."""
from pathlib import Path
import json,sys,hashlib,base64,zipfile,io
sha=lambda b:hashlib.sha256(b).hexdigest()
git=lambda b:hashlib.sha1(b'blob '+str(len(b)).encode()+bytes([0])+b).hexdigest()
p=Path(sys.argv[1]);task=sys.argv[2];dest=Path(sys.argv[3]);assert not dest.exists();dest.mkdir()
meta={
 'grass-300':(17988987161,114871,'19d4df7bb166271581bd6f7196301dbede0e290034200b5e743e4a5c049980e7','e58cf0972614f79a516b50650f9c0f5e4aca54c1debcc241818e6dcff7fe7750','fd7fa9561ee3d2fba942e5782cebeffe40d8f4dd001fd6d8db25ebc88ea45a6f',29,127),
 'wet-300':(17989335353,98709,'17772919b91bfd44c35a5ed6fc9d1e03568d8af6a5be5308919b0cdee9a00390','a4cb2adf2ad66416723fdefb743a4674373ecddcd212821f5257776aeb3c6843','bb18086b18cf355d263109d4dd0bfe7a672ff5abf4d18e1084e0e768d77af572',1,223)}
id,n,s,ref,end,move,paid=meta[task]
m0=(p/'manifest.json').read_bytes();assert git(m0)=='a33d55a4e2a63e0809f79b46532a0da4db54f835'
m=json.loads(m0);assert m['run']==52140425624 and m['actualNativeSuccessAll'] and m['independentPostprocessorExactAll']
a=m['actualArchives'][task];assert a['artifactId']==id
raw=base64.decodebytes((p/a['encoded']).read_bytes())
assert len(raw)==n==a['rawZIP']['bytes'] and sha(raw)==s==a['rawZIP']['sha256'] and git(raw)==a['rawZIP']['git']
with zipfile.ZipFile(io.BytesIO(raw))as z:
 assert z.testzip()is None and len(z.namelist())==20 and set(z.namelist())==set(a['entries'])
 for f in z.infolist():
  x=Path(f.filename);assert not x.is_absolute()and'..'not in x.parts
  q=z.read(f);v=a['entries'][f.filename];assert len(q)==v['bytes']and sha(q)==v['sha256']and git(q)==v['git']
 seal=z.read('evidence.sha256').decode().splitlines();assert len(seal)==19
 for l in seal:
  h,k=l.split(None,1);assert sha(z.read(k.strip().removeprefix('./')))==h
 reference=z.read('actual-field/actual-native-lineage.ndjson');terminal=z.read('actual-field/actual-terminal-trial.json')
 assert sha(reference)==ref and sha(terminal)==end
 rows=[json.loads(l)for l in reference.splitlines()]
 assert rows[-1]['kind']=='actual-complete' and rows[-1]['arm']=='organic-mineral+single-grass-follow'and rows[-1]['actualOrganicFollowingMoves']==move and rows[-1]['actualPaidOrganicMinerals']==paid
 assert len([x for x in rows if x['kind']in('actual-native-D0','actual-native-day')])==40
 (dest/'native-reference.ndjson').write_bytes(reference);(dest/'terminal-trial.json').write_bytes(terminal)
 (dest/'old-summary.json').write_bytes(z.read('actual-field-summary.json'))
 print(json.dumps(dict(artifactId=id,rawSHA256=sha(raw),nativeReferenceSHA256=sha(reference),terminalTrialSHA256=sha(terminal),actualOldOrganicMoves=move,actualOldPaidMinerals=paid),indent=2))
