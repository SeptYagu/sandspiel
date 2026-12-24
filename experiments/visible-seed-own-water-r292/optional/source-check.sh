#!/usr/bin/env bash
set -euo pipefail
lab=experiments/visible-seed-own-water-r292
p="$lab/optional"
base=e691d9b8286973b7db7fabbdb0cdee76afe473a6
ref=59266f4e89bc3b5eee23c982adc638ab0dba74bd
mkdir -p proof-opt
case "$OPT_MODE" in old|off|reference|on) ;; *)exit 2;;esac
test "$(git rev-parse HEAD)" = "$GITHUB_SHA";test "$(git -C .opt-base rev-parse HEAD)" = "$base";test "$(git -C .opt-ref rev-parse HEAD)" = "$ref"
test "$(git hash-object .opt-base/crate/src/botany.rs)" = 57f57f82a8405bdc81485942d1718a8d19e8733a
test "$(git hash-object .opt-base/crate/src/lib.rs)" = 28eb8e2a7c4b2f9fff2b55ad94d6393591e25407
test "$(git hash-object .opt-base/crate/Cargo.toml)" = 4bfda35c274d3db48be9f62e002091c1bea04746
test "$(git hash-object .opt-ref/crate/src/botany.rs)" = 28b7bd130329ad99f10dc5aa403519248b0eabf6
test "$(git hash-object "$p/botany.rs")" = 8b03290c7771d85b931ec545c415339787b56234
test "$(git hash-object "$p/Cargo.toml")" = 8f5105615df08e5f315cffdf7c9a6a62ff3fbea1
test "$(git hash-object .opt-base/tests/engine-replay.cjs)" = ed825efeeb236c62a3f28b6da7b02abca0589347
work="$RUNNER_TEMP/opt-r292-crate";mkdir "$work";cp -a .opt-base/crate/. "$work/"
flags=()
case "$OPT_MODE" in
 old) ;;
 reference) cp .opt-ref/crate/src/botany.rs "$work/src/botany.rs";;
 off|on) cp "$p/botany.rs" "$work/src/botany.rs";cp "$p/Cargo.toml" "$work/Cargo.toml";if [ "$OPT_MODE" = on ];then flags=(--features carried-visible-seed);fi;;
esac
test "$(sha256sum "$lab/Cargo.lock" | cut -d' ' -f1)" = d9da96469540b2ca4a8849c567ef226e497addfd6c091976cdddef195b525dff
cp "$lab/Cargo.lock" "$work/Cargo.lock";cp "$work/Cargo.lock" proof-opt/Cargo.lock
cp "$work/src/botany.rs" proof-opt/botany.rs;cp "$work/src/lib.rs" proof-opt/lib.rs;cp "$work/Cargo.toml" proof-opt/Cargo.toml
printf '%s\n' "$GITHUB_SHA" "$base" "$ref" "$OPT_MODE" >proof-opt/source
rustc --version >proof-opt/rustc.txt;grep -Fx 'rustc 1.100.1 (20ddd0171 2026-11-25)' proof-opt/rustc.txt
wasm-pack --version | tee proof-opt/wasm-pack.txt | grep -Fx 'wasm-pack 0.15.1'
export CARGO_TARGET_DIR="$RUNNER_TEMP/opt-r292-native"
cargo test --release --locked --manifest-path "$work/Cargo.toml" "${flags[@]}" --lib -- --show-output 2>&1 | tee proof-opt/native-full.log
grep -E '^test result: ok\.[ ]+[0-9]+ passed; 0 failed;' proof-opt/native-full.log
if [ "$OPT_MODE" = reference ]||[ "$OPT_MODE" = on ];then
 cargo test --release --locked --manifest-path "$work/Cargo.toml" "${flags[@]}" --lib botany::visible_own_water_tests::actual_visible_own_water_seed_pays_real_dry_soil_mineral_only -- --exact --nocapture 2>&1 | tee proof-opt/native-targeted.log
 grep -q 'test result: ok. 1 passed; 0 failed' proof-opt/native-targeted.log
fi
cargo test --release --locked --manifest-path "$work/Cargo.toml" "${flags[@]}" --lib native_replay -- --nocapture 2>&1 | tee proof-opt/native-replay.log
grep '^ENGINE_PARITY ' proof-opt/native-replay.log >proof-opt/native-parity.txt;test "$(wc -l <proof-opt/native-parity.txt)" -eq 104
export CARGO_TARGET_DIR="$RUNNER_TEMP/opt-r292-wasm"
wasm-pack build "$work" --target bundler --release --out-dir "$RUNNER_TEMP/opt-r292-pkg" -- --locked "${flags[@]}" 2>&1 | tee proof-opt/wasm-build.log
wasm=("$RUNNER_TEMP/opt-r292-pkg/"*_bg.wasm);test "${#wasm[@]}" -eq 1;cp "${wasm[0]}" proof-opt/actual.wasm
node "$p/wasm-fixture.cjs" proof-opt/actual.wasm "$OPT_MODE" proof-opt/actual-wasm-fixture.json | tee proof-opt/wasm-fixture.log
if [ "$OPT_MODE" = old ]||[ "$OPT_MODE" = off ];then
 node .opt-base/tests/engine-replay.cjs --native proof-opt/native-replay.log | tee proof-opt/default-native-review.log
 node .opt-base/tests/engine-replay.cjs proof-opt/actual.wasm proof-opt/native-replay.log | tee proof-opt/default-wasm-replay.log
 grep -q 'Reviewed native checkpoints match' proof-opt/default-native-review.log
fi
