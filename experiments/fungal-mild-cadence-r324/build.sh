#!/usr/bin/env bash
set -euo pipefail
lab=.r324-proof/experiments/fungal-mild-cadence-r324
brood=.r324-proof/experiments/fungal-litter-daughter-r321
oldlab=.r324-proof/experiments/whole-seed-pocket-r316
src=e614268410156524599eac1d78f204b9e817d289
tree=1ee5e966ff4c34e70884cc944ecb43ce88589757
mkdir -p proof
test "$GITHUB_REPOSITORY" = SeptYagu/sandspiel;test "$GITHUB_REF" = refs/heads/dot/test-visible-seed-own-water-r292
test "$(git rev-parse HEAD)" = "$src";test "$(git rev-parse 'HEAD^{tree}')" = "$tree"
test "$(git -C .r324-proof rev-parse HEAD)" = "$GITHUB_SHA";test "$(git -C .r324-proof rev-parse HEAD^)" = 3f8db55d619482f8e69188149e12787257a1c5e3;test -z "$(git diff --name-only)"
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
printf '%s\n' 'Actual transformed R324 hashes:'
sha256sum crate/src/botany.rs crate/src/lib.rs crate/src/lifetime/stock_hundred_planted_r210.rs
test "$(sha256sum crate/src/botany.rs|cut -d' ' -f1)" = d916e65b36b8277da497af3ff2fe71906a653553acb2e8e9bca5819d751abe2c
test "$(sha256sum crate/src/lib.rs|cut -d' ' -f1)" = c8fdfce3810079d4eebee82999cb11388050d10e84fd4f9c2474eb297b60173f
test "$(sha256sum crate/src/lifetime/stock_hundred_planted_r210.rs|cut -d' ' -f1)" = 3cb27665f5c567cc1834a4443418892a7e8c229a00103efe25ce516acff4c745
git diff -- crate/src >proof/actual-research-only-overlay.diff
# Confirm the original failure is untouched and the sole source change is the test fixture.
(cd prior-failure && sha256sum --strict --check evidence.sha256)
test "$(sha256sum prior-failure/evidence.sha256|cut -d' ' -f1)" = e4c8fcf0cfcf6df9a102378f9d42a83e5831c0781b961f50171b5d6405aa7f11
test "$(head -1 prior-failure/source)" = 3f8db55d619482f8e69188149e12787257a1c5e3
test "$(sha256sum prior-failure/sandtable-native|cut -d' ' -f1)" = b6d4b0e9a308fc27ad4e3f5abe52a0a56dc63c0b17f27ef5ceca64a0509ea5d5
python3 - <<'PY2'
from pathlib import Path
old=Path('prior-failure/actual-botany.rs').read_text()
new=Path('crate/src/botany.rs').read_text()
a='let rng=a.u.simulation_random_state();let id='
b='assert_eq!(a.u.simulation_random_state(),b.u.simulation_random_state());let id='
c='assert_eq!(a.u.simulation_random_state(),rng);assert_eq!(b.u.simulation_random_state(),rng);'
d='assert_eq!(a.u.simulation_random_state(),b.u.simulation_random_state());'
assert old.count(a)==old.count(c)==1 and old.replace(a,b).replace(c,d)==new
assert old.split('#[cfg(test)]\nmod r324_fungal_mild_cadence_guard',1)[0]==new.split('#[cfg(test)]\nmod r324_fungal_mild_cadence_guard',1)[0]
PY2
cp crate/src/botany.rs proof/actual-botany.rs
cp crate/src/fauna.rs proof/actual-fungal-observer-fauna.rs
cp crate/src/lifetime/stock_hundred_planted_r210.rs proof/actual-native-field-observer.rs
cp crate/src/shared_bed.rs proof/actual-shared-bed.rs
export CARGO_TARGET_DIR="$(mktemp -d "$RUNNER_TEMP/fungal-mild-cadence-XXXXXXXX")/target"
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
# The actual prior 203 passed tests are already sealed. The only changed
# fixture test is run on this new native binary; actual four fields were never run.
proof/sandtable-native botany::r324_fungal_mild_cadence_guard::r324_real_mild_hydrated_fungus_pays_slower_without_free_energy --exact --nocapture --test-threads=1 >proof/native-focused.log 2>&1 || { cat proof/native-focused.log;exit 1; }
grep -Fq 'test result: ok. 1 passed; 0 failed' proof/native-focused.log
python3 - <<'PY2'
import re
from pathlib import Path
def passed(p):return set(re.findall(r'^test (\S+) \.\.\. ok$',Path(p).read_text(),re.M))
old=passed('prior/native-full.log');actual=passed('prior-failure/native-full.log')
failed=re.findall(r'^test (\S+) \.\.\. FAILED$',Path('prior-failure/native-full.log').read_text(),re.M)
assert len(old)==203 and actual==old
assert failed==['botany::r324_fungal_mild_cadence_guard::r324_real_mild_hydrated_fungus_pays_slower_without_free_energy']
Path('proof/actual-prior-203-native-reused.txt').write_text('203 actual original tests passed; old fixture failure preserved; only corrected RNG-pair assertion executed on source-equivalent native binary.\n')
PY2
grep -Fq 'R324_ACTUAL_FUNGAL_MILD_CADENCE cases=9 three_real_slower_payments_and_one_deferred_exhaustion=true original_due_and_old_penalty_preserved=true' proof/native-focused.log
cmp crate/Cargo.lock proof/Cargo.lock
