"""Transform the pinned official workflow into an inactive, read-only, non-publishing mirror.
All original test command bodies remain exact after adding actual source-SHA export.
The single final publisher step is completely absent. No execution occurs here."""
import pathlib,re,json,hashlib,yaml,sys
original=pathlib.Path(sys.argv[1]).read_text()
def git(b):return hashlib.sha1(b'blob '+str(len(b)).encode()+b'\0'+b).hexdigest()
assert git(original.encode())=='26267c49aa72e5fab9d9df69f7fe6de040e46ea1'
old=yaml.load(original,Loader=yaml.BaseLoader);steps=old['jobs']['build']['steps']
assert steps[-1]['name']=='Publish static build branch'
assert 'git -C "$out" push origin HEAD:refs/heads/uz801-dist' in steps[-1]['run']
body=original.split('    steps:\n',1)[1].split('      - name: Publish static build branch\n',1)[0]
chunks=[x for x in re.split(r'(?m)(?=^      - )',body)if x]
assert len(chunks)==len(steps)-1
header='''# Inactive non-publishing mirror of the reviewed official build and testing gates.
name: Sandspiel exact default-off Organic candidate complete preflight only (no publication)
on:
  push:
    branches: [dot/test-visible-seed-own-water-r292]
    paths: [.github/workflows/visible-seed-own-water-r292.yml]
permissions:
  contents: read
  actions: read
concurrency:
  group: visible-seed-own-water-r292
  cancel-in-progress: false
env:
  SAND_QUALIFICATION_SOURCE: 4872e678fdd0607415f48e8ce4585baf0b5827c9
  SAND_QUALIFICATION_TREE: 9d7e4ef89431763f7522146fb5e951cd2976c887
jobs:
  full-nonpublishing-qualification:
    runs-on: ubuntu-latest
    timeout-minutes: 60
    steps:
'''
checkout='''      - uses: actions/checkout@v4
        with:
          ref: 4872e678fdd0607415f48e8ce4585baf0b5827c9
          fetch-depth: 2
          persist-credentials: false
      - name: Verify exact detached candidate and non-publishing research boundary
        run: |
          set -euo pipefail
          test "$GITHUB_REPOSITORY" = SeptYagu/sandspiel
          test "$GITHUB_REF" = refs/heads/dot/test-visible-seed-own-water-r292
          test "$(git rev-parse HEAD)" = "$SAND_QUALIFICATION_SOURCE"
          test "$(git rev-parse HEAD^{tree})" = "$SAND_QUALIFICATION_TREE"
          test "$(git rev-parse HEAD^)" = cf73d78a2c3fee45b278e8b75c3c3d4600ac9645
          test "$(git rev-list --parents -n1 HEAD | wc -w)" = 2
          test -z "$(git status --porcelain)"
          printf '%s\\n' crate/Cargo.toml crate/src/botany.rs crate/src/replay.rs crate/src/root_organic_mineral_research.rs tests/engine-replay.cjs tests/organic-root-replay-pins.json | diff - <(git diff --name-only HEAD^ HEAD | LC_ALL=C sort)
          test "$(git hash-object crate/Cargo.toml)" = 7f559149412f56c992cd87ed28499dcdea781cec
          test "$(git hash-object crate/src/botany.rs)" = 26bcf26368f4a3fec8572e53edb9956142ef4f42
          test "$(git hash-object crate/src/replay.rs)" = 3c08736f588c6a0ca6ff4d7f16d94903ceedefa3
          test "$(git hash-object crate/src/root_organic_mineral_research.rs)" = a6fe157613120cdcd3fbdb5987e61f150c8f26d5
          test "$(git hash-object tests/engine-replay.cjs)" = d8ef89036f902963cc870f2d8fea24e3e712a42f
          test "$(git hash-object tests/organic-root-replay-pins.json)" = bdfab7e338392876dab1d7d02c6bb60d43a1c298
          test "$(git hash-object crate/src/bench.rs)" = 512e51c1566ef548cffd278ab639324fe56af45f
          test "$(git hash-object crate/src/scenarios.rs)" = 888e9c8bad806986260119b727f35506bf53cad0
          test "$(git hash-object crate/src/species.rs)" = 580051e0590efd366a113cb4c273761015d9b777
          test "$(git hash-object .github/workflows/uz801-release.yml)" = 26267c49aa72e5fab9d9df69f7fe6de040e46ea1
          python3 - <<'PY2'
          import subprocess,tomllib
          from pathlib import Path
          before=tomllib.loads(subprocess.check_output(['git','show','HEAD^:crate/Cargo.toml']).decode())
          after=tomllib.loads(Path('crate/Cargo.toml').read_text())
          assert after['features'].pop('grass-root-organic-mineral')==[]
          assert after['features'].pop('grass-root-organic-second-reserve')==['grass-root-organic-mineral']
          assert before==after and after['features']['default']==['console_error_panic_hook']
          PY2
          mkdir -p "$RUNNER_TEMP/full-qualification-proof"
          { date -u --iso-8601=seconds;cat /proc/loadavg;head -n1 /proc/stat;grep -E '^(MemTotal|MemAvailable):' /proc/meminfo;for n in /sys/fs/cgroup/cpu.max /sys/fs/cgroup/cpu.stat /sys/fs/cgroup/memory.current /sys/fs/cgroup/memory.peak;do if test -r "$n";then printf '%s\\n' "$n";cat "$n";fi;done; } >"$RUNNER_TEMP/full-qualification-proof/resource-before.txt" || :
          printf 'researchHead=%s\\nsource=%s\\nsourceTree=%s\\nsourceParent=%s\\nformalWorkflowBlob=%s\\npreflightOnly=true\\nnoPublication=true\\nnoDeployment=true\\n' "$GITHUB_SHA" "$SAND_QUALIFICATION_SOURCE" "$SAND_QUALIFICATION_TREE" "$(git rev-parse HEAD^)" "$(git hash-object .github/workflows/uz801-release.yml)" >"$RUNNER_TEMP/full-qualification-proof/provenance.txt"
          printf 'independentOptionActualRun=52159106080\\npriorActualOfficialV331Run=52134143946\\npriorActualOfficialV331Dist=517ec87d0ccb9e79e78a90c2475008bde5b0d006\\npriorActualPublicV331WasmSHA256=87c818e03d87c709eb87b3eeb3b474c7579de770cd76b3e88d8b4858f950744d\\n' >>"$RUNNER_TEMP/full-qualification-proof/provenance.txt"
      - uses: actions/download-artifact@v4
        with:
          name: r392-exact-off-preflight
          path: ${{ runner.temp }}/prior-v330-locked
          run-id: 52029639011
          github-token: ${{ github.token }}
      - name: Verify and pin already reviewed candidate lockchain
        run: |
          set -euo pipefail
          lock="$RUNNER_TEMP/prior-v330-locked"
          (cd "$lock" && sha256sum --strict --check evidence.sha256)
          test "$(sha256sum "$lock/Cargo.lock"|cut -d' ' -f1)" = a70fee1f7582c1e1be6b099a11bc65d85bbaedac690da15b8034f067a23befdd
          test "$(sha256sum "$lock/candidate.wasm"|cut -d' ' -f1)" = 87c818e03d87c709eb87b3eeb3b474c7579de770cd76b3e88d8b4858f950744d
          cp "$lock/Cargo.lock" crate/Cargo.lock
'''
transformed=[]
for i,(chunk,step) in enumerate(zip(chunks,steps[:-1])):
 if i==0:
  assert step['uses']=='actions/checkout@v4';transformed.append(checkout);continue
 if step.get('uses')=='dtolnay/rust-toolchain@stable':
  a='          targets: wasm32-unknown-unknown\n';assert a in chunk
  chunk=chunk.replace(a,"          toolchain: '1.101.0'\n"+a)
 if step.get('uses')=='actions/cache@v4':
  chunk=chunk.replace('uses: actions/cache@v4','uses: actions/cache/restore@v4')
 if step.get('uses')=='actions/upload-artifact@v4':
  chunk=chunk.replace('      - uses: actions/upload-artifact@v4\n','      - uses: actions/upload-artifact@v4\n        id: life-proof\n').replace('name: life-reference-${{ github.sha }}','name: life-reference-preflight-${{ env.SAND_QUALIFICATION_SOURCE }}')
 if 'run' in step:
  m=re.search(r'(?m)^        run: (.*)$',chunk);assert m
  if m.group(1)=='|':
   chunk=chunk[:m.end()]+'\n          export GITHUB_SHA="$SAND_QUALIFICATION_SOURCE"'+chunk[m.end():]
  else:
   assert m.group(1)==step['run'],(m.group(1),step['run'])
   chunk=chunk[:m.start()]+'        run: |\n          export GITHUB_SHA="$SAND_QUALIFICATION_SOURCE"\n          '+m.group(1)+chunk[m.end():]
 transformed.append(chunk)
extra='''      - name: Verify exact candidate full build with default-off public WASM parity
        run: |
          set -euo pipefail
          proof="$RUNNER_TEMP/full-qualification-proof"
          test "$(git rev-parse HEAD)" = "$SAND_QUALIFICATION_SOURCE"
          test "$(git rev-parse HEAD^{tree})" = "$SAND_QUALIFICATION_TREE"
          cmp crate/Cargo.lock "$RUNNER_TEMP/prior-v330-locked/Cargo.lock"
          test "$(cat dist/build-commit.txt)" = "$SAND_QUALIFICATION_SOURCE"
          grep -F "$SAND_QUALIFICATION_SOURCE" dist/index.html
          mapfile -t wasm < <(find dist -type f -name '*.module.wasm')
          test "${#wasm[@]}" = 1
          test "$(sha256sum "${wasm[0]}"|cut -d' ' -f1)" = 87c818e03d87c709eb87b3eeb3b474c7579de770cd76b3e88d8b4858f950744d
          cmp "${wasm[0]}" "$RUNNER_TEMP/prior-v330-locked/candidate.wasm"
          rustc --version >>"$proof/provenance.txt"
          wasm-pack --version >>"$proof/provenance.txt"
          node --version >>"$proof/provenance.txt"
          printf 'staticFileCount=%s\\npublicV331WasmByteExact=true\\noriginalAllPrepublishGatesPassed=true\\nactualDeploymentStillUnperformed=true\\n' "$(find dist -type f | wc -l)" >>"$proof/provenance.txt"
      - name: Retain exact full candidate and partial results without any publish step
        if: always()
        env:
          LIFE_UPLOAD_OUTCOME: ${{ steps.life-proof.outcome }}
        run: |
          set -euo pipefail
          proof="$RUNNER_TEMP/full-qualification-proof"
          mkdir -p "$proof"
          { date -u --iso-8601=seconds;cat /proc/loadavg;head -n1 /proc/stat;grep -E '^(MemTotal|MemAvailable):' /proc/meminfo;for n in /sys/fs/cgroup/cpu.max /sys/fs/cgroup/cpu.stat /sys/fs/cgroup/memory.current /sys/fs/cgroup/memory.peak;do if test -r "$n";then printf '%s\\n' "$n";cat "$n";fi;done; } >"$proof/resource-after.txt" || :
          if test -f "$RUNNER_TEMP/native-ecology.log"; then cp "$RUNNER_TEMP/native-ecology.log" "$proof/native-ecology.log"; fi
          if [[ "$LIFE_UPLOAD_OUTCOME" != success ]] && test -d "$RUNNER_TEMP/life"; then cp -a "$RUNNER_TEMP/life" "$proof/partial-life"; fi
          if test -f crate/Cargo.lock; then cp crate/Cargo.lock "$proof/Cargo.lock"; fi
          if test -f pnpm-lock.yaml; then cp pnpm-lock.yaml "$proof/pnpm-lock.yaml"; fi
          if test -d dist; then cp -a dist "$proof/dist"; fi
          (cd "$proof" && find . -type f ! -name evidence.sha256 -print0 | LC_ALL=C sort -z | xargs -0r sha256sum >evidence.sha256)
      - uses: actions/upload-artifact@v4
        if: always()
        with:
          name: exact-full-candidate-preflight-no-publish
          path: ${{ runner.temp }}/full-qualification-proof
          if-no-files-found: error
          retention-days: 30
'''
new=header+''.join(transformed)+extra
y=yaml.load(new,Loader=yaml.BaseLoader);newsteps=y['jobs']['full-nonpublishing-qualification']['steps']
assert len(newsteps)==len(steps)+5
assert y['permissions']=={'contents':'read','actions':'read'}
assert y['on']=={'push':{'branches':['dot/test-visible-seed-own-water-r292'],'paths':['.github/workflows/visible-seed-own-water-r292.yml']}}
assert 'git -C "$out" push' not in new and 'workflow_dispatch:' not in new
preserved=[]
# Source checkout is substituted by four exact read-only steps. Every following
# original action and shell gate before publisher remains in original order.
for oldstep,newstep in zip(steps[1:-1],newsteps[4:4+len(steps)-2]):
 expected=dict(oldstep)
 if 'run' in expected:
  original_body=expected['run']
  changed=newstep['run']
  assert changed.startswith('export GITHUB_SHA="$SAND_QUALIFICATION_SOURCE"\n')
  assert changed.split('\n',1)[1].rstrip('\n')==original_body.rstrip('\n'),expected.get('name')
  expected['run']=changed
 if expected.get('uses')=='dtolnay/rust-toolchain@stable':
  expected['with']=dict(expected['with'],toolchain='1.101.0')
 if expected.get('uses')=='actions/cache@v4':expected['uses']='actions/cache/restore@v4'
 if expected.get('uses')=='actions/upload-artifact@v4':
  expected['id']='life-proof'
  expected['with']=dict(expected['with'],name='life-reference-preflight-${{ env.SAND_QUALIFICATION_SOURCE }}')
 assert expected==newstep,(expected,newstep)
 preserved.append({'name':oldstep.get('name') or oldstep.get('uses') or oldstep.get('run'),'originalRunBodySHA256':hashlib.sha256(oldstep['run'].encode()).hexdigest()if 'run' in oldstep else None,'exactBodyAfterExplicitSourceExport':'run' in oldstep})
assert len(preserved)==len(steps)-2
assert not any('publish static build branch' in (s.get('name','').lower()) for s in newsteps)
out=pathlib.Path(sys.argv[2]);out.write_text(new)
audit={'officialBlob':git(original.encode()),'officialSteps':len(steps),'preflightSteps':len(newsteps),'originalPrepublishNonCheckoutStepsPreserved':len(preserved),'originalRunBodiesPreserved':sum(x['exactBodyAfterExplicitSourceExport'] for x in preserved),'onlyRemovedOfficialStep':steps[-1]['name'],'originalPublisherNotExecuted':True,'candidate':'4872e678fdd0607415f48e8ce4585baf0b5827c9','candidateTree':'9d7e4ef89431763f7522146fb5e951cd2976c887','permissions':y['permissions'],'exactActionChanges':['checkout pinned detached candidate/read-only credentials','stable Rust pinned to actual 1.101.0','cache restore only','life artifact renamed and explicit receipt id','each original command exports the exact verified source SHA, not the research trigger SHA'],'newSteps':['source/parent/tree/default verification','read prior locked artifact','verify lock','extra exact default public WASM check','retain partial/full local artifact','upload proof'],'candidateSourceBranchMoved':False,'formalPublishWorkflowExecuted':False,'actualRequiredDeploymentDone':False,'proposalBytes':len(new.encode()),'proposalGit':git(new.encode()),'proposalSHA256':hashlib.sha256(new.encode()).hexdigest(),'preserved':preserved}
pathlib.Path(sys.argv[3]).write_text(json.dumps(audit,indent=2)+'\n')
print(json.dumps({k:v for k,v in audit.items()if k!='preserved'}))
