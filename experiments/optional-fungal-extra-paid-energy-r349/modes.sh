#!/usr/bin/env bash
set -euo pipefail
lab=.r349-proof/experiments/optional-fungal-extra-paid-energy-r349
src=b890b3ef7e24d3e30eb51c78cd2f6cb158a201f8
base=438c38685edfaaf6c1bc3538d9f1dd366cd0a368
tree=1026e779a93f5ff1695c924707e4a51633d8507b
mkdir -p proof
test "$GITHUB_REPOSITORY" = SeptYagu/sandspiel;test "$GITHUB_REF" = refs/heads/dot/test-visible-seed-own-water-r292
test "$(git rev-parse HEAD)" = "$src";test "$(git rev-parse HEAD^)" = "$base";test "$(git rev-parse 'HEAD^{tree}')" = "$tree";test "$(git -C .r349-proof rev-parse HEAD)" = "$GITHUB_SHA"
test "$(git hash-object crate/Cargo.toml)" = 5e149add6260453fd32104b26dd1437e37f78747;test "$(git hash-object crate/src/botany.rs)" = 32207d5aaf66320d57e5e798d315d585730f577a
printf '%s\n' crate/Cargo.toml crate/src/botany.rs |diff - <(git diff --name-only HEAD^ HEAD|LC_ALL=C sort)
test "$(git hash-object .github/workflows/uz801-release.yml)" = 26267c49aa72e5fab9d9df69f7fe6de040e46ea1
printf '%s\n' "$GITHUB_SHA" "$src" "$tree" "$base" >proof/source
(cd prior-mode && sha256sum --strict --check evidence.sha256)
test "$(sha256sum prior-mode/evidence.sha256|cut -d' ' -f1)" = 5e794146f9b7110720b7c15195a4c22b75f6d68150def507b6e8f52eb282cb64
test "$(sed -n '2p' prior-mode/source)" = "$base";test "$(sha256sum prior-mode/off.wasm|cut -d' ' -f1)" = 75caf1f03b2b30c8b90a4b6a0eaade4cb655f7060589f1c1cde764802f1a3a7a
test "$(sha256sum prior-mode/Cargo.lock|cut -d' ' -f1)" = d2cf484ca87533db4a73fecd7e5991ee47d6d299df2b7cc1cd541eca33ad4adf
cp prior-mode/Cargo.lock crate/Cargo.lock;cp crate/Cargo.lock crate/Cargo.toml crate/src/botany.rs proof/;git show HEAD^:crate/src/botany.rs >proof/base-botany.rs;git show HEAD^:crate/Cargo.toml >proof/base-Cargo.toml
rustc --version >proof/rustc.txt;cmp proof/rustc.txt prior-mode/rustc.txt
wasm-pack --version >proof/wasm-pack.txt;cmp proof/wasm-pack.txt prior-mode/wasm-pack.txt
python3 - <<'PY'
import tomllib
x=tomllib.load(open('proof/base-Cargo.toml','rb'));y=tomllib.load(open('proof/Cargo.toml','rb'));a=y['features'];assert a['paid-fungal-litter-daughter']==[] and a['paid-fungal-litter-daughter-extra-energy']==['paid-fungal-litter-daughter'] and {k:v for k,v in a.items()if k!='paid-fungal-litter-daughter-extra-energy'}==x['features']
PY
for mode in off fungal fungal-extra;do
 features=();if [[ "$mode" = fungal ]];then features=(--features paid-fungal-litter-daughter);elif [[ "$mode" = fungal-extra ]];then features=(--features paid-fungal-litter-daughter-extra-energy);fi
 if [[ "$mode" = off ]];then wasm-pack build ./crate --target bundler --release --out-dir "$RUNNER_TEMP/r349-$mode" >"proof/$mode-wasm-build.log" 2>&1;else wasm-pack build ./crate --target bundler --release --out-dir "$RUNNER_TEMP/r349-$mode" -- "${features[@]}" >"proof/$mode-wasm-build.log" 2>&1;fi
 shopt -s nullglob;w=("$RUNNER_TEMP"/r349-"$mode"/*_bg.wasm);test "${#w[@]}" = 1;cp "${w[0]}" "proof/$mode.wasm"
 cmp crate/Cargo.lock proof/Cargo.lock;test -z "$(git diff --name-only)"
 set +e;cargo test --release --locked --manifest-path crate/Cargo.toml --lib "${features[@]}" -- --show-output --test-threads=1 >"proof/$mode-native-full.log" 2>&1;code=$?;set -e
 printf '%s\n' "$code" >"proof/$mode-native-full-exit.txt"
 grep '^ENGINE_PARITY ' "proof/$mode-native-full.log" >"proof/$mode-native-parity.txt" || :
 # Independently preserve original suite and actual cross-engine parity status.
 set +e;node .r349-proof/experiments/optional-paid-fungal-r325/on-parity.cjs "proof/$mode.wasm" "proof/$mode-native-parity.txt" >"proof/$mode-actual-wasm-parity.json" 2>"proof/$mode-actual-wasm-parity.err";code=$?;set -e
 printf '%s\n' "$code" >"proof/$mode-cross-engine-exit.txt"
done
cat "$lab/native-engine-witness.rs" >>crate/src/botany.rs;git diff -- crate/src/botany.rs >proof/native-test-only-append.diff
for mode in off fungal fungal-extra;do
 features=();if [[ "$mode" = fungal ]];then features=(--features paid-fungal-litter-daughter);elif [[ "$mode" = fungal-extra ]];then features=(--features paid-fungal-litter-daughter-extra-energy);fi
 cargo test --release --locked --manifest-path crate/Cargo.toml --lib "${features[@]}" botany::r349_actual_fungal_extra_native_witness -- --exact --nocapture >"proof/$mode-native-engine.log" 2>&1 || { tail -100 "proof/$mode-native-engine.log";exit 1; }
 grep -Fq 'test result: ok. 1 passed; 0 failed' "proof/$mode-native-engine.log"
done
git restore crate/src/botany.rs;test -z "$(git diff --name-only)";cmp crate/Cargo.lock proof/Cargo.lock
node "$lab/actual-wasm-boundaries.cjs" proof/off.wasm proof/fungal.wasm proof/fungal-extra.wasm proof/off-native-engine.log proof/fungal-native-engine.log proof/fungal-extra-native-engine.log >proof/actual-wasm-boundaries.json
python3 "$lab/default-mode-proof.py"
