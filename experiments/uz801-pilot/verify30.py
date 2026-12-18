"""Real native candidate + SHA-checked existing v264 observer. No user checkpoint involved."""
import hashlib,json,pathlib,signal,subprocess,sys,tempfile,time
new,old=(str(pathlib.Path(x).resolve()) for x in sys.argv[1:3])
def run(exe,*args,code=0):
    p=subprocess.run([exe,*map(str,args)],capture_output=True,text=True,timeout=55)
    assert p.returncode==code,(args,p.returncode,p.stdout,p.stderr)
    return [json.loads(x) for x in p.stdout.splitlines()]
def digest(path):return hashlib.sha256(path.read_bytes()).hexdigest()
with tempfile.TemporaryDirectory() as d:
    root=pathlib.Path(d)
    go=lambda exe,world,*args:run(exe,'--state-dir',world,*args)
    def make(name):
        p=root/name;p.mkdir(mode=0o700);return p
    def clone(name,source):
        p=make(name);target=p/'observer.v2.checkpoint';target.write_bytes(source.read_bytes());target.chmod(0o600);return p
    src=make('prior'); checkpoint=src/'observer.v2.checkpoint'
    args=('--new','--preset','riverbend-meadow','--tps',15,'--ticks',30,'--seconds',12)
    go(old,src,*args); prior_digest=digest(checkpoint)
    cand,control=clone('candidate',checkpoint),clone('unmodified',checkpoint)
    info=go(new,cand,'--check-state')[0]
    assert (info['tick'],info['map'],info['seed'],info['compat'])==(30,'riverbend-meadow-v1',39976960,'98cf02bb9239abc84ea2684c782647b36247d3f43f337e37d807c25663a5f0ab'),info
    got=go(new,cand,'--resume','--tps',30,'--seconds',12,'--ticks',60)
    assert got[0]['max_tps']==30 and got[0]['initial_tick']==30 and got[-1]['tick']==90 and got[-1]['min_interval_us']>=33333 and got[-1]['elapsed_ms']>=2000,got
    go(old,control,'--resume','--tps',15,'--seconds',15,'--ticks',60)
    path=cand/'observer.v2.checkpoint'
    assert path.read_bytes()==(control/path.name).read_bytes()
    rollback=clone('rollback-copy',path);assert go(old,rollback,'--check-state')[0]['tick']==90
    go(old,rollback,'--resume','--tps',5,'--seconds',12,'--ticks',10)
    go(new,cand,'--resume','--tps',30,'--seconds',12,'--ticks',10)
    assert path.read_bytes()==(rollback/path.name).read_bytes() and prior_digest==digest(checkpoint)
    run(new,'--tps',31,'--seconds',1,code=64);run(new,'--tps',29,'--seconds',1,code=64)
    run(new,'--tps',30,'--ticks',2592001,'--seconds',1,code=64)
    default=run(new,'--ticks',1,'--seconds',2);assert default[0]['max_tps']==5
    print('SHA-pinned prior',pathlib.Path(old).name,'ARM rollback pair: 30 -> 90 -> 100 ticks exact; preserved initial checkpoint; candidate 30 TPS min_interval_us', got[-1]['min_interval_us'], 'elapsed_ms', got[-1]['elapsed_ms'], flush=True)
    if '--rollback-only' in sys.argv[3:]:sys.exit(0)
    p=subprocess.Popen([new,'--tps','30','--seconds','50','--ticks','70'],text=True,stdout=subprocess.PIPE,stderr=subprocess.PIPE)
    try:
        assert json.loads(p.stdout.readline())['event']=='start';assert json.loads(p.stdout.readline())['event']=='initial'
        time.sleep(.42);p.send_signal(signal.SIGUSR1)
        hold=json.loads(p.stdout.readline());assert hold['event']=='paused' and hold['reason']=='operator_or_site_hold' and 0<hold['tick']<70
        time.sleep(.7);p.send_signal(signal.SIGUSR2)
        output,err=p.communicate(timeout=45);assert p.returncode==0,(output,err)
        rows=[json.loads(line) for line in output.splitlines()]
        released=rows[0]; assert released['event']=='resumed' and released['tick']==hold['tick'] and released['paused_ms']>=20000
        assert rows[-1]['tick']==70 and rows[-1]['min_interval_us']>=33333 and (rows[-1]['elapsed_ms']-released['elapsed_ms']+1)*30>=(70-hold['tick'])*1000,rows
        print('30 TPS held/released same tick; no catch-up',hold['tick'],released['paused_ms'],rows[-1]['min_interval_us'],flush=True)
    finally:
        if p.poll() is None:p.kill();p.wait()
