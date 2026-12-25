#!/usr/bin/env bash
set -euo pipefail
lab=.r306b-proof/experiments/mite-wet-option-evidence-r306b
src=5cb81060dec156b9c3192f00fdd579b1a1d6621c
tree=826e480b79b182483c8b572a928661675d4957f6
base=457143efb0dd5cfbc080abf7fe1e5fe2b1f6b557
old=b9e55346f127148a42388e19d25cf4448476baf7
mkdir -p proof-on
test "$GITHUB_REPOSITORY" = SeptYagu/sandspiel;test "$GITHUB_REF" = refs/heads/dot/test-visible-seed-own-water-r292
test "$(git rev-parse HEAD)" = "$src";test "$(git rev-parse HEAD^)" = "$base";test "$(git rev-parse 'HEAD^{tree}')" = "$tree"
test "$(git -C .r306b-proof rev-parse HEAD)" = "$GITHUB_SHA";test -z "$(git diff --name-only)"
printf '%s\n' "$GITHUB_SHA" "$src" "$tree" "$base" on >proof-on/source
printf '%s\n' crate/Cargo.toml crate/src/fauna.rs | diff - <(git diff --name-only HEAD^ HEAD | LC_ALL=C sort)
test "$(git hash-object crate/Cargo.toml)" = 5ac1add7877c4a4396921fcf79612f8ff25e566f
test "$(git hash-object crate/src/fauna.rs)" = 884f0bcba3d7c3d544c904dbe7b55b98d7259e63
test "$(git hash-object .github/workflows/uz801-release.yml)" = 26267c49aa72e5fab9d9df69f7fe6de040e46ea1
(cd old-on && sha256sum --strict --check evidence.sha256)
test "$(sha256sum old-on/evidence.sha256 | cut -d' ' -f1)" = 06f868d561fffd03903d00952304f4507a05fa1d0b090d99933a54c37734dcf7
test "$(sha256sum old-on/native-full.log | cut -d' ' -f1)" = 2dbcdd8f31499ae4e6796c103b5c71cb81170bb527d08f34bf1d8d71c13fa676
printf '%s\n' "$old" "$src" "$tree" "$base" on | diff - old-on/source
grep -Fq 'test result: FAILED. 194 passed; 1 failed; 21 ignored' old-on/native-full.log
test "$(grep '^test .* \.\.\. FAILED$' old-on/native-full.log)" = 'test replay::native_replay ... FAILED'
grep -Fq 'fauna::tests::hydrated_sated_mite_opt_in_tracks_only_real_eligible_food ... ok' old-on/native-full.log
grep '^MITE_SATIETY_REAL_CASE ' old-on/native-full.log >proof-on/native-satiety.log
test "$(wc -l <proof-on/native-satiety.log)" = 40
grep '^ENGINE_PARITY ' old-on/native-full.log >proof-on/original-93-parity.txt
test "$(wc -l <proof-on/original-93-parity.txt)" = 64
test "$(grep -vc '^ENGINE_PARITY 93 ' proof-on/original-93-parity.txt)" = 0
sha256sum old-on/evidence.sha256 old-on/native-full.log >proof-on/original-evidence-pins.txt
cp old-on/Cargo.lock crate/Cargo.lock
test "$(sha256sum crate/Cargo.lock | cut -d' ' -f1)" = c7a2ba89d39d6dbcae7c84d3338554f8f1a0dba7e05ab94288f90f8b4058da88
cp crate/Cargo.lock crate/Cargo.toml crate/src/fauna.rs crate/src/botany.rs crate/src/lib.rs crate/src/lifetime.rs proof-on/
rustc --version | tee proof-on/rustc.txt;cmp proof-on/rustc.txt old-on/rustc.txt
wasm-pack --version | tee proof-on/wasm-pack.txt;cmp proof-on/wasm-pack.txt old-on/wasm-pack.txt
export GITHUB_SHA="$src"
# Build actual intentional ON WASM from exact unmodified product source, not
# the later native diagnostic-only fixture. The default original gate remains separate.
wasm-pack build ./crate --target bundler --release --out-dir "$RUNNER_TEMP/r306b-on" -- --features mite-sated-wet-foraging >proof-on/wasm-build.log 2>&1
shopt -s nullglob
w=("$RUNNER_TEMP"/r306b-on/*_bg.wasm);test "${#w[@]}" = 1
cp "${w[0]}" proof-on/actual.wasm
cmp crate/Cargo.lock proof-on/Cargo.lock;test -z "$(git diff --name-only)"
# Reuse the exact 64 previously executed 93x79 samples. Only the missing two
# intentional ON cases run; this appends one native test, never edits original replay.
printf '\n' >>crate/src/replay.rs;cat "$lab/remaining-native.rs" >>crate/src/replay.rs
git diff -- crate/src/replay.rs >proof-on/test-only-replay-append.diff
if ! cargo test --release --locked --manifest-path crate/Cargo.toml --lib --features mite-sated-wet-foraging replay::r306b_actual_intentional_feature_remaining_native_parity -- --exact --nocapture >proof-on/native-remaining.log 2>&1;then cat proof-on/native-remaining.log;exit 1;fi
grep -Fq 'test result: ok. 1 passed; 0 failed' proof-on/native-remaining.log
grep '^ENGINE_PARITY ' proof-on/native-remaining.log >proof-on/remaining-parity.txt
test "$(wc -l <proof-on/remaining-parity.txt)" = 40
cat proof-on/original-93-parity.txt proof-on/remaining-parity.txt >proof-on/native-parity.txt
git restore crate/src/replay.rs;test -z "$(git diff --name-only)"
before=(v311-dist/*.module.wasm);test "${#before[@]}" = 1;test "$(sha256sum "${before[0]}" | cut -d' ' -f1)" = f17b99013bd65e0277073a53fcd4090d8a7ba6ef098676436cd91d86b21ef24a
node "$lab/on-parity.cjs" proof-on/actual.wasm proof-on/native-parity.txt >proof-on/actual-wasm-parity.json
node .r306b-proof/experiments/quarter-physical-detour-r306/mite-satiety-wasm.cjs "${before[0]}" proof-on/actual.wasm on >proof-on/actual-wasm-boundary.json
test "$(git rev-parse HEAD)" = "$src";cmp crate/Cargo.lock proof-on/Cargo.lock;test -z "$(git diff --name-only)"
