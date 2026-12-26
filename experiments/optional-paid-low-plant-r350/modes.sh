#!/usr/bin/env bash
set -euo pipefail
lab=.r350-proof/experiments/optional-paid-low-plant-r350
src=99a89591abff3ac1be2bc0d9f93d0f35f8014de1
base=c3acf67369603c4abfb54e052d22bd24e3967276
tree=e8352f394529117145558b22cdf349ff52ae7714
mkdir -p proof
test "$GITHUB_REPOSITORY" = SeptYagu/sandspiel;test "$GITHUB_REF" = refs/heads/dot/test-visible-seed-own-water-r292
test "$(git rev-parse HEAD)" = "$src";test "$(git rev-parse HEAD^)" = "$base";test "$(git rev-parse 'HEAD^{tree}')" = "$tree";test "$(git -C .r350-proof rev-parse HEAD)" = "$GITHUB_SHA"
test "$(git hash-object crate/Cargo.toml)" = a108432090c6f0e86616a882eb563db1681c91e4;test "$(git hash-object crate/src/fauna.rs)" = 18403bbb9c166c83b14ac5be7f275f2115ee8b54
printf '%s\n' crate/Cargo.toml crate/src/fauna.rs |diff - <(git diff --name-only HEAD^ HEAD|LC_ALL=C sort)
test "$(git hash-object .github/workflows/uz801-release.yml)" = 26267c49aa72e5fab9d9df69f7fe6de040e46ea1
printf '%s\n' "$GITHUB_SHA" "$src" "$tree" "$base" >proof/source
(cd parent-lock && sha256sum --strict --check evidence.sha256)
(cd prior-off-proof && sha256sum --strict --check evidence.sha256)
test "$(sha256sum prior-off-proof/evidence.sha256|cut -d' ' -f1)" = 68b3877c13c3a75a36340ada2bbb0d7ed327e49d3f33f15701c8c3df2cb00a7a
test "$(sed -n '2p' prior-off-proof/source)" = "$base"
test "$(head -1 parent-lock/source)" = "$GITHUB_SHA"
python3 - <<'PY'
from pathlib import Path
import json,hashlib,os
d=Path('parent-lock');s=json.loads((d/'summary.json').read_text());assert s['actualCurrentParentSource']=='c3acf67369603c4abfb54e052d22bd24e3967276' and s['actualResearchWorkflowHead']==os.environ['GITHUB_SHA'] and s['actualActualCurrentPublishedParentWasmByteIdentical'] and s['actualNormalizedOnlyOnePreciseRegistryPackageVersionAndChecksumWithReferences'];assert s['actualNewLockSHA']==hashlib.sha256((d/'Cargo.lock').read_bytes()).hexdigest() and s['actualCurrentOriginalPublicWasmSHA256']=='88a5f484c56f0f4b0daf7f27f002dc48373e080fdce285d6de6ac12aa3df03ba'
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
for mode in off small;do
 features=();if [[ "$mode" = small ]];then features=(--features mite-paid-low-plant-graze);fi
 if [[ "$mode" = off ]];then wasm-pack build ./crate --target bundler --release --out-dir "$RUNNER_TEMP/r350-$mode" >"proof/$mode-wasm-build.log" 2>&1;else wasm-pack build ./crate --target bundler --release --out-dir "$RUNNER_TEMP/r350-$mode" -- "${features[@]}" >"proof/$mode-wasm-build.log" 2>&1;fi
 shopt -s nullglob;w=("$RUNNER_TEMP"/r343-"$mode"/*_bg.wasm);test "${#w[@]}" = 1;cp "${w[0]}" "proof/$mode.wasm"
 cmp crate/Cargo.lock proof/Cargo.lock;test -z "$(git diff --name-only)"
 set +e;cargo test --release --locked --manifest-path crate/Cargo.toml --lib "${features[@]}" -- --show-output --test-threads=1 >"proof/$mode-native-full.log" 2>&1;code=$?;set -e
 printf '%s\n' "$code" >"proof/$mode-native-full-exit.txt"
 grep '^ENGINE_PARITY ' "proof/$mode-native-full.log" >"proof/$mode-native-parity.txt" || :
 # Independently preserve original suite and actual cross-engine parity status.
 set +e;node .r350-proof/experiments/optional-paid-fungal-r325/on-parity.cjs "proof/$mode.wasm" "proof/$mode-native-parity.txt" >"proof/$mode-actual-wasm-parity.json" 2>"proof/$mode-actual-wasm-parity.err";code=$?;set -e
 printf '%s\n' "$code" >"proof/$mode-cross-engine-exit.txt"
done
cat "$lab/native-engine-witness.rs" >>crate/src/fauna.rs;git diff -- crate/src/fauna.rs >proof/native-test-only-append.diff
for mode in off small;do
 features=();if [[ "$mode" = small ]];then features=(--features mite-paid-low-plant-graze);fi
 cargo test --release --locked --manifest-path crate/Cargo.toml --lib "${features[@]}" fauna::r350_paid_low_plant_exact_two_mode_real_engine -- --exact --nocapture >"proof/$mode-native-engine.log" 2>&1 || { tail -100 "proof/$mode-native-engine.log";exit 1; }
 grep -Fq 'test result: ok. 1 passed; 0 failed' "proof/$mode-native-engine.log"
done
git restore crate/src/fauna.rs;test -z "$(git diff --name-only)";cmp crate/Cargo.lock proof/Cargo.lock
node "$lab/actual-wasm-boundaries.cjs" proof/off.wasm proof/small.wasm proof/off-native-engine.log proof/small-native-engine.log >proof/actual-wasm-boundaries.json
python3 "$lab/default-mode-proof.py"
