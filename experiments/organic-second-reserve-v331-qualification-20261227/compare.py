#!/usr/bin/env python3
"""Inspect actual three-arm artifacts. Preserve all native/WASM paired records."""
from pathlib import Path
import collections,json,sys,hashlib
P=Path(sys.argv[1])
expected_sha='87c818e03d87c709eb87b3eeb3b474c7579de770cd76b3e88d8b4858f950744d'
def sha(b):return hashlib.sha256(b).hexdigest()
def read(arm):
 p=P/('v331-standalone-root-'+arm)
 seal=(p/'evidence.sha256').read_text().splitlines();assert seal
 for l in seal:
  h,k=l.split(None,1);assert sha((p/k.strip().removeprefix('./')).read_bytes())==h
 st=dict(x.split('=',1)for x in (p/'status.txt').read_text().splitlines())
 assert all(v=='0'for v in st.values()),(arm,st)
 assert sha((p/'actual.wasm').read_bytes())==(p/'wasm.sha256').read_text().strip()
 rows=[json.loads(l)for l in (p/'actual-public-wasm.ndjson').read_text().splitlines()]
 d={(x['case'],x['seed']):x for x in rows}
 assert len(rows)==len(d)==144 and set(d)=={(c,s)for c in range(9)for s in range(1,17)}
 return p,d,st
off,o,os=read('off');root,r,rs=read('root');second,s,ss=read('second')
assert sha((off/'actual.wasm').read_bytes())==expected_sha
# Existing exact prior control verifier: only root/second, no mechanical features.
import subprocess
v=subprocess.check_output([sys.executable,sys.argv[2],str(root/'native-suite.log'),str(second/'native-suite.log')])
(P/'actual-paid-native-pair-comparison.json').write_bytes(v)
controls=json.loads(v)
assert controls['actualSecondPayments']==224 and controls['exactUnchangedPairs']==352 and controls['originalN0PaymentsEachArm']==32
def n(x):return x['root'][2]//16
def donor(x):return x['donor'][1]//16 if x['donor'][0]==23 else None
counts=collections.Counter();by=collections.defaultdict(collections.Counter);rows=[]
for k,a in sorted(o.items()):
 b=r[k];c=s[k];assert a['snaps'][0]==b['snaps'][0]==c['snaps'][0] and a['stock']==b['stock']==c['stock']
 for x,y,z in zip(a['snaps'],b['snaps'],c['snaps']):
  assert x['tick']==y['tick']==z['tick'] and x['stats'][25:27]==y['stats'][25:27]==z['stats'][25:27]==a['stock']
 # Actual public whole-world evidence of extra stock at some common tick
 # (never infer a specific reproduction or exact causal receipt from this alone).
 root_paid=any(x['root'][0]==y['root'][0]==11 and n(y)==n(x)+1 and donor(x)is not None and donor(y)==donor(x)-1 for x,y in zip(a['snaps'][1:],b['snaps'][1:]))
 second_paid=any(y['root'][0]==z['root'][0]==11 and n(z)==n(y)+1 and donor(y)is not None and donor(z)==donor(y)-1 for y,z in zip(b['snaps'][1:],c['snaps'][1:]))
 exactroot=a==b;exactsecond=b==c
 counts['actualRootPayPhysicalPairs']+=root_paid;counts['actualSecondPayPhysicalPairs']+=second_paid;counts['oldRootStockPhysicalEqual']+=exactroot;counts['rootSecondPhysicalEqual']+=exactsecond
 by[k[0]]['rootPayment']+=root_paid;by[k[0]]['secondPayment']+=second_paid;by[k[0]]['rootSecondExact']+=exactsecond
 rows.append(dict(case=k[0],seed=k[1],actualRootStockPair=root_paid,actualSecondStockPair=second_paid,rootSecondExact=exactsecond,old=a,root=b,second=c))
# Actual independent positive public physics is required, in both below and
# side actual contacts, and pre-existing N2 must still exclude extra reserve.
assert by[1]['rootPayment']>0 and by[0]['secondPayment']>0 and by[2]['secondPayment']>0 and by[3]['rootSecondExact']==16
m=dict(scope='current v331 isolated default-off source eligibility, not formal full gate/release; actual three arms native/WASM public tick state parity',nativePairSummary={k:v for k,v in controls.items()if k!='comparisons'},
      actualPublicCasesEachArm=len(rows),actualPublicNativeWasmSnapshotsEachArm=len(rows)*4,
      actualDefaultWasmSHA256=expected_sha,defaultExact=True,actualControlledPhysicalCounts=dict(counts),byCase={k:dict(v)for k,v in by.items()},actualPublicPairs=rows)
(P/'actual-public-three-arm-comparison.json').write_text(json.dumps(m,indent=2)+'\n')
print(json.dumps({k:v for k,v in m.items()if k!='actualPublicPairs'},indent=2))
