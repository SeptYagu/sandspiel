#!/usr/bin/env bash
set -euo pipefail
root=.r304-proof/experiments/mature-foliage-priority-r304
src=457143efb0dd5cfbc080abf7fe1e5fe2b1f6b557
tree=8aef7596d5b92be0dda832123de7ac2ca48dd0d1
base=16654dfd8c15b3325cb6ade18f3d31e8762a1f9e
mkdir -p proof-on
test "$GITHUB_REPOSITORY" = SeptYagu/sandspiel
test "$GITHUB_REF" = refs/heads/dot/test-visible-seed-own-water-r292
test "$(git rev-parse HEAD)" = "$src";test "$(git rev-parse HEAD^)" = "$base";test "$(git rev-parse 'HEAD^{tree}')" = "$tree"
test "$(git -C .r304-proof rev-parse HEAD)" = "$GITHUB_SHA"
printf '%s\n' "$GITHUB_SHA" "$src" "$tree" "$base" on >proof-on/source
printf '%s\n' crate/Cargo.toml crate/src/fauna.rs | diff - <(git diff --name-only HEAD^ HEAD | LC_ALL=C sort)
test "$(git hash-object crate/Cargo.toml)" = 3c0998261f24e140724e5d2bd981284e488db62c
test "$(git hash-object crate/src/fauna.rs)" = 96b0e2c43d36f1dd330537b149a8c9ce4a07b73c
test "$(git hash-object .github/workflows/uz801-release.yml)" = 26267c49aa72e5fab9d9df69f7fe6de040e46ea1
(cd .r303-direct-proof && sha256sum --strict --check evidence.sha256)
test "$(sed -n '2p' .r303-direct-proof/source)" = e7512c735606cfb09571598bc6275bbeedb38203
test "$(git hash-object .r303-direct-proof/fauna.rs)" = 66c4a522cdbe452e85b769106e6a9256753013cd
test -s .r303-direct-proof/verified.txt
cp .r303-direct-proof/Cargo.lock crate/Cargo.lock
cp crate/Cargo.lock crate/Cargo.toml crate/src/fauna.rs crate/src/botany.rs crate/src/lib.rs crate/src/lifetime.rs proof-on/
rustc --version | tee proof-on/rustc.txt
cmp proof-on/rustc.txt .r303-direct-proof/rustc.txt
wasm-pack --version | tee proof-on/wasm-pack.txt
cmp proof-on/wasm-pack.txt .r303-direct-proof/wasm-pack.txt
export GITHUB_SHA="$src"
if ! cargo test --release --locked --manifest-path crate/Cargo.toml --lib --features grazing-capacity-conservation -- --show-output >proof-on/native-full.log 2>&1;then tail -150 proof-on/native-full.log;exit 1;fi
grep -F 'fauna::tests::grazing_capacity_option_preserves_legacy_and_limits_only_actual_consumption ... ok' proof-on/native-full.log
grep -E '^test result: ok\.[ ]+[0-9]+ passed; 0 failed;' proof-on/native-full.log
grep '^ENGINE_PARITY ' proof-on/native-full.log >proof-on/native-parity.txt
grep '^ENGINE_PARITY ' .r303-direct-proof/native-ecology.log >proof-on/direct-native-parity.txt
cmp proof-on/native-parity.txt proof-on/direct-native-parity.txt
node tests/engine-replay.cjs --native proof-on/native-full.log >proof-on/default-native-review.log
wasm-pack build ./crate --target bundler --release --out-dir "$RUNNER_TEMP/r304-option-on" -- --features grazing-capacity-conservation >proof-on/wasm-build.log 2>&1
shopt -s nullglob
wasm=("$RUNNER_TEMP"/r304-option-on/*_bg.wasm);test "${#wasm[@]}" = 1
cp "${wasm[0]}" proof-on/actual.wasm
node tests/engine-replay.cjs proof-on/actual.wasm proof-on/native-full.log >proof-on/native-wasm-replay.log
before=(.r304-prior-dist/*.module.wasm);test "${#before[@]}" = 1
test "$(sha256sum "${before[0]}" | cut -d' ' -f1)" = 706e6c974c4821a9cdd3c24d18b27005c9128308167e579ddcf52b3cecdc98a6
node "$root/probe.cjs" "${before[0]}" proof-on/actual.wasm on >proof-on/actual-wasm-boundary.json
cmp crate/Cargo.lock proof-on/Cargo.lock
test "$(git rev-parse HEAD)" = "$src"
test -z "$(git diff --name-only)"
