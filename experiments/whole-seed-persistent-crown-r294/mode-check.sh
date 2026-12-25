#!/usr/bin/env bash
set -euo pipefail
lab=experiments/whole-seed-persistent-crown-r294
base=01f8c764a9173f761471e63532b999fafbbb6e50
ref=9860b1944930b17bf220cc165407e2491a7a7808
optional=8956b80ef63b25a28d56d2c345ff95e5d166c5b1
test "$GITHUB_REPOSITORY" = SeptYagu/sandspiel;test "$GITHUB_REF" = refs/heads/dot/test-visible-seed-own-water-r292
test "$(git rev-parse HEAD)" = "$GITHUB_SHA";test "$(git -C .mode-source rev-parse HEAD)" = "$MODE_SHA";mkdir -p proof-mode
cd .mode-source
case "$MODE" in
 old) test "$MODE_SHA" = "$base"; tree=faca855b665f7d79cede2525c017ca23e4cf1025;bot=8b03290c7771d85b931ec545c415339787b56234;toml=8f5105615df08e5f315cffdf7c9a6a62ff3fbea1;life=361297253d4f84ad3a357f67e83bb9c2f5370219;;
 reference) test "$MODE_SHA" = "$ref";tree=2ad19f6c40cfd208984272b92b94da032c935585;bot=3c88286b81ab324537f3b886ff212988b27926dd;toml=8f5105615df08e5f315cffdf7c9a6a62ff3fbea1;life=3bf94c928cb6d19f3425dded1bea6a0c9453bfa4;;
 off|on) test "$MODE_SHA" = "$optional";tree=d90d88551bb9bcb2d82befb007393e1e4b59a28e;bot=6b209108893616e51355844171ee7edfe9ac6f1d;toml=da0ffafe377948f2bf9a09a385d940e4739d2e4a;life=7db64f242ab86fe99ab4f25fad1bfa9be9e28801;;
 *)exit 2;;
esac
test "$(git rev-parse 'HEAD^{tree}')" = "$tree";test "$(git hash-object crate/src/botany.rs)" = "$bot";test "$(git hash-object crate/src/lifetime.rs)" = "$life";test "$(git hash-object crate/Cargo.toml)" = "$toml"
test "$(git hash-object crate/src/lib.rs)" = 28eb8e2a7c4b2f9fff2b55ad94d6393591e25407;test "$(git hash-object tests/engine-replay.cjs)" = ed825efeeb236c62a3f28b6da7b02abca0589347
proof="$PWD/../proof-mode";inputs="$PWD/../$lab"
flags=();if [[ "$MODE" == on ]];then flags=(--features fertile-crown-seed);fi
lock="$PWD/../experiments/visible-seed-own-water-r292/Cargo.lock"
test "$(sha256sum "$lock"|cut -d' ' -f1)" = d9da96469540b2ca4a8849c567ef226e497addfd6c091976cdddef195b525dff
cp "$lock" crate/Cargo.lock;cp crate/Cargo.lock "$proof"/
cp crate/src/{botany.rs,lifetime.rs,lib.rs} crate/Cargo.toml "$proof/"
printf '%s\n' "$GITHUB_SHA" "$MODE_SHA" "$tree" "$MODE" >"$proof/source"
rustc --version |tee "$proof/rustc.txt"|grep -Fx 'rustc 1.100.1 (20ddd0171 2026-11-25)';wasm-pack --version|tee "$proof/wasm-pack.txt"|grep -Fx 'wasm-pack 0.15.1'
export CARGO_TARGET_DIR="$RUNNER_TEMP/r294-mode-native"
cargo test --release --locked --manifest-path crate/Cargo.toml "${flags[@]}" --lib -- --show-output --test-threads=1 2>&1|tee "$proof/native-full.log"
if [[ "$MODE" == reference || "$MODE" == on ]];then
 grep -Eq '^test result: ok\.[ ]+193 passed; 0 failed;' "$proof/native-full.log"
 cargo test --release --locked --manifest-path crate/Cargo.toml "${flags[@]}" --lib botany::ripe_head_chute_tests::actual_old_crown_seed_moves_only_into_fertile_chute_and_true_new_seed_is_paid -- --exact --nocapture 2>&1|tee "$proof/native-targeted.log"
 grep -Fq 'test result: ok. 1 passed; 0 failed' "$proof/native-targeted.log"
else grep -Eq '^test result: ok\.[ ]+192 passed; 0 failed;' "$proof/native-full.log";fi
cargo test --release --locked --manifest-path crate/Cargo.toml "${flags[@]}" --lib native_replay -- --nocapture 2>&1|tee "$proof/native-replay.log"
grep '^ENGINE_PARITY ' "$proof/native-replay.log" >"$proof/native-parity.txt";test "$(wc -l <"$proof/native-parity.txt")" -eq 104
export CARGO_TARGET_DIR="$RUNNER_TEMP/r294-mode-wasm"
wasm-pack build crate --target bundler --release --out-dir "$RUNNER_TEMP/r294-mode-pkg" -- --locked "${flags[@]}" 2>&1|tee "$proof/wasm-build.log"
wasm=("$RUNNER_TEMP"/r294-mode-pkg/*_bg.wasm);test "${#wasm[@]}" -eq 1;cp "${wasm[0]}" "$proof/actual.wasm"
if [[ "$MODE" == old || "$MODE" == off ]];then
 node tests/engine-replay.cjs --native "$proof/native-replay.log"|tee "$proof/default-native-review.log"
 node tests/engine-replay.cjs "$proof/actual.wasm" "$proof/native-replay.log"|tee "$proof/default-wasm-replay.log"
 grep -Fq 'Reviewed native checkpoints match' "$proof/default-native-review.log"
fi
if [[ "$MODE" == on ]];then
 export CARGO_TARGET_DIR="$RUNNER_TEMP/r294-combo-native"
 cargo test --release --locked --manifest-path crate/Cargo.toml --features fertile-crown-seed,carried-visible-seed --lib botany:: -- --test-threads=1 2>&1|tee "$proof/combined-native.log"
 grep -q 'test result: ok\.' "$proof/combined-native.log"
fi
node "$inputs/wasm-fixture.cjs" "$proof/actual.wasm" "$MODE" "$proof/wasm-fixture.json" |tee "$proof/wasm-fixture.log"
