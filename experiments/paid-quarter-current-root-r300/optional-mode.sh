#!/usr/bin/env bash
set -euo pipefail
lab=experiments/paid-quarter-current-root-r300
source=16654dfd8c15b3325cb6ade18f3d31e8762a1f9e
tree=dc860cd6e35aa64733730fbd814d9958dc8fff9b
parent=82b170359b06913163294f7b6c2c92345f01be41
test "$GITHUB_REPOSITORY" = SeptYagu/sandspiel;test "$GITHUB_REF" = refs/heads/dot/test-visible-seed-own-water-r292
test "$(git rev-parse HEAD)" = "$GITHUB_SHA";test "$(git -C .mode-source rev-parse HEAD)" = "$source"
base="$PWD";mkdir -p proof-mode;proof="$PWD/proof-mode";inputs="$PWD/$lab";lock="$PWD/experiments/visible-seed-own-water-r292/Cargo.lock"
cd .mode-source
test "$(git rev-parse 'HEAD^{tree}')" = "$tree";test "$(git rev-parse HEAD^)" = "$parent"
test "$(git hash-object crate/Cargo.toml)" = 3eba871abbed5aa1757fb943b7012fb871c1173b
test "$(git hash-object crate/src/botany.rs)" = f3218fb52fbea793df311800dd8f8703d20c2d26
test "$(git hash-object crate/src/lifetime.rs)" = 7db64f242ab86fe99ab4f25fad1bfa9be9e28801
test "$(git hash-object crate/src/lib.rs)" = 28eb8e2a7c4b2f9fff2b55ad94d6393591e25407
test "$(git hash-object tests/engine-replay.cjs)" = ed825efeeb236c62a3f28b6da7b02abca0589347
test "$(sha256sum "$lock"|cut -d' ' -f1)" = d9da96469540b2ca4a8849c567ef226e497addfd6c091976cdddef195b525dff
cp "$lock" crate/Cargo.lock;cp crate/Cargo.lock "$proof"/
cp crate/src/{botany.rs,lifetime.rs,lib.rs} crate/Cargo.toml "$proof"/
printf '%s\n' "$GITHUB_SHA" "$source" "$tree" "$parent" "$MODE" >"$proof/source"
rustc --version | tee "$proof/rustc.txt"|grep -Fx 'rustc 1.100.1 (20ddd0171 2026-11-25)';wasm-pack --version|tee "$proof/wasm-pack.txt"|grep -Fx 'wasm-pack 0.15.1'
flags=();case "$MODE" in off) ;;on)flags=(--features firm-visible-root-seat-hydrated);;*)exit 2;;esac
export CARGO_TARGET_DIR="$RUNNER_TEMP/r300-mode-native"
cargo test --release --locked --manifest-path crate/Cargo.toml "${flags[@]}" --lib -- --show-output --test-threads=1 2>&1|tee "$proof/native-full.log"
if [[ "$MODE" == on ]];then
 grep -Eq '^test result: ok\.[ ]+194 passed; 0 failed;' "$proof/native-full.log"
 cargo test --release --locked --manifest-path crate/Cargo.toml "${flags[@]}" --lib botany::spent_litter_seat_tests::spent_litter_seat_declines_existing_sparse_bed_claims -- --exact --nocapture 2>&1|tee "$proof/native-claims.log"
 grep -Fq 'test result: ok. 1 passed; 0 failed' "$proof/native-claims.log"
else grep -Eq '^test result: ok\.[ ]+193 passed; 0 failed;' "$proof/native-full.log";fi
cargo test --release --locked --manifest-path crate/Cargo.toml "${flags[@]}" --lib botany::spent_litter_seat_tests::visible_paid_germination_keeps_material_age_and_firm_ground -- --exact --nocapture 2>&1|tee "$proof/native-targeted.log"
grep -Fq 'test result: ok. 1 passed; 0 failed' "$proof/native-targeted.log"
cargo test --release --locked --manifest-path crate/Cargo.toml "${flags[@]}" --lib native_replay -- --nocapture 2>&1|tee "$proof/native-replay.log"
grep '^ENGINE_PARITY ' "$proof/native-replay.log" >"$proof/native-parity.txt";test "$(wc -l <"$proof/native-parity.txt")" -eq 104
export CARGO_TARGET_DIR="$RUNNER_TEMP/r298-mode-wasm"
wasm-pack build crate --target bundler --release --out-dir "$RUNNER_TEMP/r298-mode-pkg" -- --locked "${flags[@]}" 2>&1|tee "$proof/wasm-build.log"
wasm=("$RUNNER_TEMP"/r298-mode-pkg/*_bg.wasm);test "${#wasm[@]}" -eq 1;cp "${wasm[0]}" "$proof/actual.wasm"
node tests/engine-replay.cjs --native "$proof/native-replay.log"|tee "$proof/default-native-review.log"
node tests/engine-replay.cjs "$proof/actual.wasm" "$proof/native-replay.log"|tee "$proof/native-wasm-replay.log"
grep -Fq 'Reviewed native checkpoints match' "$proof/default-native-review.log"
if [[ "$MODE" == on ]];then
 export CARGO_TARGET_DIR="$RUNNER_TEMP/r298-combo-native"
 cargo test --release --locked --manifest-path crate/Cargo.toml --features fertile-crown-seed-saturated-wait,carried-visible-seed,firm-visible-root-seat-hydrated --lib botany:: -- --test-threads=1 2>&1|tee "$proof/combined-native.log"
 grep -q 'test result: ok\.' "$proof/combined-native.log"
fi
node "$inputs/optional-fixture.cjs" "$proof/actual.wasm" "$MODE" "$proof/wasm-fixture.json" | tee "$proof/wasm-fixture.log"
