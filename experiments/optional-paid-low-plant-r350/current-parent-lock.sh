#!/usr/bin/env bash
set -euo pipefail
src=c3acf67369603c4abfb54e052d22bd24e3967276
tree=0c09086ff6073b7e1f548eaa5e4ef2ae47553f04
mkdir -p proof
test "$GITHUB_REPOSITORY" = SeptYagu/sandspiel;test "$GITHUB_REF" = refs/heads/dot/test-visible-seed-own-water-r292
test "$(git rev-parse HEAD)" = "$src";test "$(git rev-parse 'HEAD^{tree}')" = "$tree";test "$(git -C .r350-proof rev-parse HEAD)" = "$GITHUB_SHA";test -z "$(git diff --name-only)"
test "$(git hash-object crate/Cargo.toml)" = 5e149add6260453fd32104b26dd1437e37f78747
test "$(git hash-object crate/src/fauna.rs)" = d13e7d8078859eac2804f894518addbc3cc45b41
test "$(git hash-object crate/src/botany.rs)" = dcb6b94f1a0b639a3a719de506d20c758f69fdd1
test "$(git hash-object .github/workflows/uz801-release.yml)" = 26267c49aa72e5fab9d9df69f7fe6de040e46ea1
printf '%s\n' "$GITHUB_SHA" "$src" "$tree" >proof/source
(cd sealed && sha256sum --strict --check evidence.sha256)
test "$(sha256sum sealed/evidence.sha256|cut -d' ' -f1)" = b6404ed61541b32ad4d08a475e73c239ffbd186008ef73bffb3d389eb4efc943
test "$(sed -n '2p' sealed/source)" = "$src"
test "$(sha256sum sealed/Cargo.lock|cut -d' ' -f1)" = d2cf484ca87533db4a73fecd7e5991ee47d6d299df2b7cc1cd541eca33ad4adf
test "$(sha256sum sealed/off.wasm|cut -d' ' -f1)" = 4f596f976b7635aee70bfae89ba1c5c387de90b910536bc0cb3bc47239826c5e
rustc --version >proof/rustc.txt;cmp proof/rustc.txt sealed/rustc.txt
wasm-pack --version >proof/wasm-pack.txt;cmp proof/wasm-pack.txt sealed/wasm-pack.txt
cp sealed/Cargo.lock proof/previous-Cargo.lock;cp sealed/Cargo.lock crate/Cargo.lock
cargo update --manifest-path crate/Cargo.toml -p proc-macro2@1.0.108 --precise 1.0.109 >proof/actual-precise-update.log 2>&1
cp crate/Cargo.lock proof/Cargo.lock
python3 - <<'PY'
from pathlib import Path
import tomllib,hashlib,json,copy
a=tomllib.loads(Path('proof/previous-Cargo.lock').read_text());b=tomllib.loads(Path('proof/Cargo.lock').read_text());expected=copy.deepcopy(a)
q=[v for v in expected['package']if v['name']=='proc-macro2'and v['version']=='1.0.108'];current=[v for v in b['package']if v['name']=='proc-macro2'and v['version']=='1.0.109'];assert len(q)==len(current)==1
oldsum=q[0]['checksum'];newsum=current[0]['checksum'];assert oldsum!=newsum and len(newsum)==64
q[0]['version']='1.0.109';q[0]['checksum']=newsum;references=[]
for v in expected['package']:
 if 'proc-macro2 1.0.108'in v.get('dependencies',[]):
  v['dependencies']=[x.replace('proc-macro2 1.0.108','proc-macro2 1.0.109')for x in v['dependencies']];references.append([v['name'],v['version']])
assert expected==b,(set((v['name'],v['version'])for v in expected['package'])^set((v['name'],v['version'])for v in b['package']))
assert len(references)==6
r={'actualOldLockSHA':hashlib.sha256(Path('proof/previous-Cargo.lock').read_bytes()).hexdigest(),'actualNewLockSHA':hashlib.sha256(Path('proof/Cargo.lock').read_bytes()).hexdigest(),'actualNormalizedOnlyOnePreciseRegistryPackageVersionAndChecksumWithReferences':True,'actualPackage':'proc-macro2','actualPreviousVersion':'1.0.108','actualUpdatedVersion':'1.0.109','actualOldChecksum':oldsum,'actualNewChecksum':newsum,'actualChangedDependencyReferences':references}
Path('proof/actual-precise-lock.json').write_text(json.dumps(r,indent=2,sort_keys=True)+'\n')
PY
wasm-pack build ./crate --target bundler --release --out-dir "$RUNNER_TEMP/r350-parent" >proof/actual-parent-wasm-build.log 2>&1
shopt -s nullglob
w=("$RUNNER_TEMP"/r350-parent/*_bg.wasm);test "${#w[@]}" = 1
cp "${w[0]}" proof/off.wasm
test "$(sha256sum proof/off.wasm|cut -d' ' -f1)" = 88a5f484c56f0f4b0daf7f27f002dc48373e080fdce285d6de6ac12aa3df03ba
cmp crate/Cargo.lock proof/Cargo.lock;test -z "$(git diff --name-only)"
python3 - <<'PY'
from pathlib import Path
import hashlib,json,os
q=json.loads(Path('proof/actual-precise-lock.json').read_text());q.update(actualCurrentParentSource='c3acf67369603c4abfb54e052d22bd24e3967276',actualResearchWorkflowHead=os.environ['GITHUB_SHA'],actualCurrentOriginalPublicWasmSHA256=hashlib.sha256(Path('proof/off.wasm').read_bytes()).hexdigest(),actualActualCurrentPublishedParentWasmByteIdentical=True,noClaimCompleteOfficialRunEmittedCargoLock=True,noProductionWrite=True)
Path('proof/summary.json').write_text(json.dumps(q,indent=2,sort_keys=True)+'\n')
PY
