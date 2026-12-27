#!/usr/bin/env python3
"""Actual Dot cloud JS execution on sealed compiled WASM + original native rows."""
from pathlib import Path
import subprocess,sys,resource,time,json
P=Path(__file__).resolve().parent
S=P/'source/tests/engine-replay.cjs'
proof=[]
for a in ('off','root','second'):
 L=P/'local-actual'/a;args=[] if a=='off'else[a]
 old=(L/'actual-native-original-lines.log')
 for name,p in [('native-view','--native'),('new-full-wasm',str(L/'actual-prior.wasm'))]:
  before=resource.getrusage(resource.RUSAGE_CHILDREN);start=time.monotonic()
  cmd=['node',str(S),p,str(old),*args]
  result=subprocess.run(cmd,stdout=subprocess.PIPE,stderr=subprocess.STDOUT)
  after=resource.getrusage(resource.RUSAGE_CHILDREN)
  r=dict(arm=a,test=name,actualProcessExit=result.returncode,wallSeconds=round(time.monotonic()-start,5),cpuUserSeconds=after.ru_utime-before.ru_utime,cpuSystemSeconds=after.ru_stime-before.ru_stime,childrenCumulativeMaxRSSKiB=after.ru_maxrss)
  (P/f'{a}-local-{name}.log').write_bytes(result.stdout)
  proof.append(r);print(json.dumps(r),flush=True)
  print(result.stdout.decode(errors='replace').splitlines()[-10:],flush=True)
(P/'local-actual-measurements.json').write_text(json.dumps(dict(scope='actual new optional full JS contract on exact prior compiled WASM and original native measurements; no new native build or execution',node=subprocess.check_output(['node','--version'],text=True).strip(),firstLocalWrapperFailedBeforeExecution='/usr/bin/time absent, exit127 for six commands; nine wrong-mode negatives did run, then this actual run used Python independent time/resource',commands=proof),indent=2)+'\n')
