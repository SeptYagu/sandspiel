#!/usr/bin/env python3
"""Verify actual historical #116 vs actual current-v331 #124 true N0 root controls, all bytes."""
from pathlib import Path
import json,sys,hashlib,base64,zipfile,io
A,B=map(Path,sys.argv[1:3])
def meta(b):return dict(bytes=len(b),sha256=hashlib.sha256(b).hexdigest(),git=hashlib.sha1(b'blob '+str(len(b)).encode()+b'\0'+b).hexdigest())
def read(p,old):
 m0=(p/'manifest.json').read_bytes();assert meta(m0)['git']==('0e104425a6bc6f0006ba917ae7c12ece65b7282c'if old else'eb62509fb035a8f1d28fb2edc91dbdc6d591018b')
 m=json.loads(m0)
 if old:
  a,=[v for v in m['actualOriginalZIPs']if v['artifactId']==17981136131];s=a['raw'];name=a['encodedPath'];native_name='native-on.log'
 else:
  a=m['actualArchives']['root'];assert a['artifactId']==17992194395 and a['actualJobStatus']=='failure';s=a['rawZIP'];name=a['encoded'];native_name='native-suite.log'
 b64=(p/name).read_bytes()
 if not old:assert meta(b64)==a['encodedReceipt']
 b=base64.decodebytes(b64);assert meta(b)==s
 with zipfile.ZipFile(io.BytesIO(b))as z:
  assert z.testzip()is None and set(z.namelist())==set(a['entries'])
  for name1 in z.namelist():
   q=Path(name1);assert not q.is_absolute()and '..'not in q.parts
   assert meta(z.read(name1))==a['entries'][name1]
  seal=z.read('evidence.sha256').decode().splitlines();assert len(seal)==len(a['entries'])-1
  for l in seal:
   h,k=l.split(None,1);assert meta(z.read(k.strip().removeprefix('./')))['sha256']==h
  native=z.read(native_name).decode();assert 'ORGANIC_ROOT_COMPLETE feature=true payments=384 trueSeedFromPayingFixtures=66'in native
  if old:assert 'actual-native-on=0'in z.read('status.txt').decode()
  else:
   assert 'test botany::root_organic_mineral::tests::actual_root_organic_mineral_payment_and_true_branch_controls ... ok' in native
   assert 'native-suite=101'in z.read('status.txt').decode()
  rows=[json.loads(l.split('ORGANIC_ROOT_ACTUAL ',1)[1])for l in native.splitlines()if 'ORGANIC_ROOT_ACTUAL 'in l]
  d={(x['case'],x['seed']):x for x in rows};assert len(rows)==len(d)==1024
  return d,s,meta(z.read(native_name))
a,am,al=read(A,True);b,bm,bl=read(B,False)
assert set(a)==set(b) and set(a)=={(c,s)for c in range(16)for s in range(1,65)} and a==b
print(json.dumps(dict(scope='actual prior standalone root-only source equivalence controls, not new ordinary D42 or successful #124 whole eligibility',actualTrueControlRows=1024,actualCompletePhysicalRngAndIdentityExact=True,actualRootPayments=384,actualTrueDirectSeedFromPayingFixtures=66,oldRawZip=am,newRawZip=bm,oldNativeLog=al,newNativeLog=bl,oldOriginalRootCandidate='d7331bd37038e0a42a6a8e5a9f0f3c655fcaaed7',newStandaloneCandidate='4b880c6688b60e2bc7978a9e19c02879269ebaaa'),indent=2))
