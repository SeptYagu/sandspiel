#!/usr/bin/env bash
set -euo pipefail
root=.r306-proof/experiments/quarter-physical-detour-r306
src=5cb81060dec156b9c3192f00fdd579b1a1d6621c
tree=826e480b79b182483c8b572a928661675d4957f6
base=457143efb0dd5cfbc080abf7fe1e5fe2b1f6b557
mkdir -p proof-on
test "$GITHUB_REPOSITORY" = SeptYagu/sandspiel
test "$GITHUB_REF" = refs/heads/dot/test-visible-seed-own-water-r292
test "$(git rev-parse HEAD)" = "$src"; test "$(git rev-parse HEAD^)" = "$base"; test "$(git rev-parse 'HEAD^{tree}')" = "$tree"
test "$(git -C .r306-proof rev-parse HEAD)" = "$GITHUB_SHA"
printf '%s\n' "$GITHUB_SHA" "$src" "$tree" "$base" on >proof-on/source
printf '%s\n' crate/Cargo.toml crate/src/fauna.rs | diff - <(git diff --name-only HEAD^ HEAD | LC_ALL=C sort)
test "$(git hash-object crate/Cargo.toml)" = 5ac1add7877c4a4396921fcf79612f8ff25e566f
test "$(git hash-object crate/src/fauna.rs)" = 884f0bcba3d7c3d544c904dbe7b55b98d7259e63
test "$(git hash-object .github/workflows/uz801-release.yml)" = 26267c49aa72e5fab9d9df69f7fe6de040e46ea1
(cd .r304-direct-proof && sha256sum --strict --check evidence.sha256)
test "$(sed -n '2p' .r304-direct-proof/source)" = "$base"
test -s .r304-direct-proof/verified.txt
cp .r304-direct-proof/Cargo.lock crate/Cargo.lock
cp crate/Cargo.lock crate/Cargo.toml crate/src/fauna.rs crate/src/botany.rs crate/src/lib.rs crate/src/lifetime.rs proof-on/
rustc --version | tee proof-on/rustc.txt
cmp proof-on/rustc.txt .r304-direct-proof/rustc.txt
wasm-pack --version | tee proof-on/wasm-pack.txt
cmp proof-on/wasm-pack.txt .r304-direct-proof/wasm-pack.txt
export GITHUB_SHA="$src"
# Successful original suite is separately recorded, not silently waived.
if ! cargo test --release --locked --manifest-path crate/Cargo.toml --lib --features mite-sated-wet-foraging -- --show-output >proof-on/native-full.log 2>&1;then tail -150 proof-on/native-full.log;exit 1;fi
grep -E '^test result: ok\.[ ]+[0-9]+ passed; 0 failed;' proof-on/native-full.log
cargo test --release --locked --manifest-path crate/Cargo.toml --lib --features mite-sated-wet-foraging fauna::tests::hydrated_sated_mite_opt_in_tracks_only_real_eligible_food -- --exact --nocapture >proof-on/native-satiety.log 2>&1
test "$(grep -c '^MITE_SATIETY_REAL_CASE ' proof-on/native-satiety.log)" = 40
wasm-pack build ./crate --target bundler --release --out-dir "$RUNNER_TEMP/r306-option-on" -- --features mite-sated-wet-foraging >proof-on/wasm-build.log 2>&1
shopt -s nullglob
wasm=("$RUNNER_TEMP"/r306-option-on/*_bg.wasm);test "${#wasm[@]}" = 1
cp "${wasm[0]}" proof-on/actual.wasm
before=(.r306-prior-dist/*.module.wasm);test "${#before[@]}" = 1
test "$(sha256sum "${before[0]}" | cut -d' ' -f1)" = f17b99013bd65e0277073a53fcd4090d8a7ba6ef098676436cd91d86b21ef24a
node "$root/mite-satiety-wasm.cjs" "${before[0]}" proof-on/actual.wasm on >proof-on/actual-wasm-boundary.json
cmp crate/Cargo.lock proof-on/Cargo.lock
test "$(git rev-parse HEAD)" = "$src"
test -z "$(git diff --name-only)"
