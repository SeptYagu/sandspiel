#!/usr/bin/env python3
"""Decode exact prior #122 actual native comparator; do not rerun old fields."""
from pathlib import Path
import json,sys,hashlib,base64,zipfile,io
sha=lambda b:hashlib.sha256(b).hexdigest()
git=lambda b:hashlib.sha1(b'blob '+str(len(b)).encode()+bytes([0])+b).hexdigest()
p=Path(sys.argv[1]);task=sys.argv[2];dest=Path(sys.argv[3]);assert not dest.exists();dest.mkdir()
meta={
 'grass-300':(17990496256,127337,'f8f704a94cc3d13b95fc615643fd3e5f0859ae3ebab83c4f62bd064ca5c59750','545d76e6073f9ed7ac6aedad43f21a4497f9bb4f0371702ff6145220005ef409','ad19d2273b646b4570c01a33381b46f20774a9ce57bb1b35d72e34b9d0394945',41,5,134),
 'wet-300':(17989742737,108295,'e33c79197927fbad893c2ee840c037d1f780997f904746d6ed7492e8a8354987','5fc08e141e46dde0b779bb0b7066e120d417a0aae11d818f7de9d18b2a5e284a','171ce2f4b1f6be705b109469e0acbd0d35d6883c0210ef5900e0ba9f4b396432',1,3,197)}
id,n,s,ref,end,move,soil,paid=meta[task]
m0=(p/'manifest.json').read_bytes();assert git(m0)=='2b5b54267cf8ae6cc2420d77705bb6ef9cb27578'
m=json.loads(m0);assert m['run']==52144122891 and m['actualNativeSuccessAll'] and m['independentPostprocessorExactAll']
a=m['actualArchives'][task];assert a['artifactId']==id
raw=base64.decodebytes((p/a['encoded']).read_bytes())
assert len(raw)==n==a['rawZIP']['bytes'] and sha(raw)==s==a['rawZIP']['sha256'] and git(raw)==a['rawZIP']['git']
with zipfile.ZipFile(io.BytesIO(raw))as z:
 assert z.testzip()is None and len(z.namelist())==23 and set(z.namelist())==set(a['entries'])
 for f in z.infolist():
  x=Path(f.filename);assert not x.is_absolute()and'..'not in x.parts
  q=z.read(f);v=a['entries'][f.filename];assert len(q)==v['bytes']and sha(q)==v['sha256']and git(q)==v['git']
 seal=z.read('evidence.sha256').decode().splitlines();assert len(seal)==22
 for l in seal:
  h,k=l.split(None,1);assert sha(z.read(k.strip().removeprefix('./')))==h
 reference=z.read('actual-field/actual-native-lineage.ndjson');terminal=z.read('actual-field/actual-terminal-trial.json')
 assert sha(reference)==ref and sha(terminal)==end
 rows=[json.loads(l)for l in reference.splitlines()]
 assert rows[-1]['kind']=='actual-complete' and rows[-1]['arm']=='organic-mineral+single-grass-follow+soil-follow'and rows[-1]['actualOrganicFollowingMoves']==move and rows[-1]['actualSoilFollowingMoves']==soil and rows[-1]['actualPaidOrganicMinerals']==paid
 assert len([x for x in rows if x['kind']in('actual-native-D0','actual-native-day')])==40
 (dest/'native-reference.ndjson').write_bytes(reference);(dest/'terminal-trial.json').write_bytes(terminal)
 (dest/'old-summary.json').write_bytes(z.read('actual-field-summary.json'))
 print(json.dumps(dict(artifactId=id,rawSHA256=sha(raw),nativeReferenceSHA256=sha(reference),terminalTrialSHA256=sha(terminal),actualOldOrganicMoves=move,actualOldSoilMoves=soil,actualOldPaidMinerals=paid),indent=2))
