#!/usr/bin/env bash
set -euo pipefail
lab=.r323-proof/experiments/seed-full-bed-egress-r323
one=.r323-proof/experiments/seed-one-pocket-side-r320
side=.r323-proof/experiments/seed-side-collision-r319
oldlab=.r323-proof/experiments/whole-seed-pocket-r316
src=e614268410156524599eac1d78f204b9e817d289
tree=1ee5e966ff4c34e70884cc944ecb43ce88589757
mkdir -p proof
test "$GITHUB_REPOSITORY" = SeptYagu/sandspiel;test "$GITHUB_REF" = refs/heads/dot/test-visible-seed-own-water-r292
test "$(git rev-parse HEAD)" = "$src";test "$(git rev-parse 'HEAD^{tree}')" = "$tree"
test "$(git -C .r323-proof rev-parse HEAD)" = "$GITHUB_SHA";test "$(git -C .r323-proof rev-parse HEAD^)" = d96e06e20321fa9f61c73b772dc1d0294734b613;test -z "$(git diff --name-only)"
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
test "$(sha256sum prior/evidence.sha256|cut -d' ' -f1)" = 37f0c71333805b4984f0db6e5355ec15777147d50cf74df4543ef455cff93fb8
test "$(head -1 prior/source)" = 46db9c6c6685deaecedd390e95121940971b0a9d
test "$(sed -n '2p' prior/source)" = "$src";test "$(sed -n '3p' prior/source)" = "$tree"
test "$(sha256sum prior/sandtable-native|cut -d' ' -f1)" = 178f330e621aa7c6cf451be081ef680cabdf397288020d27e5a1c98277354ef6
test "$(sha256sum prior/Cargo.lock|cut -d' ' -f1)" = c7a2ba89d39d6dbcae7c84d3338554f8f1a0dba7e05ab94288f90f8b4058da88
cp prior/Cargo.lock crate/Cargo.lock;cp crate/Cargo.lock proof/Cargo.lock
rustc --version >proof/rustc.txt;cmp proof/rustc.txt prior/rustc.txt
git apply --check "$orig/observe.patch";git apply "$orig/observe.patch"
git apply --check "$oldlab/overlay.patch";git apply "$oldlab/overlay.patch"
cp "$oldlab/observer.rs" crate/src/lifetime/stock_hundred_planted_r210.rs
git diff -- crate/src >proof/actual-original-r316b-overlay.diff
cmp proof/actual-original-r316b-overlay.diff prior/actual-original-r316b-overlay.diff
git apply --check "$side/overlay.patch";git apply "$side/overlay.patch"
git diff -- crate/src >proof/actual-original-r319-overlay.diff
cmp proof/actual-original-r319-overlay.diff prior/actual-original-r319-overlay.diff
git apply --check "$one/overlay.patch";git apply "$one/overlay.patch"
git diff -- crate/src >proof/actual-original-r320-overlay.diff
cmp proof/actual-original-r320-overlay.diff prior/actual-research-only-overlay.diff
(cd old-pin-failure && sha256sum --strict --check evidence.sha256)
test "$(sha256sum old-pin-failure/evidence.sha256|cut -d' ' -f1)" = e13459afaeb67eda46ea4ecab607be4386a5668047280cbdf61c3d5fa9801c10
test "$(head -1 old-pin-failure/source)" = d96e06e20321fa9f61c73b772dc1d0294734b613
cmp proof/actual-original-r316b-overlay.diff old-pin-failure/actual-original-r316b-overlay.diff
cmp proof/actual-original-r319-overlay.diff old-pin-failure/actual-original-r319-overlay.diff
cmp proof/actual-original-r320-overlay.diff old-pin-failure/actual-original-r320-overlay.diff
printf '%s\n' 'Original all reconstructed source overlay bytes match actual archived failed pin attempt.' 
cmp crate/src/shared_bed.rs prior/actual-shared-bed.rs
cmp crate/src/lifetime/stock_hundred_planted_r210.rs prior/actual-native-field-observer.rs
cmp crate/src/species.rs prior/actual-species.rs
git apply --check "$lab/overlay.patch";git apply "$lab/overlay.patch"
printf '%s\n' 'Actual transformed source hashes, checked against exact64-hex original archived reconstruction.'
sha256sum crate/src/shared_bed.rs crate/src/species.rs crate/src/lifetime/stock_hundred_planted_r210.rs
test "$(sha256sum crate/src/shared_bed.rs|cut -d' ' -f1)" = 4270ec340d3f352d19940aa00d8054fe2b25f3ddc39711c929770ceee098223f
test "$(sha256sum crate/src/species.rs|cut -d' ' -f1)" = 3b8d05abcb10b9e73af6c18a7f1fe061a801b3170ec6caaa10e8b14abf154e69
test "$(sha256sum crate/src/lifetime/stock_hundred_planted_r210.rs|cut -d' ' -f1)" = c8ebba6a5e1c5171d43e1c5cdbb9b756ce5d9bb3174e9697104ee7880fa1eb43
git diff -- crate/src >proof/actual-research-only-overlay.diff
cp crate/src/species.rs proof/actual-species.rs
cp crate/src/lifetime/stock_hundred_planted_r210.rs proof/actual-native-field-observer.rs
cp crate/src/shared_bed.rs proof/actual-shared-bed.rs
export CARGO_TARGET_DIR="$(mktemp -d "$RUNNER_TEMP/seed-full-bed-XXXXXXXX")/target"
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
assert len(old)==203 and old<=new and new-old=={'shared_bed::r323_full_bed_egress_guard::r323_actual_full_bed_egress_preserves_existing_live_claim_and_whole_move'},(len(old),len(new),sorted(old-new),sorted(new-old))
print('All',len(old),'previous real native tests, and one actual occupied-bed egress guard, previous 22 directional controls unchanged.')
PY
grep -Fq 'R320_ACTUAL_SEED_SIDE_DETOUR cases=22 actual_whole_seed_side_moves=10 both_one_and_four_pocket=true material_identity_heat_rng_preserved=true' proof/native-full.log
grep -Fq 'R323_ACTUAL_OCCUPIED_BED_EGRESS cases=12 whole_moves=5 real_existing_claim_preserved=true' proof/native-full.log
cmp crate/Cargo.lock proof/Cargo.lock
