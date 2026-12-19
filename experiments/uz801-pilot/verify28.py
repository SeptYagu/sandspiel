"""ARM CI test; only disposable generated checkpoints, not user state."""
import hashlib,json,os,pathlib,subprocess,sys,tempfile
new,old=(str(pathlib.Path(x).resolve()) for x in sys.argv[1:3])
def run(exe,*args,code=0):
    p=subprocess.run([exe,*map(str,args)],capture_output=True,text=True,timeout=16)
    assert p.returncode==code,(args,p.returncode,p.stdout,p.stderr)
    return [json.loads(x) for x in p.stdout.splitlines()]
def one(rr,k):
    hits=[x for x in rr if x["event"]==k]
    assert len(hits)==1,(k,rr)
    return hits[0]
for r in (27,29):
    assert run(new,"--tps",r,"--seconds",1,code=64)==[]
assert run(old,"--tps",28,"--seconds",1,code=64)==[]
with tempfile.TemporaryDirectory() as d:
    base=pathlib.Path(d)
    source,candidate,control=(base/n for n in ("old","bench","control"))
    for p in (source,candidate,control):p.mkdir(mode=0o700)
    cp="observer.v2.checkpoint"
    run(old,"--state-dir",source,"--new","--preset","riverbend-meadow","--tps",15,"--ticks",30,"--seconds",12)
    initial=(source/cp).read_bytes()
    for p in (candidate,control):
        (p/cp).write_bytes(initial);(p/cp).chmod(0o600)
    s=one(run(new,"--state-dir",candidate,"--check-state"),"state_verified")
    assert (s["tick"],s["map"],s["seed"])==(30,"riverbend-meadow-v1",39976960),s
    bench=run(new,"--state-dir",candidate,"--resume","--tps",28,"--ticks",84,"--seconds",12)
    start=one(bench,"start");a=one(bench,"initial");end=one(bench,"tick_limit")
    assert (start["max_tps"],start["initial_tick"],start["worlds"],start["size"],start["gpu_wind"])==(28,30,1,300,False),start
    assert start["build"]==os.environ["GITHUB_SHA"],start
    assert end["tick"]==114 and one(bench,"checkpoint")["tick"]==114,(start,end)
    assert end["min_interval_us"]>=35714 and (end["elapsed_ms"]+1)*28>=84*1000 and end["elapsed_ms"]<=5500,end
    assert not any(r["event"] in ("paused","hard_stop","checkpoint_skipped_pressure","memory_stall_confirmed") for r in bench),bench
    ref=run(old,"--state-dir",control,"--resume","--tps",15,"--ticks",84,"--seconds",12)
    assert (a["cells_fnv"],a["rng"])==(one(ref,"initial")["cells_fnv"],one(ref,"initial")["rng"]),ref
    assert (candidate/cp).read_bytes()==(control/cp).read_bytes() and (source/cp).read_bytes()==initial
    print(json.dumps(dict(test="isolated_28_accepts_pacing_27_29_refused_old_28_refused_same_final_bytes",
              build=start["build"],engine=start["engine"],compat=start["compat"],max_tps=28,initial_tick=30,final_tick=114,
              min_interval_us=end["min_interval_us"],elapsed_ms=end["elapsed_ms"],initial_sha256=hashlib.sha256(initial).hexdigest(),
              final_sha256=hashlib.sha256((candidate/cp).read_bytes()).hexdigest())),flush=True)
