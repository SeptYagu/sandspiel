"""Exercise actual 15 TPS executable, same file across rates, operator pause."""
import json, pathlib, shutil, signal, subprocess, sys, tempfile, time
binary=pathlib.Path(sys.argv[1]).resolve()
def check(p,code,timeout=40):
    out,err=p.communicate(timeout=timeout)
    assert p.returncode==code,(p.returncode,code,out,err)
    return [json.loads(s) for s in out.splitlines()]
def go(exe,*args):
    return subprocess.Popen([exe,*map(str,args)],text=True,stdout=subprocess.PIPE,stderr=subprocess.PIPE)
with tempfile.TemporaryDirectory() as d:
    root=pathlib.Path(d)
    a,b,c=[root/p for p in ('continuous','mixed','held')]
    for p in (a,b,c):p.mkdir(mode=0o700)
    other=shutil.copy2(binary,root/'independent-ci-copy')
    p1=go(other,'--state-dir',a,'--new','--preset','riverbend-meadow','--seconds',15,'--tps',15,'--ticks',90)
    baseline=check(go(binary,'--state-dir',b,'--new','--preset','riverbend-meadow','--seconds',15,'--tps',5,'--ticks',35),0)
    assert baseline[0]['map']=='riverbend-meadow-v1' and baseline[0]['max_tps']==5 and baseline[-1]['tick']==35
    inspect=check(go(binary,'--state-dir',b,'--check-state'),0)
    assert inspect[0]['event']=='state_verified' and inspect[0]['tick']==35 and inspect[0]['map']=='riverbend-meadow-v1' and len(inspect[0]['compat'])==64
    rows=check(go(binary,'--state-dir',b,'--resume','--seconds',15,'--tps',15,'--ticks',55),0)
    uninterrupted=check(p1,0)
    assert rows[-1]['min_interval_us']>=66666 and uninterrupted[-1]['min_interval_us']>=66666
    assert rows[-1]['elapsed_ms']>=3666 and uninterrupted[-1]['elapsed_ms']>=6000
    assert rows[-1]['tick']==90 and uninterrupted[-1]['tick']==90
    file='observer.v2.checkpoint'
    assert (a/file).read_bytes()==(b/file).read_bytes()
    check(go(binary,'--seconds',1,'--tps',16),64)
    print('production binary: 15 TPS cap and exact checkpoint parity vs mixed 5/15 TPS',flush=True)
    p=go(binary,'--state-dir',c,'--new','--tps',15,'--ticks',34,'--seconds',50)
    try:
        assert json.loads(p.stdout.readline())['event']=='start'
        assert json.loads(p.stdout.readline())['event']=='initial'
        time.sleep(.35)
        p.send_signal(signal.SIGUSR1)
        hold=json.loads(p.stdout.readline())
        assert hold['event']=='paused' and hold['reason']=='operator_or_site_hold' and hold['tick']>0,hold
        time.sleep(.7)
        p.send_signal(signal.SIGUSR2)
        rows=check(p,0,45)
        next_event=rows[0]
        assert next_event['event']=='resumed' and next_event['tick']==hold['tick'] and next_event['paused_ms']>=20000,rows
        assert rows[-1]['tick']==34 and rows[-1]['min_interval_us']>=66666
        print('production binary: halted world and 20s hysteresis, no ticks repaid',json.dumps(next_event),flush=True)
    finally:
        if p.poll() is None:p.kill();p.wait()
