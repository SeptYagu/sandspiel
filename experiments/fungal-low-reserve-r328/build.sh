#!/usr/bin/env bash
set -euo pipefail
lab=.r328-proof/experiments/fungal-low-reserve-r328
src=e614268410156524599eac1d78f204b9e817d289
tree=1ee5e966ff4c34e70884cc944ecb43ce88589757
mkdir -p proof
test "$GITHUB_REPOSITORY" = SeptYagu/sandspiel;test "$GITHUB_REF" = refs/heads/dot/test-visible-seed-own-water-r292
test "$(git rev-parse HEAD)" = "$src";test "$(git rev-parse 'HEAD^{tree}')" = "$tree"
test "$(git -C .r328-proof rev-parse HEAD)" = "$GITHUB_SHA";test "$(git -C .r328-proof rev-parse HEAD^)" = 3c071cd7060dce8f6b7571c05fecf989f8451612;test -z "$(git diff --name-only)"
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
# Reconstruct the actual original broad-cadence test-only engine exactly.
(cd prior && sha256sum --strict --check evidence.sha256)
(cd prior-older && sha256sum --strict --check evidence.sha256)
test "$(sha256sum prior/evidence.sha256|cut -d' ' -f1)" = 6cbb0167596fdaa46b2dd7a1efb882ffe8ebfd4e0eb92402ed43571a857cf5f2
test "$(sha256sum prior-older/evidence.sha256|cut -d' ' -f1)" = 28b9dcbb323888431e200c6d560737ce17fdc07ba335a1f353d3f1f7896fd953
test "$(head -1 prior/source)" = f593a561e4e5cdfbc847987e885ab3647e60cac5
test "$(sed -n '2p' prior/source)" = "$src";test "$(sed -n '3p' prior/source)" = "$tree"
test "$(sha256sum prior/sandtable-native|cut -d' ' -f1)" = b19375be802b625d062b4df991e96aee55e2069a75c70a1a4e94ba4905b67ade
test "$(sha256sum prior/Cargo.lock|cut -d' ' -f1)" = c7a2ba89d39d6dbcae7c84d3338554f8f1a0dba7e05ab94288f90f8b4058da88
cp prior/Cargo.lock crate/Cargo.lock;cp crate/Cargo.lock proof/Cargo.lock
rustc --version >proof/rustc.txt;cmp proof/rustc.txt prior/rustc.txt
git apply --check prior/actual-research-only-overlay.diff;git apply prior/actual-research-only-overlay.diff
cp prior/actual-native-field-observer.rs crate/src/lifetime/stock_hundred_planted_r210.rs
git diff -- crate/src >proof/actual-original-r324b-overlay.diff
cmp proof/actual-original-r324b-overlay.diff prior/actual-research-only-overlay.diff
cmp crate/src/botany.rs prior/actual-botany.rs;cmp crate/src/fauna.rs prior/actual-fungal-observer-fauna.rs
cmp crate/src/lifetime/stock_hundred_planted_r210.rs prior/actual-native-field-observer.rs;cmp crate/src/shared_bed.rs prior/actual-shared-bed.rs
test "$(sha256sum crate/src/lib.rs|cut -d' ' -f1)" = c8fdfce3810079d4eebee82999cb11388050d10e84fd4f9c2474eb297b60173f
git apply --check "$lab/overlay.patch";git apply "$lab/overlay.patch"
test "$(sha256sum crate/src/lib.rs|cut -d' ' -f1)" = 3b741dc2991dbfdea89f147ee2e2f69bfea8fed333fbeeebb2b72bb41560cdaf
test "$(sha256sum crate/src/botany.rs|cut -d' ' -f1)" = 0a8e007b370fab13d93204e7468578d2e400e09010ea36371c4807c380ff2b42
test "$(sha256sum crate/src/lifetime/stock_hundred_planted_r210.rs|cut -d' ' -f1)" = d43f19a67f1949ba7bdbae83821589b3c838fa45263de559d118e8c30fa3d54e
cmp crate/src/fauna.rs prior/actual-fungal-observer-fauna.rs;cmp crate/src/shared_bed.rs prior/actual-shared-bed.rs
git diff -- crate/src >proof/actual-research-only-overlay.diff
cp crate/src/botany.rs crate/src/lib.rs crate/src/fauna.rs crate/src/shared_bed.rs crate/src/lifetime/stock_hundred_planted_r210.rs proof/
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
proof/sandtable-native --show-output --test-threads=1 >proof/native-full.log 2>&1 || { tail -160 proof/native-full.log;exit 1; }
grep -E '^test result: ok\.[ ]+[0-9]+ passed; 0 failed;' proof/native-full.log
python3 - <<'PY'
import re
def passed(p):return set(re.findall(r'^test (\S+) \.\.\. ok$',open(p).read(),re.M))
old=passed('prior-older/native-full.log');new=passed('proof/native-full.log')
newtests={'botany::r324_fungal_mild_cadence_guard::r324_real_mild_hydrated_fungus_pays_slower_without_free_energy','botany::r328_fungal_low_reserve_cadence_guard::r328_actual_low_reserve_fungal_cadence_retains_original_high_energy_debit'}
assert len(old)==203 and old<=new and new-old==newtests,(len(old),len(new),sorted(old-new),sorted(new-old))
print('All',len(old),'previous real native tests plus',len(newtests),'genuine broad and low-reserve actual maintained fungus cadence tests; previous paid and physical controls unchanged.')
PY
grep -Fq 'R321_ACTUAL_FUNGAL_LITTER_DAUGHTER pairs=768 independent=' proof/native-full.log
grep -Fq 'R324_ACTUAL_FUNGAL_MILD_CADENCE cases=9 three_real_slower_payments_and_one_deferred_exhaustion=true original_due_and_old_penalty_preserved=true' proof/native-full.log
cmp crate/Cargo.lock proof/Cargo.lock
grep -Fq 'R328_ACTUAL_FUNGAL_LOW_RESERVE_CADENCE cases=12 existing_low_benefits=4 original_high_debits=3 neutral=5 actual_material_identity_and_matching_rng_preserved=true' proof/native-full.log
