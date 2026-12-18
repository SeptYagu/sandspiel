"""The actual release binary: paced persisted parity, durable stop, and rejects."""
import hashlib, json, os, pathlib, shutil, signal, struct, subprocess, sys, tempfile
binary=pathlib.Path(sys.argv[1]).resolve()
with tempfile.TemporaryDirectory() as d:
    fixture=pathlib.Path(d)
    dirs=[fixture / s for s in ('full','resume','bad','stop','wrong-abi')]
    full,resume,bad,stop,wrong=dirs
    for p in dirs:p.mkdir(mode=0o700)
    other=fixture/'separate-inode-for-parallel-ci'
    shutil.copy2(binary,other)
    def launch(exe, state, mode, *args):
        return subprocess.Popen([exe,'--state-dir',state,mode,*map(str,args)],text=True,stdout=subprocess.PIPE,stderr=subprocess.PIPE)
    def check(p, code):
        out,err=p.communicate(timeout=42)
        assert p.returncode==code,(p.returncode,code,out,err)
        return [json.loads(s) for s in out.splitlines()]
    filename='observer.v1.checkpoint'
    a=launch(other,full,'--new','--seconds',80,'--ticks',126)
    rs=check(launch(binary,resume,'--new','--seconds',20,'--ticks',35),0)
    assert rs[-1]['tick']==35
    initial=(resume/filename).read_bytes()
    unfinished=resume/'.observer.v1.pending'
    unfinished.write_bytes(b'simulated crash after writing a temporary file')
    unfinished.chmod(0o600)
    rs=check(launch(binary,resume,'--resume','--seconds',50,'--ticks',91),0)
    assert rs[0]['initial_tick']==35 and rs[-1]['tick']==126
    assert check(a,0)[-1]['tick']==126
    assert (full/filename).read_bytes()==(resume/filename).read_bytes()
    assert not unfinished.exists()
    print('paced actual artifact: identical 126-tick state vs resume at 35',flush=True)
    bd=bad/filename
    bd.write_bytes(initial[:-1]+bytes([initial[-1]^5]));bd.chmod(0o600)
    old=bd.read_bytes()
    check(launch(binary,bad,'--resume','--seconds',2),78)
    check(launch(binary,bad,'--new','--seconds',2),78)
    assert bd.read_bytes()==old and not (bad/'.observer.v1.pending').exists()
    outdated=bytearray(initial[:-32]);outdated[len(b'SANDUZ801-CHECKPOINT')]=42
    (wrong/filename).write_bytes(outdated+hashlib.sha256(outdated).digest());(wrong/filename).chmod(0o600)
    check(launch(binary,wrong,'--resume','--seconds',2),78)
    # An authentic checksum over an invalid species still must be rejected.
    malformed=bytearray(initial[:-32])
    malformed[len(b'SANDUZ801-CHECKPOINT\x01')+40+len(b'fixed-mixed-shore-v1')+7*4]=10
    bd.write_bytes(malformed+hashlib.sha256(malformed).digest())
    old=bd.read_bytes()
    check(launch(binary,bad,'--resume','--seconds',2),78)
    assert bd.read_bytes()==old
    print('checkpoint refuses corruption, unsupported version, and invalid fields',flush=True)
    p=launch(binary,stop,'--new','--seconds',86400)
    try:
        assert json.loads(p.stdout.readline())['event']=='start'
        assert json.loads(p.stdout.readline())['event']=='initial'
        p2=launch(other,stop,'--resume','--seconds',1)
        check(p2,78)  # dedicated state-dir lock is held across binary replacement
        p.send_signal(signal.SIGTERM)
        assert check(p,130)[-1]['event']=='signal'
        saved=(stop/filename).read_bytes()
        assert saved[:len(b'SANDUZ801-CHECKPOINT\x01')]==b'SANDUZ801-CHECKPOINT\x01'
    finally:
        if p.poll() is None:p.kill();p.wait()
    assert check(launch(binary,stop,'--resume','--seconds',2),0)[-1]['event']=='deadline'
    assert (stop/filename).read_bytes()!=saved
    check(launch(binary,stop,'--resume','--seconds',86401),64)
    print('private directory lock + graceful durable interruption + verified duration cap',flush=True)
