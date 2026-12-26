#!/usr/bin/env bash
set -euo pipefail
lab=.r362-proof/experiments/wet-mineral-option-r362
src=9e82b34603d8d1a3c6c59276a8072363b79a1c71
base=487829c2306577b865e9ca0add3657da7ddad113
tree=9368e1352c46e11f51b6ff4ac2ea6359af85951b
mkdir -p proof
test "$GITHUB_REPOSITORY" = SeptYagu/sandspiel;test "$GITHUB_REF" = refs/heads/dot/test-visible-seed-own-water-r292
test "$(git rev-parse HEAD)" = "$src";test "$(git rev-parse HEAD^)" = "$base";test "$(git rev-parse 'HEAD^{tree}')" = "$tree";test "$(git -C .r362-proof rev-parse HEAD)" = "$GITHUB_SHA"
test "$(git hash-object crate/Cargo.toml)" = 38449e5b3a17a5a0688756c517f0ef9e05b23da3
test "$(git hash-object crate/src/soil.rs)" = 79fa6f88ab8e722b0b9087b2265b001ea9d00ffa
printf '%s\n' crate/Cargo.toml crate/src/soil.rs |diff - <(git diff --name-only HEAD^ HEAD|LC_ALL=C sort)
test "$(git hash-object .github/workflows/uz801-release.yml)" = 26267c49aa72e5fab9d9df69f7fe6de040e46ea1
printf '%s\n' "$GITHUB_SHA" "$src" "$tree" "$base" >proof/source
(cd prior && sha256sum --strict --check evidence.sha256)
test "$(sha256sum prior/evidence.sha256|cut -d' ' -f1)" = 0926f6268f19f19f01c18a80cfbd66038efc33b06312e465399dec078fd8f24b
test "$(sed -n '2p' prior/source)" = "$base"
test "$(sha256sum prior/Cargo.lock|cut -d' ' -f1)" = a70fee1f7582c1e1be6b099a11bc65d85bbaedac690da15b8034f067a23befdd
cp prior/Cargo.lock crate/Cargo.lock;cp crate/Cargo.lock crate/Cargo.toml crate/src/soil.rs proof/
rustc --version >proof/rustc.txt;cmp prior/rustc.txt proof/rustc.txt
wasm-pack --version >proof/wasm-pack.txt;cmp prior/wasm-pack.txt proof/wasm-pack.txt
git show HEAD^:crate/Cargo.toml >proof/base-Cargo.toml
python3 - <<'PY'
import tomllib
a=tomllib.load(open('proof/base-Cargo.toml','rb'));b=tomllib.load(open('crate/Cargo.toml','rb'));n='soil-wet-upward-mineral';assert b['features'][n]==[] and n not in b['features']['default'];assert {k:v for k,v in b['features'].items()if k!=n}==a['features']
PY
# Both exact unmodified source modules. No local or publication build outside Actions.
for mode in off on;do
 features=();if [[ "$mode" = on ]];then features=(--features soil-wet-upward-mineral);fi
 if [[ "$mode" = on ]];then wasm-pack build ./crate --target bundler --release --out-dir "$RUNNER_TEMP/r362-$mode" -- --features soil-wet-upward-mineral >"proof/$mode-wasm-build.log" 2>&1;else wasm-pack build ./crate --target bundler --release --out-dir "$RUNNER_TEMP/r362-$mode" >"proof/$mode-wasm-build.log" 2>&1;fi
 shopt -s nullglob;w=("$RUNNER_TEMP/r362-$mode/"*_bg.wasm);test "${#w[@]}" = 1;cp "${w[0]}" "proof/$mode.wasm"
 if [[ "$mode" = on ]];then
  cargo test --release --locked --manifest-path crate/Cargo.toml --lib "${features[@]}" -- --show-output --test-threads=1 >proof/on-native-full.log 2>&1 || { tail -100 proof/on-native-full.log;exit 1; }
  grep -Fq 'test result: ok. 202 passed; 0 failed; 22 ignored' proof/on-native-full.log
  cp proof/on-native-full.log proof/on-direct.log;cp proof/on-native-full.log proof/on-parity.log
 else
  cargo test --release --locked --manifest-path crate/Cargo.toml --lib soil::r355_optional_wet_vertical_paid_boundaries -- --exact --nocapture --test-threads=1 >proof/off-direct.log 2>&1 || { tail -100 proof/off-direct.log;exit 1; }
  cargo test --release --locked --manifest-path crate/Cargo.toml --lib native_replay -- --nocapture >proof/off-parity.log 2>&1 || { tail -100 proof/off-parity.log;exit 1; }
  grep -Fq 'test result: ok. 1 passed; 0 failed' proof/off-direct.log
 fi
 grep -Fq "R355_OPTIONAL_WET_MINERAL_MODE enabled=$(if [[ "$mode" = on ]];then echo true;else echo false;fi) cases=480 eligible=160 unchanged=320" "proof/$mode-direct.log"
 node "$lab/on-parity.cjs" "proof/$mode.wasm" "proof/$mode-parity.log" >"proof/$mode-actual-parity.json"
done
python3 - <<'PY'
import re
a=set(re.findall(r'^test (\S+) \.\.\. ok$',open('prior/native-ecology.log').read(),re.M));b=set(re.findall(r'^test (\S+) \.\.\. ok$',open('proof/on-native-full.log').read(),re.M))
assert len(a)==201 and b==a|{'soil::r355_optional_wet_vertical_paid_boundaries'}
PY
cmp crate/Cargo.lock proof/Cargo.lock;test -z "$(git diff --name-only)"
cat "$lab/witness.rs" >>crate/src/soil.rs
git diff -- crate/src/soil.rs >proof/native-test-only-append.diff
for mode in off on;do
 features=();if [[ "$mode" = on ]];then features=(--features soil-wet-upward-mineral);fi
 cargo test --release --locked --manifest-path crate/Cargo.toml --lib "${features[@]}" soil::r355_optional_full_engine_real_wet_mineral -- --exact --nocapture --test-threads=1 >"proof/$mode-full-tick.log" 2>&1 || { tail -100 "proof/$mode-full-tick.log";exit 1; }
 grep -Fq 'test result: ok. 1 passed; 0 failed' "proof/$mode-full-tick.log"
done
git restore crate/src/soil.rs;test -z "$(git diff --name-only)";cmp crate/Cargo.lock proof/Cargo.lock
node "$lab/modes.cjs" proof/off.wasm proof/on.wasm proof/off-full-tick.log proof/on-full-tick.log proof/off-direct.log proof/on-direct.log >proof/actual-wet-mineral-mode-proof.json
