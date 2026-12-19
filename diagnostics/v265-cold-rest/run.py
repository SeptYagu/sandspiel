"""Prospective hosted Actions only. Do NOT invoke as local static verification."""
import csv, hashlib, json, os, re, shutil, subprocess, sys, time
from pathlib import Path
BASE='bbc2915cba0352db5eca21be1ba0c001f3d6d919'
DIST='977da68a762e15935acb3e629a51d58a0565fe45'
ARCH='c529930f40853578a3a99b5517754969775e3cc4d7006103469a11a02d3d6462'
PATCH='5c0145863cd7b00328b250698cad2aeea1911861c85ca50bad15d6b8f5b6da87'
MOD='lifetime::fungal_founder::fungal_founder_life_reference'
WASM='2c1ec97c1c0e43478c40.module.wasm'
HERE=Path(__file__).resolve().parent
def ck(a,m):
 if not a: raise RuntimeError(m)
def sha(p): return hashlib.sha256(p.read_bytes()).hexdigest()
def run(*cmd,cwd=None,env=None,timeout=360):
 return subprocess.check_output([str(v) for v in cmd],cwd=cwd,env=env,timeout=timeout,text=True)
def git(p,*a): return run('git','-C',p,*a).strip()
def write(p,x):
 with p.open('x') as fd:json.dump(x,fd,indent=1)
def main(root):
 os.umask(0o077)
 sha_run=os.environ['GITHUB_SHA']
 ck(os.environ.get('GITHUB_ACTIONS')=='true' and os.environ.get('GITHUB_EVENT_NAME')=='push' and
    os.environ.get('GITHUB_REF')=='refs/heads/dot/test-v265-cold-rest-2019' and os.environ.get('GITHUB_REPOSITORY')=='SeptYagu/sandspiel','isolated official branch only')
 a=root/'A'; ar=root/'archive'; ev=root/'evidence'; lab=HERE/'parity'
 ck(root==(Path(os.environ['RUNNER_TEMP'])/'panel').resolve() and HERE==(root/'design/diagnostics/v265-cold-rest'),'fresh hosted sandbox')
 ck(git(root/'design','rev-parse','HEAD')==sha_run and git(a,'rev-parse','HEAD')==BASE and git(ar,'rev-parse','HEAD')==DIST,'ref mismatch')
 ck(sha(lab/'SHA256SUMS')=='72236e630af76167b6cdc4de88634926a74ce3f8fe599e4b8077196e9a08bd6c' and sha(HERE/'cold-rest-32-to-64.patch')==PATCH,'package pins')
 ck(sha(HERE/'archive-window-hashes.json')=='6e786348e9b63abc3bfc04c81a26389fdc7131bac58907e22d321b45ef179159','historical digest commitments not verified')
 ck(not (ev/'A').exists() and not (ev/'parity.json').exists(),'never consume stale proof')
 write(ev/'inputs.json',dict(source=BASE,dist=DIST,workflow=sha_run,run=os.environ['GITHUB_RUN_ID'],attempt=os.environ['GITHUB_RUN_ATTEMPT'],zip=ARCH,patch=PATCH,toolchain=run('rustc','-Vv'),node=run('node','-v')))
 # Each worktree is a snapshot of A rather than a mutable branch. No pushes or write credentials.
 run(sys.executable,lab/'prepare-untreated.py',a,ar)
 # Force identical Cargo resolution/lock in all arms, with distinct build target directories.
 run('cargo','generate-lockfile','--manifest-path',a/'crate/Cargo.toml',cwd=a)
 lock=a/'crate/Cargo.lock'; ck(lock.is_file(),'manifest root/lock unverified')
 shutil.copy2(lock,ev/'Cargo.lock')
 for p in ('Aobs','B','Bobs'):
  ck(not (root/p).exists(),'fresh directory')
  shutil.copytree(a,root/p,ignore=shutil.ignore_patterns('.git','target'))
 def arm(name):
  src=root/name; base=ev/name; base.mkdir()
  ck(sha(src/'crate/Cargo.lock')==sha(lock),'dependency drift')
  env={**os.environ,'CARGO_TARGET_DIR':str(root/('target-'+name)),'RUST_TEST_THREADS':'1'}
  for seed in (17040001,17040002):
   for season in (1,3):
    dst=base/f'dev-{seed}-s{season}';dst.mkdir()
    for habitat in ('mixed','forest'):
     e={**env,'PROOF':str(dst),'FUNGAL_DEVSEED':str(seed),'FUNGAL_SEASON':str(season),'FUNGAL_HABITAT':habitat,'FUNGAL_OUT':str(dst/('fungi-'+habitat+'.jsonl'))}
     proc=subprocess.run(['cargo','test','--release','--locked','--manifest-path',str(src/'crate/Cargo.toml'),'--lib',MOD,'--','--ignored','--exact','--test-threads=1'],cwd=src,env=e,text=True,stdout=subprocess.PIPE,stderr=subprocess.STDOUT,timeout=720)
     (dst/(habitat+'.log')).write_text(proc.stdout)
     ck(proc.returncode==0 and 'running 1 test' in proc.stdout and re.search(r'test result: ok\. 1 passed; 0 failed;',proc.stdout),f'{name}/{seed}/{season}/{habitat} failed or no matches')
    if name=='A':
     run('node',lab/'normal-archive.cjs',ar/WASM,cwd=src,env=e,timeout=480)
 arm('A')
 parity=json.loads(run(sys.executable,HERE/'baseline.py',ev/'A',sha_run,ev))
 ck([parity[k] for k in ('worlds','normal14FieldWasmCheckpoints','allNative13FieldAndIdArchiveChecks','originalFounders','ageOffWasmParity')]==[16,520,1040,64,False],'historical/public untreated parity')
 with (HERE/'archived-margins.csv').open() as fd: margins=list(csv.DictReader(fd))
 keys=set()
 for m in margins:
  sd,ss,off=int(m['seed']),int(m['season']),bool(int(m['age_off']));h=m['habitat'];keys.add((sd,ss,off,h))
  rs=[json.loads(i) for i in (ev/'A'/f'dev-{sd}-s{ss}'/f'fungi-{h}.jsonl').read_text().splitlines()]
  rs=[q for q in rs if q['noExpiry'] is off];later=rs[0]['laterFungi'];kids=[r for r in later if r['parent'] is not None and not r['arrival']]
  ck(len(rs)==4 and all(r['laterFungi']==later for r in rs) and
     [sum(r['observedTicks'] for r in rs),sum(r['censored'] for r in rs),len(kids),sum(r['censored'] for r in kids),*rs[0]['waterMinerals']]==
     [int(m[k]) for k in ('sum_min_ticks_d8','censored_at_d8','independent_births','independent_living_at_d8','water','minerals')],('archived eight-day window',sd,ss,h,off))
 ck(len(margins)==len(keys)==16,'archive panel incomplete')
 write(ev/'parity.json',dict(inputs=sha(ev/'inputs.json'),receipt=parity,oldDay8Margins=16,lock=sha(lock)))
 # Does not reach any observer edit, candidate patch application or candidate simulation if parity is missing.
 run(sys.executable,HERE/'observe.py',root/'Aobs')
 arm('Aobs')
 run(sys.executable,HERE/'compare.py','twins',ev/'A',ev/'Aobs',ev/'A-observer-neutral.json',sha(ev/'parity.json'))
 ck((ev/'A-observer-neutral.json').is_file(),'baseline neutrality receipt missing')
 for n in ('B','Bobs'):
  src=root/n
  ck(git(src if (src/'.git').exists() else a,'hash-object',str(src/'crate/src/botany.rs'))=='bb293e426ad0bbffa2b033bff5d49746713572b2','stock botany')
  # Apply the exact two-digit unified patch to a disposable directory, no Git writes or refs.
  run('patch','--batch','--fuzz=0','-p1','-i',HERE/'cold-rest-32-to-64.patch',cwd=src)
  ck(git(a,'hash-object',str(src/'crate/src/botany.rs'))=='ce416da4a657f29d12f95a4fff48a02260f270d6','treatment blob')
  if n=='Bobs':run(sys.executable,HERE/'observe.py',src)
  arm(n)
 run(sys.executable,HERE/'compare.py','twins',ev/'B',ev/'Bobs',ev/'B-observer-neutral.json',sha(ev/'A-observer-neutral.json'))
 ck((ev/'B-observer-neutral.json').is_file(),'treatment neutrality receipt missing')
 run(sys.executable,HERE/'compare.py','paired',ev,timeout=720)
 print('Completed isolated comparison only; inspect pair-report.json, not a release or LIFE-120 verdict.')
if __name__=='__main__':main(Path(sys.argv[1]).resolve())
