#!/usr/bin/env bash
set -euo pipefail
lab=.r335-proof/experiments/fungal-paid-daughter-energy-r335
brood=.r335-proof/experiments/fungal-litter-daughter-r321
oldlab=.r335-proof/experiments/whole-seed-pocket-r316
src=e614268410156524599eac1d78f204b9e817d289
tree=1ee5e966ff4c34e70884cc944ecb43ce88589757
mkdir -p proof
test "$GITHUB_REPOSITORY" = SeptYagu/sandspiel;test "$GITHUB_REF" = refs/heads/dot/test-visible-seed-own-water-r292
test "$(git rev-parse HEAD)" = "$src";test "$(git rev-parse 'HEAD^{tree}')" = "$tree"
test "$(git -C .r335-proof rev-parse HEAD)" = "$GITHUB_SHA";test "$(git -C .r335-proof rev-parse HEAD^)" = ac2b0af975c8f711f2262b961b7391d7e9bba2fc;test -z "$(git diff --name-only)"
printf '%s\n' "$GITHUB_SHA" "$src" "$tree" >proof/source
for row in \
 '5ac1add7877c4a4396921fcf79612f8ff25e566f crate/Cargo.toml' \
 '28eb8e2a7c4b2f9fff2b55ad94d6393591e25407 crate/src/lib.rs' \
 'e2b9e105d1fc0e4801ba9c43b71336e6cfeb5309 crate/src/species.rs' \
 '42a6e3e1c1093708a7b7bac5e0a485023cbd2f82 crate/src/shared_bed.rs' \
 '7db64f242ab86fe99ab4f25fad1bfa9be9e28801 crate/src/lifetime.rs' \
 '884f0bcba3d7c3d544c904dbe7b55b98d7259e63 crate/src/fauna.rs' \
 '36cf8e9682bab5b266a531232598f9e45f186be4 crate/src/botany.rs';do
 read -r h p <<< "$row";test "$(git hash-object "$p")" = "$h"
done
orig=.prior210/experiments/stock-hundred-planted-field-r210
test "$(git -C .prior210 rev-parse HEAD)" = 682eb0e396ea8cbeb9fe4e0112adeb4a33de9a97
test "$(git hash-object "$orig/observe.patch")" = b58db4b583477a0cbc2d7c73707fd21125eae8f7
test "$(git hash-object "$orig/native.rs")" = c1f5d6fa382d6b1b19d597e76004a73e4bea8e16
(cd prior && sha256sum --strict --check evidence.sha256)
test "$(sha256sum prior/evidence.sha256|cut -d' ' -f1)" = 28b9dcbb323888431e200c6d560737ce17fdc07ba335a1f353d3f1f7896fd953
test "$(head -1 prior/source)" = d96e06e20321fa9f61c73b772dc1d0294734b613
test "$(sed -n '2p' prior/source)" = "$src";test "$(sed -n '3p' prior/source)" = "$tree"
test "$(sha256sum prior/sandtable-native|cut -d' ' -f1)" = 66dca2fc64568de286a10d3c5012396dea3d350e9fa76fe587236f5adc75c7ff
test "$(sha256sum prior/Cargo.lock|cut -d' ' -f1)" = c7a2ba89d39d6dbcae7c84d3338554f8f1a0dba7e05ab94288f90f8b4058da88
cp prior/Cargo.lock crate/Cargo.lock;cp crate/Cargo.lock proof/Cargo.lock
rustc --version >proof/rustc.txt;cmp proof/rustc.txt prior/rustc.txt
git apply --check "$orig/observe.patch";git apply "$orig/observe.patch"
git apply --check "$oldlab/overlay.patch";git apply "$oldlab/overlay.patch"
cp "$oldlab/observer.rs" crate/src/lifetime/stock_hundred_planted_r210.rs
git diff -- crate/src >proof/actual-original-r316b-overlay.diff
cmp proof/actual-original-r316b-overlay.diff prior/actual-original-r316b-overlay.diff
git apply --check "$brood/overlay.patch";git apply "$brood/overlay.patch"
git diff -- crate/src >proof/actual-original-corrected-fungal-overlay.diff
cmp proof/actual-original-corrected-fungal-overlay.diff prior/actual-original-corrected-fungal-overlay.diff
git apply --check "$brood/passive-observer.patch";git apply "$brood/passive-observer.patch"
git diff -- crate/src >proof/actual-original-r321b-overlay.diff
cmp proof/actual-original-r321b-overlay.diff prior/actual-research-only-overlay.diff
cmp crate/src/botany.rs prior/actual-botany.rs
cmp crate/src/fauna.rs prior/actual-fungal-observer-fauna.rs
cmp crate/src/lifetime/stock_hundred_planted_r210.rs prior/actual-native-field-observer.rs
cmp crate/src/shared_bed.rs prior/actual-shared-bed.rs
test "$(sha256sum crate/src/lib.rs|cut -d' ' -f1)" = 2d8dafaef2ef3a6ffbc0ffb02245598065db99e85653d4daab9fb37845ac7035
git apply --check "$lab/overlay.patch";git apply "$lab/overlay.patch"
printf '%s\n' 'Actual transformed R335 hashes:'
sha256sum crate/src/botany.rs crate/src/lib.rs crate/src/lifetime/stock_hundred_planted_r210.rs
test "$(sha256sum crate/src/botany.rs|cut -d' ' -f1)" = 53facb0ab5745930c0ba912c9528a3bce44b679e48a1452b4572e91a939ce141
test "$(sha256sum crate/src/lib.rs|cut -d' ' -f1)" = 6af085ab7b2de5d89aa6da64bfcf225bc6c224f84296d79c35902c5b15478e25
test "$(sha256sum crate/src/lifetime/stock_hundred_planted_r210.rs|cut -d' ' -f1)" = dd3d22b247a397f1ba320c57754406d142e7ddabb04035648cad8befffd4e869
git diff -- crate/src >proof/actual-research-only-overlay.diff
cp crate/src/botany.rs proof/actual-botany.rs
cp crate/src/fauna.rs proof/actual-fungal-observer-fauna.rs
cp crate/src/lifetime/stock_hundred_planted_r210.rs proof/actual-native-field-observer.rs
cp crate/src/shared_bed.rs proof/actual-shared-bed.rs
export CARGO_TARGET_DIR="$(mktemp -d "$RUNNER_TEMP/fungal-paid-daughter-energy-XXXXXXXX")/target"
if ! cargo test --release --locked --manifest-path crate/Cargo.toml --lib --no-run --message-format=json >proof/build.messages.jsonl 2>proof/build.log;then
 python3 - <<'PY'
import json
for l in open('proof/build.messages.jsonl'):
 try:x=json.loads(l)
 except json.JSONDecodeError:continue
 if x.get('reason')=='compiler-message':print(x['message'].get('rendered')or x['message'].get('message'))
PY
 cat proof/build.log;exit 101
fi
bin="$(python3 - proof/build.messages.jsonl "$CARGO_TARGET_DIR" <<'PY'
import json,sys
from pathlib import Path
root=Path(sys.argv[2]).resolve();rows=[Path(x['executable']).resolve()for x in map(json.loads,open(sys.argv[1]))if x.get('reason')=='compiler-artifact'and x.get('executable')and x.get('target',{}).get('name')=='sandtable'and x.get('profile',{}).get('test')is True];assert len(rows)==1 and rows[0].is_file()and rows[0].is_relative_to(root);print(rows[0])
PY
)"
cp "$bin" proof/sandtable-native;sha256sum proof/sandtable-native|cut -d' ' -f1 >proof/binary.sha256
proof/sandtable-native --show-output --test-threads=1 >proof/native-full.log 2>&1 || { tail -160 proof/native-full.log;exit 1; }
grep -E '^test result: ok\.[ ]+[0-9]+ passed; 0 failed;' proof/native-full.log
python3 - <<'PY'
import re
def passed(p):return set(re.findall(r'^test (\S+) \.\.\. ok$',open(p).read(),re.M))
old=passed('prior/native-full.log');new=passed('proof/native-full.log')
newtests={'botany::r335_fungal_extra_daughter_energy_guard::actual_extra_paid_energy_never_creates_a_new_fungal_birth_or_material'}
assert len(old)==203 and old<=new and new-old==newtests,(len(old),len(new),sorted(old-new),sorted(new-old))
print('All',len(old),'previous real native tests plus',len(newtests),'genuine real extra paired daughter energy test; previous paid and physical controls unchanged.')
PY
grep -Fq 'R321_ACTUAL_FUNGAL_LITTER_DAUGHTER pairs=768 independent=' proof/native-full.log
grep -Fq 'R335_ACTUAL_EXTRA_PAID_FUNGAL_DAUGHTER_ENERGY cases=768 paid=' proof/native-full.log
cmp crate/Cargo.lock proof/Cargo.lock
