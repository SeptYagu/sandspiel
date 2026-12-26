#!/usr/bin/env bash
set -euo pipefail
lab=.r384-mode-proof/experiments/optional-hydrated-cold-rest-r384
src=856939f53c9e388851dd743586259f86b1d3da93
tree=34ac21234dfd32a794f59ce3eb1ad71fbb17bfb2
mkdir -p proof
test "$GITHUB_REPOSITORY" = SeptYagu/sandspiel
test "$GITHUB_REF" = refs/heads/dot/test-visible-seed-own-water-r292
test "$(git rev-parse HEAD)" = "$src";test "$(git rev-parse 'HEAD^{tree}')" = "$tree"
test "$(git -C .r384-mode-proof rev-parse HEAD)" = "$GITHUB_SHA"
test "$(git rev-parse HEAD^)" = 7785737819c4df3d0ac164e7c6e971bc114be69f
printf '%s\n' crate/Cargo.toml crate/src/botany.rs crate/src/sprout.rs|diff - <(git diff --name-only HEAD^ HEAD|LC_ALL=C sort)
test "$(git hash-object crate/Cargo.toml)" = 78a83e118b5415057132cec544706e94f947ecbd
test "$(git hash-object crate/src/botany.rs)" = 31fb7542bd415be46864545720be5a4d1ce141e9
test "$(git hash-object crate/src/sprout.rs)" = 45698d7d2794d93ff072dfa90be6ebdab3a32b1a
test "$(git hash-object .github/workflows/uz801-release.yml)" = 26267c49aa72e5fab9d9df69f7fe6de040e46ea1
test -z "$(git diff --name-only)"
printf '%s\n' "$GITHUB_SHA" "$src" "$tree" "$(git rev-parse HEAD^)" >proof/source
(cd prior-cold && sha256sum --strict --check evidence.sha256)
test "$(sha256sum prior-cold/evidence.sha256|cut -d' ' -f1)" = c8b5f3c30b0721540788d10ef87bdb2f99fb035ed8eb6c12f90702f22ea29a4e
test "$(sha256sum prior-cold/candidate.wasm|cut -d' ' -f1)" = a898d6788f123c58075afb99dbeb7169815479d5f3972342c547c881c0dc2ff9
test "$(sed -n '2p' prior-cold/source)" = 5548cfa0c9e2468d8f2d7223b7e242eab40bb03d
test "$(sed -n '3p' prior-cold/source)" = a406be65fa053baa8ffe9f685da7236da2fa176c
test "$(sha256sum prior-cold/Cargo.lock|cut -d' ' -f1)" = a70fee1f7582c1e1be6b099a11bc65d85bbaedac690da15b8034f067a23befdd
cp prior-cold/Cargo.lock crate/Cargo.lock;cp crate/Cargo.lock proof/Cargo.lock
rustc --version >proof/rustc.txt;wasm-pack --version >proof/wasm-pack.txt
cmp proof/rustc.txt prior-cold/rustc.txt;cmp proof/wasm-pack.txt prior-cold/wasm-pack.txt
cp crate/Cargo.toml crate/src/botany.rs crate/src/sprout.rs proof/
git show HEAD^:crate/src/botany.rs >proof/base-botany.rs
git show HEAD^:crate/src/sprout.rs >proof/base-sprout.rs
git show HEAD^:crate/Cargo.toml >proof/base-Cargo.toml
# Genuine exact-source, opt-in compile; no publication/release references.
GITHUB_SHA="$src" wasm-pack build ./crate --target bundler --release --out-dir "$RUNNER_TEMP/r384-on-pkg" -- --features hydrated-mature-cold-rest >proof/on-wasm-build.log 2>&1
shopt -s nullglob;w=("$RUNNER_TEMP"/r384-on-pkg/*_bg.wasm);test "${#w[@]}" = 1;cp "${w[0]}" proof/on.wasm
cmp crate/Cargo.lock proof/Cargo.lock;test -z "$(git diff --name-only)"
set +e
GITHUB_SHA="$src" cargo test --locked --manifest-path crate/Cargo.toml --lib --features hydrated-mature-cold-rest -- --show-output >proof/on-native-full.log 2>&1
code=$?
set -e
printf '%s\n' "$code" >proof/on-native-full-exit.txt
if [ "$code" != 0 ];then tail -100 proof/on-native-full.log;exit "$code";fi
grep -Fq 'R384_REAL_OPTIONAL_GENEROUS_HYDRATED_COLD featureEnabled=true actualChangedRestedPaidFourDay=32 actualUnchangedControls=96 unchangedWaterMineralIdentityRng=true' proof/on-native-full.log
grep -Fq 'test sprout::tests::established_tissues_pay_for_a_full_winter_without_rejuvenation ... ok' proof/on-native-full.log
grep '^ENGINE_PARITY ' proof/on-native-full.log >proof/on-native-parity.txt
test "$(wc -l <proof/on-native-parity.txt)" = 104
grep '^ENGINE_PARITY ' prior-cold/native-ecology.log >proof/prior-paid-native-parity.txt
cmp proof/on-native-parity.txt proof/prior-paid-native-parity.txt
node tests/engine-replay.cjs proof/on.wasm proof/on-native-full.log >proof/on-native-wasm-parity.log
node tests/forest-parity.cjs proof/on.wasm proof/on-native-full.log >proof/on-forest-parity.log
node "$lab/wasm-abi.cjs" prior-cold/candidate.wasm proof/on.wasm >proof/on-abi.json
python3 "$lab/on-proof.py"
cmp crate/Cargo.lock proof/Cargo.lock;test -z "$(git diff --name-only)"
