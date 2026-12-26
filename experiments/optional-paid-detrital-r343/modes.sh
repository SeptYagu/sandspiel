#!/usr/bin/env bash
set -euo pipefail
lab=.r343-proof/experiments/optional-paid-detrital-r343
src=51498f3bd4b18038f105db4c243b394bbb782803
base=f6f528be9814a575b52d2a64096af95e4aefc302
tree=7fee4c031470d45ec47942ccf4e85cb6488496e3
mkdir -p proof
test "$GITHUB_REPOSITORY" = SeptYagu/sandspiel;test "$GITHUB_REF" = refs/heads/dot/test-visible-seed-own-water-r292
test "$(git rev-parse HEAD)" = "$src";test "$(git rev-parse HEAD^)" = "$base";test "$(git rev-parse 'HEAD^{tree}')" = "$tree";test "$(git -C .r343-proof rev-parse HEAD)" = "$GITHUB_SHA"
test "$(git hash-object crate/Cargo.toml)" = 70ad9d06552b8fd90b71afb7e7636565501490ed;test "$(git hash-object crate/src/fauna.rs)" = d13e7d8078859eac2804f894518addbc3cc45b41
printf '%s\n' crate/Cargo.toml crate/src/fauna.rs |diff - <(git diff --name-only HEAD^ HEAD|LC_ALL=C sort)
test "$(git hash-object .github/workflows/uz801-release.yml)" = 26267c49aa72e5fab9d9df69f7fe6de040e46ea1
printf '%s\n' "$GITHUB_SHA" "$src" "$tree" "$base" >proof/source
(cd prior-mode && sha256sum --strict --check evidence.sha256)
test "$(sha256sum prior-mode/evidence.sha256|cut -d' ' -f1)" = d49c8b3698eacf826bb0bfdd0ecf4f749e2855f7057e03f9e4b789ddfa7fa0c9
test "$(sed -n '2p' prior-mode/source)" = "$base";test "$(sha256sum prior-mode/control.wasm|cut -d' ' -f1)" = 6d373015185a1a769d67488aa9ce5480de93736f39b92a425d48f8525a8a18f6
test "$(sha256sum prior-mode/Cargo.lock|cut -d' ' -f1)" = d2cf484ca87533db4a73fecd7e5991ee47d6d299df2b7cc1cd541eca33ad4adf
cp prior-mode/Cargo.lock crate/Cargo.lock;cp crate/Cargo.lock crate/Cargo.toml crate/src/fauna.rs proof/;git show HEAD^:crate/src/fauna.rs >proof/base-fauna.rs;git show HEAD^:crate/Cargo.toml >proof/base-Cargo.toml
rustc --version >proof/rustc.txt;cmp proof/rustc.txt prior-mode/rustc.txt
wasm-pack --version >proof/wasm-pack.txt;cmp proof/wasm-pack.txt prior-mode/wasm-pack.txt
python3 - <<'PY'
import tomllib
x=tomllib.load(open('proof/base-Cargo.toml','rb'));y=tomllib.load(open('proof/Cargo.toml','rb'));a=y['features'];n=['mite-paid-detrital-energy','mite-paid-detrital-spare-mineral'];assert a[n[0]]==[] and a[n[1]]==[n[0]] and {k:v for k,v in a.items()if k not in n}==x['features']
PY
for mode in off energy energy-mineral;do
 features=();if [[ "$mode" = energy ]];then features=(--features mite-paid-detrital-energy);elif [[ "$mode" = energy-mineral ]];then features=(--features mite-paid-detrital-spare-mineral);fi
 if [[ "$mode" = off ]];then wasm-pack build ./crate --target bundler --release --out-dir "$RUNNER_TEMP/r343-$mode" >"proof/$mode-wasm-build.log" 2>&1;else wasm-pack build ./crate --target bundler --release --out-dir "$RUNNER_TEMP/r343-$mode" -- "${features[@]}" >"proof/$mode-wasm-build.log" 2>&1;fi
 shopt -s nullglob;w=("$RUNNER_TEMP"/r343-"$mode"/*_bg.wasm);test "${#w[@]}" = 1;cp "${w[0]}" "proof/$mode.wasm"
 cmp crate/Cargo.lock proof/Cargo.lock;test -z "$(git diff --name-only)"
 set +e;cargo test --release --locked --manifest-path crate/Cargo.toml --lib "${features[@]}" -- --show-output --test-threads=1 >"proof/$mode-native-full.log" 2>&1;code=$?;set -e
 printf '%s\n' "$code" >"proof/$mode-native-full-exit.txt"
 grep '^ENGINE_PARITY ' "proof/$mode-native-full.log" >"proof/$mode-native-parity.txt" || :
 # Independently preserve original suite and actual cross-engine parity status.
 set +e;node .r343-proof/experiments/optional-paid-fungal-r325/on-parity.cjs "proof/$mode.wasm" "proof/$mode-native-parity.txt" >"proof/$mode-actual-wasm-parity.json" 2>"proof/$mode-actual-wasm-parity.err";code=$?;set -e
 printf '%s\n' "$code" >"proof/$mode-cross-engine-exit.txt"
done
cat "$lab/native-engine-witness.rs" >>crate/src/fauna.rs;git diff -- crate/src/fauna.rs >proof/native-test-only-append.diff
for mode in off energy energy-mineral;do
 features=();if [[ "$mode" = energy ]];then features=(--features mite-paid-detrital-energy);elif [[ "$mode" = energy-mineral ]];then features=(--features mite-paid-detrital-spare-mineral);fi
 cargo test --release --locked --manifest-path crate/Cargo.toml --lib "${features[@]}" fauna::r343_paid_detrital_exact_three_mode_real_engine -- --exact --nocapture >"proof/$mode-native-engine.log" 2>&1 || { tail -100 "proof/$mode-native-engine.log";exit 1; }
 grep -Fq 'test result: ok. 1 passed; 0 failed' "proof/$mode-native-engine.log"
done
git restore crate/src/fauna.rs;test -z "$(git diff --name-only)";cmp crate/Cargo.lock proof/Cargo.lock
node "$lab/actual-wasm-boundaries.cjs" proof/off.wasm proof/energy.wasm proof/energy-mineral.wasm proof/off-native-engine.log proof/energy-native-engine.log proof/energy-mineral-native-engine.log >proof/actual-wasm-boundaries.json
python3 "$lab/default-mode-proof.py"
