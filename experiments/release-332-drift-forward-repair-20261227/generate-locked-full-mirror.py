"""Exact read-only nonpublishing mirror of locked formal workflow."""
import pathlib,re,json,hashlib,yaml,sys
P=pathlib.Path
S='b3c50469510db35da72c80f4edbbe55bfe9caf03'
T='b2d64abc6c85461ecbc43b87c6914ae123d0b2d4'
PARENT='4872e678fdd0607415f48e8ce4585baf0b5827c9'
WF='704b152de9867e802fc8023af51ced863cf7d114'
J=lambda b:hashlib.sha1(b'blob '+str(len(b)).encode()+b'\0'+b).hexdigest()
H=lambda b:hashlib.sha256(b).hexdigest()
original=P(sys.argv[1]).read_text();assert J(original.encode())==WF
m=json.loads(P(sys.argv[2]).read_bytes());assert m['parent']==PARENT
old=yaml.load(original,Loader=yaml.BaseLoader);steps=old['jobs']['build']['steps'];assert len(steps)==35
assert steps[-1]['name']=='Publish static build branch'and 'check_release_source' in steps[-1]['run']
body=original.split('    steps:\n',1)[1].split('      - name: Publish static build branch\n',1)[0]
chunks=[c for c in re.split(r'(?m)(?=^      - )',body)if c];assert len(chunks)==len(steps)-1
header=f'''# Inactive read-only qualification mirror of reviewed locked formal release.
name: Sandspiel locked reproducible release full qualification only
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
  SAND_QUALIFICATION_SOURCE: {S}
  SAND_QUALIFICATION_TREE: {T}
jobs:
  full-nonpublishing-qualification:
    runs-on: ubuntu-latest
    timeout-minutes: 60
    steps:
'''
checkout=f'''      - uses: actions/checkout@v4
        with:
          ref: {S}
          fetch-depth: 2
          persist-credentials: false
      - name: Verify exact detached locked source and nonpublishing research boundary
        run: |
          set -euo pipefail
          test "$GITHUB_REPOSITORY" = SeptYagu/sandspiel
          test "$GITHUB_REF" = refs/heads/dot/test-visible-seed-own-water-r292
          test "$(git rev-parse HEAD)" = "$SAND_QUALIFICATION_SOURCE"
          test "$(git rev-parse HEAD^{{tree}})" = "$SAND_QUALIFICATION_TREE"
          test "$(git rev-parse HEAD^)" = {PARENT}
          test "$(git rev-list --parents -n1 HEAD | wc -w)" = 2
          test -z "$(git status --porcelain)"
          printf '%s\\n' {' '.join(sorted(m['sourceChanges']))} | diff - <(git diff --name-only HEAD^ HEAD | LC_ALL=C sort)
'''
for path,record in sorted(m['sourceChanges'].items()):
 checkout+=f'          test "$(git hash-object {path})" = {record["git"]}\n'
physics={'crate/Cargo.toml':'7f559149412f56c992cd87ed28499dcdea781cec','crate/src/botany.rs':'26bcf26368f4a3fec8572e53edb9956142ef4f42','crate/src/replay.rs':'3c08736f588c6a0ca6ff4d7f16d94903ceedefa3','crate/src/root_organic_mineral_research.rs':'a6fe157613120cdcd3fbdb5987e61f150c8f26d5','tests/engine-replay.cjs':'d8ef89036f902963cc870f2d8fea24e3e712a42f','tests/organic-root-replay-pins.json':'bdfab7e338392876dab1d7d02c6bb60d43a1c298','crate/src/bench.rs':'512e51c1566ef548cffd278ab639324fe56af45f','crate/src/scenarios.rs':'888e9c8bad806986260119b727f35506bf53cad0','crate/src/species.rs':'580051e0590efd366a113cb4c273761015d9b777'}
for path,val in physics.items():checkout+=f'          test "$(git hash-object {path})" = {val}\n'
checkout+='''          test "$(sha256sum crate/Cargo.lock|cut -d' ' -f1)" = a70fee1f7582c1e1be6b099a11bc65d85bbaedac690da15b8034f067a23befdd
          test "$(sha256sum pnpm-lock.yaml|cut -d' ' -f1)" = 1e093629398ce630300726c24ce4c50e7dc6b9efec0dd00fbd3837a146b28e11
          python3 - <<'PY2'
          import subprocess,tomllib
          from pathlib import Path
          after=tomllib.loads(Path('crate/Cargo.toml').read_text())
          before=tomllib.loads(subprocess.check_output(['git','show','HEAD^:crate/Cargo.toml']).decode())
          assert before==after and after['features']['default']==['console_error_panic_hook']
          assert after['features']['grass-root-organic-mineral']==[]
          assert after['features']['grass-root-organic-second-reserve']==['grass-root-organic-mineral']
          PY2
          mkdir -p "$RUNNER_TEMP/full-qualification-proof"
          { date -u --iso-8601=seconds;cat /proc/loadavg;head -n1 /proc/stat;grep -E '^(MemTotal|MemAvailable):' /proc/meminfo;for n in /sys/fs/cgroup/cpu.max /sys/fs/cgroup/cpu.stat /sys/fs/cgroup/memory.current /sys/fs/cgroup/memory.peak;do if test -r "$n";then printf '%s\\n' "$n";cat "$n";fi;done; } >"$RUNNER_TEMP/full-qualification-proof/resource-before.txt" || :
          printf 'researchHead=%s\\nsource=%s\\nsourceTree=%s\\nsourceParent=%s\\nformalWorkflowBlob=%s\\npreflightOnly=true\\nnoPublication=true\\nnoDeployment=true\\n' "$GITHUB_SHA" "$SAND_QUALIFICATION_SOURCE" "$SAND_QUALIFICATION_TREE" "$(git rev-parse HEAD^)" "$(git hash-object .github/workflows/uz801-release.yml)" >"$RUNNER_TEMP/full-qualification-proof/provenance.txt"
          printf 'priorActualIndependent128=52161052945\\nactualOfficialDriftRun332=52166283050\\npriorActualOfficialV331Dist=517ec87d0ccb9e79e78a90c2475008bde5b0d006\\nqualifiedDefaultWasmSHA256=87c818e03d87c709eb87b3eeb3b474c7579de770cd76b3e88d8b4858f950744d\\n' >>"$RUNNER_TEMP/full-qualification-proof/provenance.txt"
'''
trans=[]
for i,(chunk,step)in enumerate(zip(chunks,steps[:-1])):
 if i==0:
  assert step['uses']=='actions/checkout@v4';trans.append(checkout);continue
 if step.get('uses')=='actions/cache@v4':chunk=chunk.replace('uses: actions/cache@v4','uses: actions/cache/restore@v4')
 if step.get('uses')=='actions/upload-artifact@v4':chunk=chunk.replace('      - uses: actions/upload-artifact@v4\n','      - uses: actions/upload-artifact@v4\n        id: life-proof\n').replace('name: life-reference-${{ github.sha }}','name: life-reference-preflight-${{ env.SAND_QUALIFICATION_SOURCE }}')
 if 'run'in step:
  match=re.search(r'(?m)^        run: (.*)$',chunk);assert match
  if match.group(1)=='|':
   chunk=chunk[:match.end()]+'\n          export GITHUB_SHA="$SAND_QUALIFICATION_SOURCE"'+chunk[match.end():]
  else:
   assert match.group(1)==step['run']
   chunk=chunk[:match.start()]+'        run: |\n          export GITHUB_SHA="$SAND_QUALIFICATION_SOURCE"\n          '+match.group(1)+chunk[match.end():]
 trans.append(chunk)
extra='''      - name: Confirm exact same-job full locked qualification and seal
        run: |
          set -euo pipefail
          proof="$RUNNER_TEMP/full-qualification-proof"
          test "$(git rev-parse HEAD)" = "$SAND_QUALIFICATION_SOURCE"
          test "$(git rev-parse HEAD^{tree})" = "$SAND_QUALIFICATION_TREE"
          test "$(cat dist/build-commit.txt)" = "$SAND_QUALIFICATION_SOURCE"
          grep -F "$SAND_QUALIFICATION_SOURCE" dist/index.html
          git diff --exit-code -- crate/Cargo.lock pnpm-lock.yaml
          cmp "$RUNNER_TEMP/qualified-release-dist.sha256" <(cd dist && find . -type f -print0 | sort -z | xargs -0 sha256sum)
          sha256sum --check .github/release-default-wasm.sha256
          rustc --version >>"$proof/provenance.txt"
          wasm-pack --version >>"$proof/provenance.txt"
          node --version >>"$proof/provenance.txt"
          pnpm --version >>"$proof/provenance.txt"
          printf 'staticFileCount=%s\\npublicV331WasmByteExact=true\\noriginalAllPrepublishGatesPassed=true\\nactualDeploymentStillUnperformed=true\\n' "$(find dist -type f | wc -l)" >>"$proof/provenance.txt"
      - name: Retain exact locked full candidate and partial results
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
          if test -f .github/release-default-wasm.sha256; then cp .github/release-default-wasm.sha256 "$proof/release-default-wasm.sha256"; fi
          if test -f "$RUNNER_TEMP/qualified-release-dist.sha256"; then cp "$RUNNER_TEMP/qualified-release-dist.sha256" "$proof/qualified-release-dist.sha256"; fi
          if test -d dist; then cp -a dist "$proof/dist"; fi
          (cd "$proof" && find . -type f ! -name evidence.sha256 -print0 | LC_ALL=C sort -z | xargs -0r sha256sum >evidence.sha256)
      - uses: actions/upload-artifact@v4
        if: always()
        with:
          name: exact-locked-full-candidate-preflight-no-publish
          path: ${{ runner.temp }}/full-qualification-proof
          if-no-files-found: error
          retention-days: 30
'''
new=header+''.join(trans)+extra
y=yaml.load(new,Loader=yaml.BaseLoader);ns=y['jobs']['full-nonpublishing-qualification']['steps']
assert len(ns)==len(steps)+3,(len(ns),len(steps))
assert y['permissions']=={'contents':'read','actions':'read'}
assert y['on']=={'push':{'branches':['dot/test-visible-seed-own-water-r292'],'paths':['.github/workflows/visible-seed-own-water-r292.yml']}}
assert 'git -C "$out" push'not in new and 'workflow_dispatch:'not in new and 'git ls-remote'not in new
verify=[]
for os,ps in zip(steps[1:-1],ns[2:2+len(steps)-2]):
 e=dict(os)
 if 'run'in e:
  orig=e['run'];body=ps['run'];assert body.startswith('export GITHUB_SHA="$SAND_QUALIFICATION_SOURCE"\n')
  assert body.split('\n',1)[1].rstrip('\n')==orig.rstrip('\n'),os.get('name')
  e['run']=body
 if e.get('uses')=='actions/cache@v4':e['uses']='actions/cache/restore@v4'
 if e.get('uses')=='actions/upload-artifact@v4':
  e['id']='life-proof';e['with']=dict(e['with'],name='life-reference-preflight-${{ env.SAND_QUALIFICATION_SOURCE }}')
 assert e==ps
 verify.append(dict(step=os.get('name')or os.get('uses'),originalBodySHA256=H(os['run'].encode())if 'run'in os else None,exactBodyAfterSourceExport='run'in os))
assert len(verify)==len(steps)-2
assert not any('publish static build branch'==s.get('name','').lower() for s in ns)
P(sys.argv[3]).write_text(new)
audit=dict(scope='read-only detached full qualification proposal, no actual run or deployment; every prior original gate and new integrity gate preserved; only write-capable publisher omitted',officialSource=S,officialTree=T,soleParent=PARENT,officialWorkflowBlob=WF,originalSteps=len(steps),mirrorSteps=len(ns),preservedPrepublishNonCheckoutSteps=len(verify),preservedExactRunBodies=sum(r['exactBodyAfterSourceExport']for r in verify),permissions=y['permissions'],noPublisher=True,noPersistentCheckoutCredentials=True,noRunStarted=True,workflowGit=J(new.encode()),workflowSHA256=H(new.encode()),workflowBytes=len(new.encode()),preservation=verify)
P(sys.argv[4]).write_text(json.dumps(audit,indent=2)+'\n');print(json.dumps({k:v for k,v in audit.items()if k!='preservation'},indent=2))
