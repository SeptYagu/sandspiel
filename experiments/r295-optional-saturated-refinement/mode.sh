#!/usr/bin/env bash
set -euo pipefail
lab=experiments/r295-optional-saturated-refinement
source=82b170359b06913163294f7b6c2c92345f01be41
tree=6e8e3588749480c4686ba99f6516722fb73e7f85
parent=8956b80ef63b25a28d56d2c345ff95e5d166c5b1
test "$GITHUB_REPOSITORY" = SeptYagu/sandspiel;test "$GITHUB_REF" = refs/heads/dot/test-visible-seed-own-water-r292
test "$(git rev-parse HEAD)" = "$GITHUB_SHA";test "$(git -C .mode-source rev-parse HEAD)" = "$source"
base="$PWD";mkdir -p proof-mode;proof="$PWD/proof-mode";inputs="$PWD/$lab";lock="$PWD/experiments/visible-seed-own-water-r292/Cargo.lock"
cd .mode-source
test "$(git rev-parse 'HEAD^{tree}')" = "$tree";test "$(git rev-parse HEAD^)" = "$parent"
test "$(git hash-object crate/Cargo.toml)" = 4ed6183eec1e2e27b3f382e0051703e497746405
test "$(git hash-object crate/src/botany.rs)" = c186ccba83cc5c5b11259d13bbaed345db3924ef
test "$(git hash-object crate/src/lifetime.rs)" = 7db64f242ab86fe99ab4f25fad1bfa9be9e28801
test "$(git hash-object crate/src/lib.rs)" = 28eb8e2a7c4b2f9fff2b55ad94d6393591e25407
test "$(git hash-object tests/engine-replay.cjs)" = ed825efeeb236c62a3f28b6da7b02abca0589347
test "$(sha256sum "$lock"|cut -d' ' -f1)" = d9da96469540b2ca4a8849c567ef226e497addfd6c091976cdddef195b525dff
cp "$lock" crate/Cargo.lock;cp crate/Cargo.lock "$proof"/
cp crate/src/{botany.rs,lifetime.rs,lib.rs} crate/Cargo.toml "$proof"/
printf '%s\n' "$GITHUB_SHA" "$source" "$tree" "$parent" "$MODE" >"$proof/source"
rustc --version | tee "$proof/rustc.txt"|grep -Fx 'rustc 1.100.1 (20ddd0171 2026-11-25)';wasm-pack --version|tee "$proof/wasm-pack.txt"|grep -Fx 'wasm-pack 0.15.1'
flags=();case "$MODE" in off) ;;broad)flags=(--features fertile-crown-seed);;refined)flags=(--features fertile-crown-seed-saturated-wait);;*)exit 2;;esac
export CARGO_TARGET_DIR="$RUNNER_TEMP/r298-mode-native"
cargo test --release --locked --manifest-path crate/Cargo.toml "${flags[@]}" --lib -- --show-output --test-threads=1 2>&1|tee "$proof/native-full.log"
if [[ "$MODE" != off ]];then
 grep -Eq '^test result: ok\.[ ]+193 passed; 0 failed;' "$proof/native-full.log"
 cargo test --release --locked --manifest-path crate/Cargo.toml "${flags[@]}" --lib botany::ripe_head_chute_tests::actual_old_crown_seed_moves_only_into_fertile_chute_and_true_new_seed_is_paid -- --exact --nocapture 2>&1|tee "$proof/native-targeted.log"
 grep -Fq 'test result: ok. 1 passed; 0 failed' "$proof/native-targeted.log"
else grep -Eq '^test result: ok\.[ ]+192 passed; 0 failed;' "$proof/native-full.log";fi
cargo test --release --locked --manifest-path crate/Cargo.toml "${flags[@]}" --lib native_replay -- --nocapture 2>&1|tee "$proof/native-replay.log"
grep '^ENGINE_PARITY ' "$proof/native-replay.log" >"$proof/native-parity.txt";test "$(wc -l <"$proof/native-parity.txt")" -eq 104
export CARGO_TARGET_DIR="$RUNNER_TEMP/r298-mode-wasm"
wasm-pack build crate --target bundler --release --out-dir "$RUNNER_TEMP/r298-mode-pkg" -- --locked "${flags[@]}" 2>&1|tee "$proof/wasm-build.log"
wasm=("$RUNNER_TEMP"/r298-mode-pkg/*_bg.wasm);test "${#wasm[@]}" -eq 1;cp "${wasm[0]}" "$proof/actual.wasm"
node tests/engine-replay.cjs --native "$proof/native-replay.log"|tee "$proof/default-native-review.log"
node tests/engine-replay.cjs "$proof/actual.wasm" "$proof/native-replay.log"|tee "$proof/native-wasm-replay.log"
grep -Fq 'Reviewed native checkpoints match' "$proof/default-native-review.log"
if [[ "$MODE" == refined ]];then
 export CARGO_TARGET_DIR="$RUNNER_TEMP/r298-combo-native"
 cargo test --release --locked --manifest-path crate/Cargo.toml --features fertile-crown-seed-saturated-wait,carried-visible-seed --lib botany:: -- --test-threads=1 2>&1|tee "$proof/combined-native.log"
 grep -q 'test result: ok\.' "$proof/combined-native.log"
fi
node "$inputs/fixture.cjs" "$proof/actual.wasm" "$MODE" "$proof/wasm-fixture.json" | tee "$proof/wasm-fixture.log"
