#!/usr/bin/env bash
set -euo pipefail
lab=.r327-proof/experiments/optional-early-detrital-r327
bash "$lab/source-check.sh"
# Exact real release-mode default WASM, no application publication or fake runner.
wasm-pack build ./crate --target bundler --release --out-dir "$RUNNER_TEMP/actual-r327-default" >proof/wasm-build.log 2>&1
shopt -s nullglob;w=("$RUNNER_TEMP"/actual-r327-default/*_bg.wasm);test "${#w[@]}" = 1;cp "${w[0]}" proof/default.wasm
cmp crate/Cargo.lock proof/Cargo.lock;test -z "$(git diff --name-only)"
cargo test --release --locked --manifest-path crate/Cargo.toml --lib -- --show-output --test-threads=1 >proof/native-full.log 2>&1 || { tail -140 proof/native-full.log;exit 1; }
grep '^ENGINE_PARITY ' proof/native-full.log >proof/native-parity.txt
node .r327-proof/experiments/optional-paid-fungal-r325/on-parity.cjs proof/default.wasm proof/native-parity.txt >proof/actual-wasm-parity.json
python3 "$lab/default-binary-proof.py"
test -z "$(git diff --name-only)";cmp crate/Cargo.lock proof/Cargo.lock
