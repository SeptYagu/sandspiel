#!/usr/bin/env bash
set -euo pipefail
lab=.r350c-proof/experiments/optional-paid-low-plant-r350c
oldlab=.r350c-proof/experiments/optional-paid-low-plant-r350
src=25501d760297072fd4c5821b811e2c76031cff00
base=c3acf67369603c4abfb54e052d22bd24e3967276
tree=d7022cbf9930ddd079772b86b8db9671f0bb124d
mkdir -p proof
test "$GITHUB_REPOSITORY" = SeptYagu/sandspiel;test "$GITHUB_REF" = refs/heads/dot/test-visible-seed-own-water-r292
test "$(git rev-parse HEAD)" = "$src";test "$(git rev-parse HEAD^)" = "$base";test "$(git rev-parse 'HEAD^{tree}')" = "$tree";test "$(git -C .r350c-proof rev-parse HEAD)" = "$GITHUB_SHA"
test "$(git hash-object crate/Cargo.toml)" = a108432090c6f0e86616a882eb563db1681c91e4;test "$(git hash-object crate/src/fauna.rs)" = c4d55aaf782dc9a28fefcd45ec119e193727f670
printf '%s\n' crate/Cargo.toml crate/src/fauna.rs |diff - <(git diff --name-only HEAD^ HEAD|LC_ALL=C sort)
test "$(git hash-object .github/workflows/uz801-release.yml)" = 26267c49aa72e5fab9d9df69f7fe6de040e46ea1
printf '%s\n' "$GITHUB_SHA" "$src" "$tree" "$base" >proof/source
(cd failed && sha256sum --strict --check evidence.sha256)
test "$(sha256sum failed/evidence.sha256|cut -d' ' -f1)" = e05b7fd3c208da29c85e86e652f1daa981e902926ba4630a1b5f8da5b08a074f
test "$(head -1 failed/source)" = b9779de2fbc574320ff54d5edb0411cdc58c6460
test "$(sed -n '2p' failed/source)" = 99a89591abff3ac1be2bc0d9f93d0f35f8014de1
test "$(sha256sum failed/off.wasm|cut -d' ' -f1)" = b9dc618ebb23bacce04722002bb4d0d91bc725eda0827cf0e61a29e91cbfff95
test "$(sha256sum failed/small.wasm|cut -d' ' -f1)" = 0847ef3b4adbcc35cb9615d231ee106ed69e1633ec7559451e8b6ce5d18535fe
test "$(sha256sum failed/Cargo.lock|cut -d' ' -f1)" = a70fee1f7582c1e1be6b099a11bc65d85bbaedac690da15b8034f067a23befdd
test "$(git hash-object failed/fauna.rs)" = 18403bbb9c166c83b14ac5be7f275f2115ee8b54
cmp failed/Cargo.toml crate/Cargo.toml
python3 - <<'PY'
from pathlib import Path
import re
a=Path('failed/fauna.rs').read_text().splitlines();b=Path('crate/src/fauna.rs').read_text().splitlines()
assert len(a)==len(b)
changes=[i+1 for i,(x,y)in enumerate(zip(a,b))if x!=y]
assert changes==[802,947] and all('cfg!(feature="mite-paid-low-plant-graze")' in b[i-1]for i in changes)
assert a[:a.index('mod tests {')]==b[:b.index('mod tests {')]
old=Path('failed/off-native-full.log').read_text();on=Path('failed/small-native-full.log').read_text()
passnames=lambda s:set(re.findall(r'^test (\S+) \.\.\. ok$',s,re.M))
failednames=lambda s:set(re.findall(r'^test (\S+) \.\.\. FAILED$',s,re.M))
n=passnames(old);m=passnames(on);f=failednames(on)
assert len(n)==200 and len(m)==199 and f=={'fauna::tests::full_reserves_leave_litter_and_reproduction_costs_resources','fauna::tests::grazing_capacity_option_preserves_legacy_and_limits_only_actual_consumption'} and m|f==n|{'fauna::actual_paid_low_plant_graze_boundary_and_identity'}
assert Path('failed/actual-wasm-boundaries.json').stat().st_size==0
PY
cp failed/Cargo.lock crate/Cargo.lock;cp crate/Cargo.lock crate/Cargo.toml crate/src/fauna.rs proof/
cp failed/source proof/original-failed-source;cp failed/evidence.sha256 proof/original-failed-evidence.sha256
rustc --version >proof/rustc.txt;cmp proof/rustc.txt failed/rustc.txt
wasm-pack --version >proof/wasm-pack.txt;cmp proof/wasm-pack.txt failed/wasm-pack.txt
cp failed/off.wasm proof/off.wasm
# The default non-test bytes are reused only in this mode comparison; the independent
# exact-final-source official read-only preflight compiles the default anew.
wasm-pack build ./crate --target bundler --release --out-dir "$RUNNER_TEMP/r350c-small" -- --features mite-paid-low-plant-graze >proof/small-wasm-build.log 2>&1
shopt -s nullglob;w=("$RUNNER_TEMP"/r350c-small/*_bg.wasm);test "${#w[@]}" = 1;cp "${w[0]}" proof/small.wasm
cmp proof/small.wasm failed/small.wasm;cmp crate/Cargo.lock proof/Cargo.lock;test -z "$(git diff --name-only)"
cargo test --release --locked --manifest-path crate/Cargo.toml --lib --features mite-paid-low-plant-graze -- --show-output --test-threads=1 >proof/small-native-full.log 2>&1 || { tail -100 proof/small-native-full.log;exit 1; }
grep -Fq 'test result: ok. 201 passed; 0 failed' proof/small-native-full.log
python3 - <<'PY'
from pathlib import Path
import re
fn=lambda p:set(re.findall(r'^test (\S+) \.\.\. ok$',Path(p).read_text(),re.M))
old=fn('failed/off-native-full.log');new=fn('proof/small-native-full.log');assert len(old)==200 and new==old|{'fauna::actual_paid_low_plant_graze_boundary_and_identity'}
PY
grep '^ENGINE_PARITY ' proof/small-native-full.log >proof/small-native-parity.txt
node .r350c-proof/experiments/optional-paid-fungal-r325/on-parity.cjs proof/small.wasm proof/small-native-parity.txt >proof/small-actual-wasm-parity.json
cmp proof/small-actual-wasm-parity.json failed/small-actual-wasm-parity.json
cat "$lab/rooted-native-witness.rs" >>crate/src/fauna.rs;git diff -- crate/src/fauna.rs >proof/native-test-only-append.diff
for mode in off small;do
 features=();if [[ "$mode" = small ]];then features=(--features mite-paid-low-plant-graze);fi
 cargo test --release --locked --manifest-path crate/Cargo.toml --lib "${features[@]}" fauna::r350_paid_low_plant_exact_two_mode_real_engine -- --exact --nocapture >"proof/$mode-rooted-native-engine.log" 2>&1 || { tail -100 "proof/$mode-rooted-native-engine.log";exit 1; }
 grep -Fq 'test result: ok. 1 passed; 0 failed' "proof/$mode-rooted-native-engine.log"
done
git restore crate/src/fauna.rs;test -z "$(git diff --name-only)";cmp crate/Cargo.lock proof/Cargo.lock
node "$lab/rooted-wasm-boundaries.cjs" proof/off.wasm proof/small.wasm proof/off-rooted-native-engine.log proof/small-rooted-native-engine.log failed/off-native-engine.log failed/small-native-engine.log >proof/actual-rooted-wasm-boundaries.json
