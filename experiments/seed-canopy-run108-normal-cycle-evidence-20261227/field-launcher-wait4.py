# Reproduces the exact second launch's inline Python resource wrapper.
import subprocess,os,sys,time,json,resource,hashlib,concurrent.futures,pathlib
arms=('canopy','both');maps=('grass-300','wet-300');script='sand-seed-canopy-factor-normal-cycle-native-20261227.cjs'
assert hashlib.sha256(open(script,'rb').read()).hexdigest()=='d4b82e543d15b39bfaa64e7de2a27bce45a9e991b9a58644c2db6217e7ab27ba'
def run(arm,map):
 p=pathlib.Path(f'sand-canopy-run-52099308083/canopy-side-factor-{arm}/actual.wasm');sha=p.with_name('wasm.sha256').read_text().strip();assert hashlib.sha256(p.read_bytes()).hexdigest()==sha
 out=pathlib.Path(f'sand-canopy-factor-normal-{arm}-{map}-attempt2-20261227')
 env=dict(os.environ,SAND_RESEARCH_WASM=str(p),EXPECT_WASM_SHA=sha)
 t=time.monotonic()
 with open(str(out)+'-actual.ndjson','xb') as f, open(str(out)+'-stderr.txt','xb') as e:
  proc=subprocess.Popen(['node',script,arm,map],env=env,stdout=f,stderr=e);pid,status,r=os.wait4(proc.pid,0);proc.returncode=os.waitstatus_to_exitcode(status)
 result=dict(arm=arm,map=map,pid=pid,status=proc.returncode,wallSec=time.monotonic()-t,userSec=r.ru_utime,sysSec=r.ru_stime,maxRssKiB=r.ru_maxrss,majorFaults=r.ru_majflt,calls=r.ru_nvcsw,involuntary=r.ru_nivcsw,wasmSha256=sha)
 with open(str(out)+'-resource.json','x') as f:json.dump(result,f)
 print(json.dumps(result),flush=True)
 return result
with concurrent.futures.ThreadPoolExecutor(max_workers=4) as ex:
 futures=[ex.submit(run,a,m) for a in arms for m in maps]; results=[f.result() for f in futures]; sys.exit(int(any(x['status'] for x in results)))
