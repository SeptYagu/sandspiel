#!/usr/bin/env bash
set -euo pipefail
lab=.r340-proof/experiments/optional-young-root-reserve-r340
src=438c38685edfaaf6c1bc3538d9f1dd366cd0a368
base=51498f3bd4b18038f105db4c243b394bbb782803
tree=2e8b69f6913fe5bec4702d96833b1b141d6a0d04
mkdir -p proof
test "$GITHUB_REPOSITORY" = SeptYagu/sandspiel;test "$GITHUB_REF" = refs/heads/dot/test-visible-seed-own-water-r292
test "$(git rev-parse HEAD)" = "$src";test "$(git rev-parse HEAD^)" = "$base";test "$(git rev-parse 'HEAD^{tree}')" = "$tree";test "$(git -C .r340-proof rev-parse HEAD)" = "$GITHUB_SHA"
test "$(git hash-object crate/Cargo.toml)" = 7f3d52c48b0a84a76c9cd15215112f4e0b6e9614;test "$(git hash-object crate/src/botany.rs)" = 00b9cfc4d0f2dfc7304f88430048048fc72ddb54
printf '%s\n' crate/Cargo.toml crate/src/botany.rs |diff - <(git diff --name-only HEAD^ HEAD|LC_ALL=C sort)
test "$(git hash-object .github/workflows/uz801-release.yml)" = 26267c49aa72e5fab9d9df69f7fe6de040e46ea1
printf '%s\n' "$GITHUB_SHA" "$src" "$tree" "$base" >proof/source
(cd prior-mode && sha256sum --strict --check evidence.sha256)
test "$(sha256sum prior-mode/evidence.sha256|cut -d' ' -f1)" = 12786639e7827d2e1693c82080032c107eedf2709a3de9eb94c72368124ff6fb
test "$(sed -n '2p' prior-mode/source)" = "$base";test "$(sha256sum prior-mode/off.wasm|cut -d' ' -f1)" = c5048955b94a9fe19bfed2dd3d5e126ff4ab2ef564206a2029cc3a02449a1e92
test "$(sha256sum prior-mode/Cargo.lock|cut -d' ' -f1)" = d2cf484ca87533db4a73fecd7e5991ee47d6d299df2b7cc1cd541eca33ad4adf
cp prior-mode/Cargo.lock crate/Cargo.lock;cp crate/Cargo.lock crate/Cargo.toml crate/src/botany.rs proof/;git show HEAD^:crate/src/botany.rs >proof/base-botany.rs;git show HEAD^:crate/Cargo.toml >proof/base-Cargo.toml
rustc --version >proof/rustc.txt;cmp proof/rustc.txt prior-mode/rustc.txt
wasm-pack --version >proof/wasm-pack.txt;cmp proof/wasm-pack.txt prior-mode/wasm-pack.txt
python3 - <<'PY'
import tomllib
x=tomllib.load(open('proof/base-Cargo.toml','rb'));y=tomllib.load(open('proof/Cargo.toml','rb'));a=y['features'];assert a['established-root-secondary-mineral']==[] and a['established-root-secondary-mineral-young-reserve']==['established-root-secondary-mineral'] and {k:v for k,v in a.items()if k!='established-root-secondary-mineral-young-reserve'}==x['features']
PY
for mode in off established young;do
 features=();if [[ "$mode" = established ]];then features=(--features established-root-secondary-mineral);elif [[ "$mode" = young ]];then features=(--features established-root-secondary-mineral-young-reserve);fi
 if [[ "$mode" = off ]];then wasm-pack build ./crate --target bundler --release --out-dir "$RUNNER_TEMP/r340-$mode" >"proof/$mode-wasm-build.log" 2>&1;else wasm-pack build ./crate --target bundler --release --out-dir "$RUNNER_TEMP/r340-$mode" -- "${features[@]}" >"proof/$mode-wasm-build.log" 2>&1;fi
 shopt -s nullglob;w=("$RUNNER_TEMP"/r340-"$mode"/*_bg.wasm);test "${#w[@]}" = 1;cp "${w[0]}" "proof/$mode.wasm"
 cmp crate/Cargo.lock proof/Cargo.lock;test -z "$(git diff --name-only)"
 set +e;cargo test --release --locked --manifest-path crate/Cargo.toml --lib "${features[@]}" -- --show-output --test-threads=1 >"proof/$mode-native-full.log" 2>&1;code=$?;set -e
 printf '%s\n' "$code" >"proof/$mode-native-full-exit.txt"
 grep '^ENGINE_PARITY ' "proof/$mode-native-full.log" >"proof/$mode-native-parity.txt" || :
 # Independently preserve original suite and actual cross-engine parity status.
 set +e;node .r340-proof/experiments/optional-paid-fungal-r325/on-parity.cjs "proof/$mode.wasm" "proof/$mode-native-parity.txt" >"proof/$mode-actual-wasm-parity.json" 2>"proof/$mode-actual-wasm-parity.err";code=$?;set -e
 printf '%s\n' "$code" >"proof/$mode-cross-engine-exit.txt"
done
cat "$lab/native-engine-witness.rs" >>crate/src/botany.rs;git diff -- crate/src/botany.rs >proof/native-test-only-append.diff
for mode in off established young;do
 features=();if [[ "$mode" = established ]];then features=(--features established-root-secondary-mineral);elif [[ "$mode" = young ]];then features=(--features established-root-secondary-mineral-young-reserve);fi
 cargo test --release --locked --manifest-path crate/Cargo.toml --lib "${features[@]}" botany::r340_actual_young_root_direct_and_full_tick -- --exact --nocapture >"proof/$mode-native-engine.log" 2>&1 || { tail -100 "proof/$mode-native-engine.log";exit 1; }
 grep -Fq 'test result: ok. 1 passed; 0 failed' "proof/$mode-native-engine.log"
done
git restore crate/src/botany.rs;test -z "$(git diff --name-only)";cmp crate/Cargo.lock proof/Cargo.lock
node "$lab/actual-wasm-boundaries.cjs" proof/off.wasm proof/established.wasm proof/young.wasm proof/off-native-engine.log proof/established-native-engine.log proof/young-native-engine.log >proof/actual-wasm-boundaries.json
python3 "$lab/default-mode-proof.py"
