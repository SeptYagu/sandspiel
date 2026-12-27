#!/usr/bin/env bash
set -euo pipefail
lab=.r392-mode-proof/experiments/optional-mild-sheltered-brood-r392
src=b72407973f07b6cbf9f27c7c98d2657ae0729b01
tree=97eb4c1a6122f6d29b3f6d3ec4472ee50c5881e9
mkdir -p proof
test "$GITHUB_REPOSITORY" = SeptYagu/sandspiel;test "$GITHUB_REF" = refs/heads/dot/test-visible-seed-own-water-r292
test "$(git rev-parse HEAD)" = "$src";test "$(git rev-parse 'HEAD^{tree}')" = "$tree";test "$(git rev-parse HEAD^)" = 856939f53c9e388851dd743586259f86b1d3da93
test "$(git -C .r392-mode-proof rev-parse HEAD)" = "$GITHUB_SHA";test -z "$(git diff --name-only)"
printf '%s\n' crate/Cargo.toml crate/src/fauna.rs|diff - <(git diff --name-only HEAD^ HEAD|LC_ALL=C sort)
test "$(git hash-object crate/Cargo.toml)" = a599530be8c133981bc3474c5673be41f62eb294;test "$(git hash-object crate/src/fauna.rs)" = 461730a378d20e69e0d78ab6e48170a1bc6fcd61
test "$(git hash-object .github/workflows/uz801-release.yml)" = 26267c49aa72e5fab9d9df69f7fe6de040e46ea1
printf '%s\n' "$GITHUB_SHA" "$src" "$tree" "$(git rev-parse HEAD^)" >proof/source
(cd prior-proof && sha256sum --strict --check evidence.sha256)
test "$(sha256sum prior-proof/evidence.sha256|cut -d' ' -f1)" = 93ba724b294c4acbecd338e9d2264e045118ffb8566ed5f8f865e9699284d956
test "$(sed -n '2p' prior-proof/source)" = 856939f53c9e388851dd743586259f86b1d3da93
test "$(sha256sum prior-proof/Cargo.lock|cut -d' ' -f1)" = a70fee1f7582c1e1be6b099a11bc65d85bbaedac690da15b8034f067a23befdd
cp prior-proof/Cargo.lock crate/Cargo.lock;cp crate/Cargo.lock proof/Cargo.lock
rustc --version >proof/rustc.txt;wasm-pack --version >proof/wasm-pack.txt
cmp proof/rustc.txt prior-proof/rustc.txt;cmp proof/wasm-pack.txt prior-proof/wasm-pack.txt
cp crate/Cargo.toml crate/src/fauna.rs proof/;git show HEAD^:crate/src/fauna.rs >proof/base-fauna.rs;git show HEAD^:crate/Cargo.toml >proof/base-Cargo.toml
for mode in off on;do
 args=();if [ "$mode" = on ];then args=(--features mite-mild-sheltered-paid-brood);fi
 GITHUB_SHA="$src" R392_NATIVE_RECEIPT="$PWD/proof/$mode-direct.json" cargo test --locked --manifest-path crate/Cargo.toml --lib "${args[@]}" r392_actual_optional_mild_sheltered_paid_brood_boundary -- --nocapture >"proof/$mode-direct.log" 2>&1 || { cat "proof/$mode-direct.log";exit 1; }
 # Real native full-tick state and actual already-built matching WASM
 GITHUB_SHA="$src" cargo test --locked --manifest-path crate/Cargo.toml --lib "${args[@]}" r392_actual_mild_sheltered_full_engine_native_witness -- --nocapture >"proof/$mode-engine.log" 2>&1 || { tail -50 "proof/$mode-engine.log";exit 1; }
 if [ "$mode" = on ];then
  GITHUB_SHA="$src" wasm-pack build ./crate --target bundler --release --out-dir "$RUNNER_TEMP/r392-$mode-pkg" -- --features mite-mild-sheltered-paid-brood >"proof/$mode-wasm-build.log" 2>&1
 else
  GITHUB_SHA="$src" wasm-pack build ./crate --target bundler --release --out-dir "$RUNNER_TEMP/r392-$mode-pkg" >"proof/$mode-wasm-build.log" 2>&1
 fi
 shopt -s nullglob;w=("$RUNNER_TEMP"/r392-"$mode"-pkg/*_bg.wasm);test "${#w[@]}" = 1;cp "${w[0]}" "proof/$mode.wasm"
done
python3 "$lab/direct-proof.py" proof
node "$lab/full-engine.cjs" proof/off.wasm proof/on.wasm proof/off-engine.log proof/on-engine.log >proof/cross-engine.json
# The full original native ON suite is separately observable; retain genuine
# partial mode proof even when an older expectation or regression fails.
set +e
GITHUB_SHA="$src" cargo test --locked --manifest-path crate/Cargo.toml --lib --features mite-mild-sheltered-paid-brood -- --show-output >proof/on-native-full.log 2>&1
nativecode=$?;printf '%s\n' "$nativecode" >proof/on-native-full-exit.txt
node tests/engine-replay.cjs proof/on.wasm proof/on-native-full.log >proof/on-native-wasm-parity.log 2>&1
paritycode=$?;printf '%s\n' "$paritycode" >proof/on-native-wasm-exit.txt
node tests/forest-parity.cjs proof/on.wasm proof/on-native-full.log >proof/on-forest-parity.log 2>&1
forestcode=$?;printf '%s\n' "$forestcode" >proof/on-forest-exit.txt
set -e
cmp crate/Cargo.lock proof/Cargo.lock;test -z "$(git diff --name-only)"
test "$nativecode" = 0 && test "$paritycode" = 0 && test "$forestcode" = 0
