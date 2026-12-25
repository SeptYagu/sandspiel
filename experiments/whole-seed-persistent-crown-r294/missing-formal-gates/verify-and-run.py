"""Exact nine unexecuted original release gate commands on one detached already-built source.
This intentionally does not compile/publish a release asset or run completed gates again.
"""
import hashlib,json,os,subprocess,sys,time
from pathlib import Path
from datetime import datetime,timezone
root=Path.cwd();p=root/'experiments/whole-seed-persistent-crown-r294/missing-formal-gates';proof=root/'proof';s=root/'.exact-source';proof.mkdir(exist_ok=True)
source='8956b80ef63b25a28d56d2c345ff95e5d166c5b1';tree='d90d88551bb9bcb2d82befb007393e1e4b59a28e';parent='01f8c764a9173f761471e63532b999fafbbb6e50'
researchParent='16aee861608214a18445196c43541b704d67c655';researchTree='04b996bec3b01d4c676f2d122720bb296cf126cc'
H=lambda b:hashlib.sha256(b).hexdigest()
def git(*args,cwd=root):return subprocess.check_output(['git',*args],cwd=cwd,text=True).strip()
assert os.environ['GITHUB_REPOSITORY']=='SeptYagu/sandspiel' and os.environ['GITHUB_REF']=='refs/heads/dot/test-visible-seed-own-water-r292'
assert git('rev-parse','HEAD')==os.environ['GITHUB_SHA'] and git('rev-parse','HEAD^')==researchParent and git('rev-parse','HEAD^^{tree}')==researchTree
assert git('rev-parse','HEAD',cwd=s)==source and git('rev-parse','HEAD^{tree}',cwd=s)==tree and git('rev-parse','HEAD^',cwd=s)==parent
allowed=[f'experiments/whole-seed-persistent-crown-r294/missing-formal-gates/{n}'for n in ['PREREG.md','verify-and-run.py']]
assert git('diff','--name-only','HEAD^','HEAD').splitlines()==sorted(allowed)
for f,h in {'crate/Cargo.toml':'da0ffafe377948f2bf9a09a385d940e4739d2e4a','crate/src/botany.rs':'6b209108893616e51355844171ee7edfe9ac6f1d','crate/src/lifetime.rs':'7db64f242ab86fe99ab4f25fad1bfa9be9e28801','crate/src/lib.rs':'28eb8e2a7c4b2f9fff2b55ad94d6393591e25407','.github/workflows/uz801-release.yml':'26267c49aa72e5fab9d9df69f7fe6de040e46ea1'}.items():assert git('hash-object',f,cwd=s)==h
L=json.loads((p/'prior-proof-lock.json').read_bytes())
for key,lk in L.items():
 d=root/key;m={n.removeprefix('./'):h for h,n in (l.split('  ',1)for l in (d/'evidence.sha256').read_text().splitlines())}
 assert m==lk['members'] and set(m)=={f.relative_to(d).as_posix()for f in d.rglob('*')if f.is_file()}-{'evidence.sha256'}
 assert all(H((d/n).read_bytes())==h for n,h in m.items()) and (d/'source').read_text().splitlines()==lk['sourceLines']
old=root/'prior-source-preflight';wit=root/'prior-corrected-witness'
assert (old/'source').read_text().splitlines()==['bf55ff10037f1c8585c09df5fcbec2cb1787bb8e',source,tree,parent]
assert 'test result: ok. 192 passed; 0 failed' in (old/'native-ecology.log').read_text()
assert 'complete original release build and tests passed on exact new source; no publish step' in (old/'verified.txt').read_text()
assert (old/'exact-original-release.yml').read_bytes()==(s/'.github/workflows/uz801-release.yml').read_bytes()
q=json.loads((wit/'summary.json').read_bytes());assert q['exactOptionalSource']==source and q['originalCompileRun']==51698656239 and not q['newCompilation'] and all(q['pairs'][k]['actualWasmSixCasesEqual']and q['pairs'][k]['ABIEqual'] and q['pairs'][k]['native104ByteEqual']for k in ['old-off','reference-on'])
gates=json.loads((p/'remaining-gates.json').read_bytes());original=(s/'.github/workflows/uz801-release.yml').read_text().splitlines()
assert len(gates)==9
for g in gates:
 key='      - name: '+g['name'];assert original.count(key)==1;i=original.index(key)
 block=[]
 for l in original[i+1:]:
  if l.startswith('      - '):break
  block.append(l)
 assert '        run: '+g['run'] in block
 if 'working-directory'in g:assert '        working-directory: '+g['working-directory'] in block
 if 'if'in g:assert '        if: '+g['if'] in block
# Exact earlier preflight compiled/debug prerequisites succeeded. Preserve the
# earlier original jobs, use their verified lock and run precisely nine missing
# names, all unconditionally here because original prerequisite was successful.
(proof/'source').write_text('\n'.join([os.environ['GITHUB_SHA'],source,tree,parent,researchParent])+'\n')
(proof/'exact-original-release.yml').write_bytes((s/'.github/workflows/uz801-release.yml').read_bytes())
(proof/'remaining-gates.json').write_bytes((p/'remaining-gates.json').read_bytes())
(proof/'prior-proof-lock.json').write_bytes((p/'prior-proof-lock.json').read_bytes())
lock=(old/'Cargo.lock').read_bytes();(s/'crate/Cargo.lock').write_bytes(lock);(proof/'Cargo.lock').write_bytes(lock)
# The original pnpm install --no-frozen-lockfile actually generates a changed
# tracked dependency lock. Preserve both versions and the original setup
# result; do not restore or conceal it, and permit no other tracked changes.
dirty=git('diff','--name-only',cwd=s);(proof/'tracked-before.txt').write_text(dirty+'\n')
assert set(dirty.splitlines())<={'pnpm-lock.yaml'}
committed_pnpm=subprocess.check_output(['git','show','HEAD:pnpm-lock.yaml'],cwd=s)
assert hashlib.sha1(f'blob {len(committed_pnpm)}\0'.encode()+committed_pnpm).hexdigest()=='5ccd130423657edbc2cd0f2cf354e327137cb5ec'
actual_pnpm=(s/'pnpm-lock.yaml').read_bytes();assert ('pnpm-lock.yaml'in dirty.splitlines())==(actual_pnpm!=committed_pnpm)
(proof/'committed-pnpm-lock.yaml').write_bytes(committed_pnpm)
(proof/'actual-resolved-pnpm-lock.yaml').write_bytes(actual_pnpm)
(proof/'actual-pnpm-lock.diff').write_bytes(subprocess.check_output(['git','diff','--','pnpm-lock.yaml'],cwd=s))
env=dict(os.environ,GITHUB_SHA=source)
for cmd,name in [(['rustc','--version'],'rustc.txt'),(['node','--version'],'node.txt'),(['pnpm','--version'],'pnpm.txt')]:
 (proof/name).write_bytes(subprocess.check_output(cmd,cwd=s,env=env))
assert (proof/'rustc.txt').read_text().strip()=='rustc 1.101.0 (4fe83d837 2026-12-22)'
assert (proof/'pnpm.txt').read_text().strip()=='9.15.9'
cases=[]
for i,g in enumerate(gates,1):
 here=s/g.get('working-directory','.')
 begun=datetime.now(timezone.utc).isoformat();t=time.monotonic()
 print('ORIGINAL_MISSING_GATE_BEGIN',i,g['name'],g['run'],flush=True)
 log=proof/f'gate-{i:02}.log'
 with log.open('w',encoding='utf-8')as f:
  proc=subprocess.Popen(['/bin/bash','-e','-o','pipefail','-c',g['run']],cwd=here,env=env,stdout=subprocess.PIPE,stderr=subprocess.STDOUT,encoding='utf-8',errors='replace')
  for line in proc.stdout:
   f.write(line);f.flush();print(line,end='',flush=True)
  ret=proc.wait()
 cases.append({'name':g['name'],'exactOriginalCommand':g['run'],'workingDirectory':g.get('working-directory','.'),'originalPrerequisite':g.get('if'),'actualExitCode':ret,'startedUTC':begun,'seconds':round(time.monotonic()-t,3),'logSHA':H(log.read_bytes())})
 print('ORIGINAL_MISSING_GATE_END',i,ret,flush=True)
dirty=git('diff','--name-only',cwd=s);sourceStillExact=set(dirty.splitlines())<={'pnpm-lock.yaml'};lockStillExact=(s/'crate/Cargo.lock').read_bytes()==lock;pnpmStillExact=(s/'pnpm-lock.yaml').read_bytes()==actual_pnpm
(proof/'tracked-after.txt').write_text(dirty+'\n')
summary={'workflowHead':os.environ['GITHUB_SHA'],'exactSource':source,'exactTree':tree,'actualPreviousFormalPreflightRun':51698656239,'actualPreviousCorrectedWitnessRun':51702786411,'existingOriginalPrerequisitesAreSuccessfulAndHashVerified':True,'allNineMissingOriginalGatesExecuted':len(cases)==9,'newReleaseBuild':False,'noDeployment':True,'trackedSourceOtherThanOriginalSetupGeneratedPnpmLockUnchanged':sourceStillExact,'priorGeneratedCargoLockUnchanged':lockStillExact,'actualResolvedPnpmLockUnchangedDuringGates':pnpmStillExact,'committedPnpmLockSHA256':H(committed_pnpm),'actualResolvedPnpmLockSHA256':H(actual_pnpm),'cases':cases}
(proof/'summary.json').write_text(json.dumps(summary,indent=2,sort_keys=True)+'\n')
assert sourceStillExact and lockStillExact and pnpmStillExact and all(x['actualExitCode']==0 for x in cases)
