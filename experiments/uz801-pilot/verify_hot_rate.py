"""Actions-only native ARM integration evidence. Disposable checkpoint and /run fixture."""
import contextlib
import json
import os
from pathlib import Path
import queue
import signal
import subprocess
import sys
import tempfile
import threading
import time

BIN, OLD = [str(Path(p).resolve()) for p in sys.argv[1:]]
CP = "observer.v2.checkpoint"
DIR = "/run/dot-uz801-rate-ci-" + str(os.getpid())
RATE = DIR + "/tps"
ROOT_FIXTURE = r"""
import os, pathlib, sys, tempfile
d=pathlib.Path(sys.argv[1]); f=d/'tps'; op=sys.argv[2]
if op=='setup':
 d.mkdir(mode=0o755)
elif op=='finish':
 if f.exists() or f.is_symlink(): f.unlink()
 d.rmdir()
elif op=='missing':
 f.unlink()
elif op=='unsafe-dir':
 d.chmod(0o775)
elif op=='safe-dir':
 d.chmod(0o755)
elif op=='symlink':
 f.unlink(missing_ok=True)
 f.symlink_to('/etc/hostname')
elif op=='fifo':
 f.unlink(missing_ok=True)
 os.mkfifo(f,0o644)
else:
 payload=sys.argv[3].encode()
 fd,raw=tempfile.mkstemp(prefix='.tps-',dir=d)
 with os.fdopen(fd,'wb') as out:
  out.write(payload);out.flush()
  if op=='wrong-owner':os.fchown(out.fileno(),65534,65534)
  os.fchmod(out.fileno(),0o640 if op=='private' else (0o666 if op=='writable' else 0o644))
  os.fsync(out.fileno())
 os.replace(raw,f)
"""
def control(op, raw=""):
    subprocess.run(["sudo","-n","/usr/bin/python3","-c",ROOT_FIXTURE,DIR,op,raw],check=True,timeout=6)

@contextlib.contextmanager
def launched(*args):
    cmd=[BIN,*map(str,args)]
    with tempfile.TemporaryFile(mode="w+") as err:
        p=subprocess.Popen(cmd,stdout=subprocess.PIPE,stderr=err,text=True)
        q=queue.Queue()
        def reader():
            try:
                for line in p.stdout:
                    q.put(json.loads(line))
            except Exception as exc:
                q.put(exc)
            finally:
                q.put(None)
        t=threading.Thread(target=reader,daemon=True);t.start()
        records=[]
        def until(kind, *, seconds=6, **where):
            end=time.monotonic()+seconds
            while True:
                left=end-time.monotonic()
                assert left>0,(kind,where,records)
                try: row=q.get(timeout=left)
                except queue.Empty: raise AssertionError((kind,where,records)) from None
                if row is None:
                    err.seek(0);raise AssertionError((kind,where,records,err.read()))
                if isinstance(row,Exception):raise row
                records.append(row)
                assert row["event"] not in {"hard_stop","memory_guard","checkpoint_error"},records
                if row["event"]==kind and all(row.get(k)==v for k,v in where.items()): return row
        try:
            yield p,until,records
        finally:
            if p.poll() is None: p.kill()
            p.wait(timeout=4);t.join(timeout=4)

def run(exe,*args,code=0):
    p=subprocess.run([exe,*map(str,args)],capture_output=True,text=True,timeout=30)
    assert p.returncode==code,(p.args,p.returncode,p.stdout,p.stderr)
    return [json.loads(x) for x in p.stdout.splitlines()]

def state_args(d,*extra):
    return ("--state-dir",d,*extra)

def verify_rate(a,z,rate,*,minimum_name="prior_min_interval_us"):
    ms=z["elapsed_ms"]-a.get("elapsed_ms",0)
    n=z["tick"]-a["tick"]
    assert ms>=1100 and n>=int(.65*rate*ms/1000),(a,z,rate)
    assert n<=1+(ms+1)*rate//1000,(a,z,rate)
    assert z[minimum_name]>=1_000_000//rate,(a,z,rate)
    return {"tps":rate,"elapsed_ms":ms,"ticks":n,"min_interval_us":z[minimum_name]}

control("setup")
try:
  with tempfile.TemporaryDirectory() as temp:
    base=Path(temp);live=base/"live";live.mkdir(mode=0o700)
    control("write","15\n")
    with launched(*state_args(live,"--new","--preset","riverbend-meadow","--seconds",55,"--tps",15,"--rate-file",RATE)) as (p,wait,rows):
      pid=p.pid
      start=wait("start",max_tps=15,seconds=55)
      active=wait("rate_control",pid=pid,tps=15)
      wait("initial")
      time.sleep(1.7)
      control("write","28\n")
      a=wait("rate_changed",pid=pid,**{"from":15,"tps":28,"paused":False})
      first=verify_rate(active,a,15)
      # None of these settings may become the active rate. Each is read and
      # explicitly rejected before the next replacement.
      issues=[]
      for op,raw,error in [
          ("write","30","invalid_value"),("wrong-owner","30\n","unsafe_file"),
          ("write","31\n","invalid_value"),("unsafe-dir","","unsafe_parent"),
          ("symlink","","unsafe_file"),("fifo","","unsafe_file"),
          ("missing","","unavailable"),("writable","30\n","unsafe_file")]:
        if op=="symlink":control("safe-dir")
        # Read-error logs are deduped. Restore a valid no-op between same reasons.
        if op=="fifo":
          control("write","28\n");time.sleep(1.25)
        control(op,raw)
        issues.append(wait("rate_file_issue",reason=error,tps=28)["reason"])
      control("write","30\n")
      b=wait("rate_changed",pid=pid,**{"from":28,"tps":30,"paused":False})
      second=verify_rate(a,b,28)
      time.sleep(1.7)
      control("write","17\n")
      c=wait("rate_changed",pid=pid,**{"from":30,"tps":17,"paused":False})
      third=verify_rate(b,c,30)
      time.sleep(1.7)
      p.send_signal(signal.SIGUSR1)
      held=wait("paused",reason="operator_or_site_hold")
      control("write","23\n")
      d=wait("rate_changed",pid=pid,**{"from":17,"tps":23,"paused":True})
      assert d["tick"]==held["tick"],(held,d)
      verify_rate(c,dict(d,elapsed_ms=held["elapsed_ms"]),17)
      time.sleep(.35)
      p.send_signal(signal.SIGUSR2)
      res=wait("resumed",reason="operator_or_site_hold",seconds=37)
      assert res["tick"]==held["tick"] and res["paused_ms"]>1000,(held,res)
      last=wait("rate_final",pid=pid,tps=23,seconds=57)
      deadline=wait("deadline")
      assert 55000<=last["elapsed_ms"]<56000 and deadline["tick"]==last["tick"],(last,deadline)
      fourth=verify_rate(res,last,23,minimum_name="min_interval_us")
      assert [e["tps"] for e in rows if e["event"]=="rate_changed"]==[28,30,17,23],rows
      assert p.wait(timeout=4)==0
    assert (live/CP).exists()
    durable=run(BIN,*state_args(live,"--check-state"))[0]
    assert durable["tick"]==last["tick"]
    restarted=run(BIN,*state_args(live,"--resume","--seconds",4,"--tps",15,"--rate-file",RATE,"--ticks",1))
    assert restarted[0]["max_tps"]==23 and restarted[0]["initial_tick"]==durable["tick"]
    assert restarted[-1]["tick"]==durable["tick"]+1

    source=(live/CP).read_bytes()
    dyn=base/"paced"; fixed=base/"fixed"
    for dest in (dyn,fixed):
      dest.mkdir(mode=0o700);(dest/CP).write_bytes(source);(dest/CP).chmod(0o600)
    control("write","15\n")
    with launched(*state_args(dyn,"--resume","--seconds",25,"--tps",15,"--rate-file",RATE,"--ticks",130)) as (p,wait,rows):
      wait("rate_control")
      control("write","30\n");wait("rate_changed",tps=30)
      changed=wait("tick_limit")
      assert p.wait(timeout=4)==0
    static=run(OLD,*state_args(fixed,"--resume","--seconds",20,"--tps",15,"--ticks",130))
    assert static[-1]["tick"]==changed["tick"] and changed["tick"]==durable["tick"]+131
    assert (dyn/CP).read_bytes()==(fixed/CP).read_bytes()
    assert (live/CP).read_bytes()==source
    same=run(BIN,"--seconds",2,"--ticks",4)
    assert same[0]["max_tps"]==5 and not any(e["event"].startswith("rate_") for e in same)
    run(BIN,"--rate-file","relative","--seconds",1,code=64)
    control("missing")
    gone=run(BIN,"--tps",17,"--rate-file",RATE,"--seconds",2,"--ticks",4)
    assert gone[0]["max_tps"]==17 and gone[-1]["tick"]==4
    print(json.dumps(dict(pid_unchanged=True, caps=[15,28,30,17,23], verified_rates=[first,second,third,fourth], blocked_inputs=issues, frozen_tick=held["tick"], pause_ms=res["paused_ms"], deadline_ms=deadline["elapsed_ms"], restart_retained_tps=23, byte_identical_rollback_at_tick=changed["tick"], old_cli_unchanged=True)))
finally:
  control("finish")
