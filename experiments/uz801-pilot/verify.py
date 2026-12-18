"""Smoke the exact ARM executable. Does not test real UZ801 capacity."""
import json, os, signal, subprocess, sys, time
binary=sys.argv[1]
def run(*args, code=0):
    p=subprocess.run([binary,*map(str,args)],capture_output=True,text=True,timeout=12)
    assert p.returncode==code,(p.returncode,p.stderr,p.stdout)
    return [json.loads(s) for s in p.stdout.splitlines()]
def start():return subprocess.Popen([binary,'--seconds','15'],stdout=subprocess.PIPE,stderr=subprocess.PIPE,text=True)
def line(p):return json.loads(p.stdout.readline())
assert not run('--seconds',601,code=64)
assert not run('--ticks',3001,code=64)
assert not run('--rss-kib',1,code=75)
pairs=[run('--ticks',6,'--seconds',8) for _ in range(2)]
for rows in pairs:
    boot,initial,end=rows
    assert boot['engine']=='a276f8cdd584798296f97b66662ea9539b966633' and boot['build']==os.environ['GITHUB_SHA']
    assert boot['worlds']==1 and boot['size']==300 and not boot['gpu_wind']
    assert all(initial[k]>0 for k in ['plants','mites','fungi','seeds','trees_seed','predators','water_units','mineral_units'])
    assert initial['cells_fnv']!=end['cells_fnv']
    assert end['event']=='tick_limit' and end['tick']==6 and end['min_interval_us']>=200000
    assert end['elapsed_ms']>=1200 and 0<end['rss_kib']<=24576
assert all(pairs[0][-1][k]==pairs[1][-1][k] for k in ['tick','cells_fnv','rng','plants','seeds','mites','predators','fungi','water_units','mineral_units'])
print('fixed replay',json.dumps(pairs[0][-1]),flush=True)
end=run('--seconds','2')[-1]
assert end['event']=='deadline' and 1<=end['tick']<=10 and 2000<=end['elapsed_ms']<4500
print('finite deadline',json.dumps(end),flush=True)
p=start()
try:
    assert line(p)['event']=='start' and line(p)['event']=='initial'
    assert not run('--seconds',1,code=73)
    time.sleep(.4)
    # Suspend the actual process, then check it does not repay missed ticks.
    os.kill(p.pid,signal.SIGSTOP);time.sleep(1.2);os.kill(p.pid,signal.SIGCONT);time.sleep(.52)
    p.send_signal(signal.SIGTERM)
    out,err=p.communicate(timeout=3)
    end=json.loads(out.splitlines()[-1])
    assert p.returncode==130 and end['event']=='signal' and 1<=end['tick']<=6 and (end['tick']<2 or end['min_interval_us']>=200000),(end,err)
    print('exclusive; signal + pause/no burst',json.dumps(end),flush=True)
finally:
    if p.poll() is None:p.kill();p.wait()
print('PASS tighter RSS rejection, duplicate lock, bounded options, hard rate cap, same-tick deterministic live world, deadline, SIGTERM.')
