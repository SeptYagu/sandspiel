#!/usr/bin/env python3
"""Decode exact former actual root-only #116 world, not rerun."""
from pathlib import Path
import json,sys,hashlib,base64,zipfile,io
P=Path(sys.argv[1]);scene=sys.argv[2];out=Path(sys.argv[3]);assert scene in ('grass-300','wet-300')and not out.exists();out.mkdir()
def meta(b):return dict(bytes=len(b),sha256=hashlib.sha256(b).hexdigest(),git=hashlib.sha1(b'blob '+str(len(b)).encode()+b'\0'+b).hexdigest())
m0=(P/'manifest.json').read_bytes();assert meta(m0)['git']=='0e104425a6bc6f0006ba917ae7c12ece65b7282c'
m=json.loads(m0);assert m['run']==52121409053 and m['notFormalQualification']
known={'grass-300':(17981420500,104392,'384ce427bce77e5707dce31e2a2ce749c534d7d16a8aba746a96c887fb819761','507da68b2a5a932c169cd32f6564c393d2c2db49d13fcd46dba99b4718709934','de4ceee595de709a5233f809f548d40d015f0f08f9be54bd0bd178e248e91fac','34fe238319de38ce0d843da51e2ed112bc4c4d3abe0256c8f3bb486432f78564',129,2),
'wet-300':(17980134653,87125,'2dee7e538e2d8c25a645176eb65e79f5b7006eb03c8be68800d35596a43ef8d7','1102f6261faffc53910ba7d0809c980dda1ba33332d846e618330c775e1485f2','84d9ac0ca09af0123f7d27e761d1574c505b1d2efcaac384c5b9a4ce86880039','b53eb1d7a3bcb93166eeed23b9170f4c0e8fd53e9652ff4a183aa7c8d63c792c',172,1)}
id,n,s,lineage,terminal,payhash,total,early=known[scene]
a,=[x for x in m['actualOriginalZIPs']if x['artifactId']==id];b=base64.decodebytes((P/a['encodedPath']).read_bytes());assert len(b)==n and meta(b)==a['raw']and meta(b)['sha256']==s
with zipfile.ZipFile(io.BytesIO(b))as z:
 assert z.testzip()is None and len(z.namelist())==16 and set(z.namelist())==set(a['entries'])
 for name in z.namelist():
  p=Path(name);assert not p.is_absolute()and '..'not in p.parts
  assert meta(z.read(name))==a['entries'][name]
 seal=z.read('evidence.sha256').decode().splitlines();assert len(seal)==15
 for l in seal:
  h,k=l.split(None,1);assert meta(z.read(k.strip().removeprefix('./')))['sha256']==h
 provenance=z.read('provenance.txt').decode();assert 'candidateTree=d7331bd37038e0a42a6a8e5a9f0f3c655fcaaed7' in provenance and 'originalPhysics=b72407973f07b6cbf9f27c7c98d2657ae0729b01'in provenance
 assert z.read('status.txt').decode().strip()=='actual-native-field=0'
 raw=z.read('actual-field/actual-native-lineage.ndjson');end=z.read('actual-field/actual-terminal-trial.json');pay=z.read('actual-field/actual-organic-payment-days.ndjson')
 assert meta(raw)['sha256']==lineage and meta(end)['sha256']==terminal and meta(pay)['sha256']==payhash
 rows=[json.loads(l)for l in raw.splitlines()];r=rows[-1];assert r['kind']=='actual-complete'and r['arm']=='organic-mineral'and not r['noExpiry']and r['actualPaidOrganicMinerals']==total and r['individualF0']==100 and r['lastTick']==404399 and r['deadline']==331200
 days=[x for x in rows if x['kind']in ('actual-native-D0','actual-native-day')];assert len(days)==40 and [x['physical']['tick']for x in days[:4]]==[1199,10799,20399,29999]
 payments=[json.loads(l)for l in pay.splitlines()];assert len(payments)==39 and sum(x['paid']for x in payments)==total and sum(x['paid']for x in payments[:3])==early
 assert all(r['rootMineralBefore']==0 and r['rootMineralAfter']==1 for x in payments for r in x['actualPayments'])
 assert sum(r['owner']<100 for x in payments[:3] for r in x['actualPayments'])==early
 for name,raw0 in [('native-reference.ndjson',raw),('terminal-trial.json',end),('prior-organic-payments.ndjson',pay)]: (out/name).write_bytes(raw0)
 d=dict(scene=scene,artifactId=id,rawZIP=meta(b),nativeReference=meta(raw),terminalTrial=meta(end),paidReceipts=meta(pay),actualPriorRootOnlyPaidTotal=total,actualPriorD0D3PaidF0=early,actualPriorD0D3PaidTotal=early,oldRootD42ReusedOnlyAfterNewPrefix=True)
 (out/'actual-old-root-reference.json').write_text(json.dumps(d,indent=2)+'\n');print(json.dumps(d,indent=2))
