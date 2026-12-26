#!/usr/bin/env bash
set -euo pipefail
lab=.r350b-proof/experiments/optional-paid-low-plant-r350b
oldlab=.r350b-proof/experiments/optional-paid-low-plant-r350
src=99a89591abff3ac1be2bc0d9f93d0f35f8014de1
base=c3acf67369603c4abfb54e052d22bd24e3967276
tree=e8352f394529117145558b22cdf349ff52ae7714
mkdir -p proof
test "$GITHUB_REPOSITORY" = SeptYagu/sandspiel;test "$GITHUB_REF" = refs/heads/dot/test-visible-seed-own-water-r292
test "$(git rev-parse HEAD)" = "$src";test "$(git rev-parse HEAD^)" = "$base";test "$(git rev-parse 'HEAD^{tree}')" = "$tree";test "$(git -C .r350b-proof rev-parse HEAD)" = "$GITHUB_SHA"
test "$(git hash-object crate/Cargo.toml)" = a108432090c6f0e86616a882eb563db1681c91e4;test "$(git hash-object crate/src/fauna.rs)" = 18403bbb9c166c83b14ac5be7f275f2115ee8b54
printf '%s\n' crate/Cargo.toml crate/src/fauna.rs |diff - <(git diff --name-only HEAD^ HEAD|LC_ALL=C sort)
test "$(git hash-object .github/workflows/uz801-release.yml)" = 26267c49aa72e5fab9d9df69f7fe6de040e46ea1
printf '%s\n' "$GITHUB_SHA" "$src" "$tree" "$base" >proof/source
(cd parent-lock && sha256sum --strict --check evidence.sha256)
(cd prior-off-proof && sha256sum --strict --check evidence.sha256)
test "$(sha256sum prior-off-proof/evidence.sha256|cut -d' ' -f1)" = 68b3877c13c3a75a36340ada2bbb0d7ed327e49d3f33f15701c8c3df2cb00a7a
test "$(sed -n '2p' prior-off-proof/source)" = "$base"
test "$(head -1 parent-lock/source)" = 42d0b8b7a08820b9db720222b2ada7b614c1cb9a
test "$(sha256sum parent-lock/evidence.sha256|cut -d' ' -f1)" = 6172780ea48291f70ffd919bd40e6b67b693cf6741d78ed0b32c00901030417c
python3 - <<'PY'
from pathlib import Path
import json,hashlib,os
d=Path('parent-lock');s=json.loads((d/'summary.json').read_text());assert s['actualCurrentParentSource']=='c3acf67369603c4abfb54e052d22bd24e3967276' and s['actualResearchWorkflowHead']=='42d0b8b7a08820b9db720222b2ada7b614c1cb9a' and s['actualActualCurrentPublishedParentWasmByteIdentical'] and s['actualNormalizedOnlyOnePreciseRegistryPackageVersionAndChecksumWithReferences'];assert s['actualNewLockSHA']==hashlib.sha256((d/'Cargo.lock').read_bytes()).hexdigest() and s['actualCurrentOriginalPublicWasmSHA256']=='88a5f484c56f0f4b0daf7f27f002dc48373e080fdce285d6de6ac12aa3df03ba'
assert (d/'previous-Cargo.lock').read_bytes()==Path('prior-off-proof/Cargo.lock').read_bytes()
PY
test "$(sed -n '2p' parent-lock/source)" = "$base";test "$(sha256sum parent-lock/off.wasm|cut -d' ' -f1)" = 88a5f484c56f0f4b0daf7f27f002dc48373e080fdce285d6de6ac12aa3df03ba
test "$(sha256sum parent-lock/previous-Cargo.lock|cut -d' ' -f1)" = d2cf484ca87533db4a73fecd7e5991ee47d6d299df2b7cc1cd541eca33ad4adf
cp parent-lock/Cargo.lock crate/Cargo.lock;cp crate/Cargo.lock crate/Cargo.toml crate/src/fauna.rs proof/;git show HEAD^:crate/src/fauna.rs >proof/base-fauna.rs;git show HEAD^:crate/Cargo.toml >proof/base-Cargo.toml
rustc --version >proof/rustc.txt;cmp proof/rustc.txt parent-lock/rustc.txt
wasm-pack --version >proof/wasm-pack.txt;cmp proof/wasm-pack.txt parent-lock/wasm-pack.txt
python3 - <<'PY'
import tomllib
x=tomllib.load(open('proof/base-Cargo.toml','rb'));y=tomllib.load(open('proof/Cargo.toml','rb'));a=y['features'];n='mite-paid-low-plant-graze';assert a[n]==[] and n not in a['default'] and {k:v for k,v in a.items()if k!=n}==x['features']
PY
# Original failed mode job compiled default WASM but lost it due stale r343 output glob.
(cd failed-mode && sha256sum --strict --check evidence.sha256)
test "$(sha256sum failed-mode/evidence.sha256|cut -d' ' -f1)" = 0c6e9d27dc5779caad5607273ff17c6df764c261e85bdbeac7dc0f2240a34e45
test "$(head -1 failed-mode/source)" = 42d0b8b7a08820b9db720222b2ada7b614c1cb9a
test "$(sed -n '2p' failed-mode/source)" = "$src"
test ! -f failed-mode/off.wasm;test ! -f failed-mode/off-native-full.log
grep -Fq '/r350-off' failed-mode/off-wasm-build.log;grep -Fq 'Your wasm pkg is ready' failed-mode/off-wasm-build.log
cp failed-mode/source proof/original-failed-mode-source;cp failed-mode/evidence.sha256 proof/original-failed-mode-evidence.sha256;cp failed-mode/off-wasm-build.log proof/original-failed-mode-off-wasm-build.log
# Reuse the independently successful exact same-source OFF final build/native
# proof; no default build, native suite or browser rerun. Only missing target
# witnesses and actual ON qualification execute here.
(cd candidate-off-proof && sha256sum --strict --check evidence.sha256)
test "$(sha256sum candidate-off-proof/evidence.sha256|cut -d' ' -f1)" = 19a24b369333b5b4c2d6b055fb6113eadaebc5e5a24df79319234c4773d382fa
test "$(head -1 candidate-off-proof/source)" = 42d0b8b7a08820b9db720222b2ada7b614c1cb9a
test "$(sed -n '2p' candidate-off-proof/source)" = "$src"
test "$(sed -n '3p' candidate-off-proof/source)" = "$tree"
cmp candidate-off-proof/Cargo.lock proof/Cargo.lock;cmp candidate-off-proof/rustc.txt proof/rustc.txt;cmp candidate-off-proof/wasm-pack.txt proof/wasm-pack.txt
python3 - <<'PY'
from pathlib import Path
import json,hashlib,shutil
A=Path('candidate-off-proof');B=Path('candidate-off-dist');d=json.loads((A/'exact-final-proof.json').read_text());assert d['actualExactFinalSource']=='99a89591abff3ac1be2bc0d9f93d0f35f8014de1'and d['actualAllOriginalNonPublicationStepsSucceededBeforeProof'] and d['actualOriginalSameNativeTests']==200 and d['actualExactFinal280PhysicalStates']==280 and d['actualIdenticalExactFinalIndividualBirthLifeDeathMaterialRows']==6855
m={k.removeprefix('./'):v for v,k in(l.split('  ',1)for l in(A/'actual-dist.sha256').read_text().splitlines())};assert m=={p.relative_to(B).as_posix():hashlib.sha256(p.read_bytes()).hexdigest()for p in B.rglob('*')if p.is_file()}
assert (B/'build-commit.txt').read_text().strip()=='99a89591abff3ac1be2bc0d9f93d0f35f8014de1'
w=[k for k in m if k.endswith('.module.wasm')];assert len(w)==1 and m[w[0]]==d['actualExactFinalDefaultWasmDiagnosticOnly']['newWasmSHA']
shutil.copyfile(B/w[0],Path('proof/off.wasm'));shutil.copyfile(A/'native-ecology.log',Path('proof/off-native-full.log'))
shutil.copyfile(A/'source',Path('proof/original-successful-off-source'));shutil.copyfile(A/'evidence.sha256',Path('proof/original-successful-off-evidence.sha256'));shutil.copyfile(A/'exact-final-proof.json',Path('proof/original-successful-off-exact-final-proof.json'))
Path('proof/off-native-full-exit.txt').write_text('0\n')
PY
grep '^ENGINE_PARITY ' proof/off-native-full.log >proof/off-native-parity.txt
node .r350b-proof/experiments/optional-paid-fungal-r325/on-parity.cjs proof/off.wasm proof/off-native-parity.txt >proof/off-actual-wasm-parity.json 2>proof/off-actual-wasm-parity.err
printf '0\n' >proof/off-cross-engine-exit.txt
# Correct actual output directory and run only missing ON mode.
wasm-pack build ./crate --target bundler --release --out-dir "$RUNNER_TEMP/r350b-small" -- --features mite-paid-low-plant-graze >proof/small-wasm-build.log 2>&1
shopt -s nullglob;w=("$RUNNER_TEMP"/r350b-small/*_bg.wasm);test "${#w[@]}" = 1;cp "${w[0]}" proof/small.wasm
cmp crate/Cargo.lock proof/Cargo.lock;test -z "$(git diff --name-only)"
set +e;cargo test --release --locked --manifest-path crate/Cargo.toml --lib --features mite-paid-low-plant-graze -- --show-output --test-threads=1 >proof/small-native-full.log 2>&1;code=$?;set -e
printf '%s\n' "$code" >proof/small-native-full-exit.txt
grep '^ENGINE_PARITY ' proof/small-native-full.log >proof/small-native-parity.txt || :
set +e;node .r350b-proof/experiments/optional-paid-fungal-r325/on-parity.cjs proof/small.wasm proof/small-native-parity.txt >proof/small-actual-wasm-parity.json 2>proof/small-actual-wasm-parity.err;code=$?;set -e
printf '%s\n' "$code" >proof/small-cross-engine-exit.txt
cat "$oldlab/native-engine-witness.rs" >>crate/src/fauna.rs;git diff -- crate/src/fauna.rs >proof/native-test-only-append.diff
for mode in off small;do
 features=();if [[ "$mode" = small ]];then features=(--features mite-paid-low-plant-graze);fi
 cargo test --release --locked --manifest-path crate/Cargo.toml --lib "${features[@]}" fauna::r350_paid_low_plant_exact_two_mode_real_engine -- --exact --nocapture >"proof/$mode-native-engine.log" 2>&1 || { tail -150 "proof/$mode-native-engine.log";exit 1; }
 grep -Fq 'test result: ok. 1 passed; 0 failed' "proof/$mode-native-engine.log"
done
git restore crate/src/fauna.rs;test -z "$(git diff --name-only)";cmp crate/Cargo.lock proof/Cargo.lock
node "$oldlab/actual-wasm-boundaries.cjs" proof/off.wasm proof/small.wasm proof/off-native-engine.log proof/small-native-engine.log >proof/actual-wasm-boundaries.json
python3 "$oldlab/default-mode-proof.py"
