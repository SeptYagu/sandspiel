"""Verify integer cap API on native ARM; entirely disposable work."""
import json,os,pathlib,signal,subprocess,sys,time
exe=str(pathlib.Path(sys.argv[1]).resolve())
def one(rows,name):
    a=[r for r in rows if r.get("event")==name]
    assert len(a)==1,(name,rows)
    return a[0]
def run(*args,code=0,timeout=17):
    p=subprocess.run([exe,*map(str,args)],text=True,capture_output=True,timeout=timeout)
    assert p.returncode==code,(args,p.returncode,p.stdout,p.stderr)
    return [json.loads(x) for x in p.stdout.splitlines()]
for arg in ("0","4","31","100","28.0","28.5","NaN","1e1","-7","999999999999999999"):
    assert not run("--tps",arg,"--seconds",1,code=64)
assert not run("--tps",code=64)
o=one(run("--seconds",2,"--ticks",1),"start");assert o["max_tps"]==5,o
for rate in range(5,31):
    rr=run("--seconds",2,"--tps",rate,"--ticks",1)
    a=one(rr,"start");z=one(rr,"tick_limit")
    assert a["max_tps"]==rate and a["build"]==os.environ["GITHUB_SHA"] and z["tick"]==1,(rate,rr)
paced=[]
for rate in (5,6,9,15,21,27,28,29,30):
    n=2*rate
    r=run("--seconds",9,"--tps",rate,"--ticks",n)
    st=one(r,"start");e=one(r,"tick_limit")
    assert st["max_tps"]==rate and e["tick"]==n and e["min_interval_us"]>=1_000_000//rate and (e["elapsed_ms"]+1)*rate>=n*1000 and e["elapsed_ms"]<=4500,r
    paced.append(dict(tps=rate,ticks=n,min_interval_us=e["min_interval_us"],elapsed_ms=e["elapsed_ms"]))
# Deliberately exercise a nonstandard cap and no catch-up under the real governor.
rate=28;n=64
p=subprocess.Popen([exe,"--tps",str(rate),"--seconds","52","--ticks",str(n)],text=True,stdout=subprocess.PIPE,stderr=subprocess.PIPE)
try:
    start=json.loads(p.stdout.readline());initial=json.loads(p.stdout.readline())
    assert start["max_tps"]==rate and initial["event"]=="initial",(start,initial)
    time.sleep(.42);p.send_signal(signal.SIGUSR1)
    h=json.loads(p.stdout.readline());assert h["event"]=="paused" and h["reason"]=="operator_or_site_hold" and 0<h["tick"]<n,h
    time.sleep(.45);p.send_signal(signal.SIGUSR2)
    out,err=p.communicate(timeout=45)
    assert p.returncode==0,(out,err)
    rows=[json.loads(x) for x in out.splitlines()]
    b=one(rows,"resumed");z=one(rows,"tick_limit")
    assert b["tick"]==h["tick"] and b["paused_ms"]>=20000 and z["tick"]==n and z["min_interval_us"]>=35714 and (z["elapsed_ms"]-b["elapsed_ms"]+1)*rate>=(n-b["tick"])*1000,(h,b,z)
finally:
    if p.poll() is None:p.kill();p.wait()
print(json.dumps(dict(test="all_integer_caps_5_to_30_and_guarded_no_catch_up",build=o["build"],engine=o["engine"],compat=o["compat"],accepted=list(range(5,31)),default=o["max_tps"],paced=paced,held_tick=h["tick"],resumed_tick=b["tick"],paused_ms=b["paused_ms"],held_tps=rate),sort_keys=True))
