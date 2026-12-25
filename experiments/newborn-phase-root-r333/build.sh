#!/usr/bin/env bash
set -euo pipefail
lab=.r333-proof/experiments/newborn-phase-root-r333
src=e614268410156524599eac1d78f204b9e817d289
tree=1ee5e966ff4c34e70884cc944ecb43ce88589757
mkdir -p proof
test "$GITHUB_REPOSITORY" = SeptYagu/sandspiel;test "$GITHUB_REF" = refs/heads/dot/test-visible-seed-own-water-r292
test "$(git rev-parse HEAD)" = "$src";test "$(git rev-parse 'HEAD^{tree}')" = "$tree"
test "$(git -C .r333-proof rev-parse HEAD)" = "$GITHUB_SHA";test "$(git -C .r333-proof rev-parse HEAD^)" = 444cf5ff2acffa9b0518407fdf28fd0f1efa2e57;test -z "$(git diff --name-only)"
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
# Apply the immutable actual successful previous R330 whole-branch overlay to
# exact same public source, not a re-created approximation.
(cd prior && sha256sum --strict --check evidence.sha256)
test "$(sha256sum prior/evidence.sha256|cut -d' ' -f1)" = bd8679257b040c63027efba49c0e9e2b20db6665b4fe90c66cab863f115bd9c3
test "$(head -1 prior/source)" = 0e9adcb09b9505d8cbfc363b0fb95cefaa34ce64
test "$(sed -n '2p' prior/source)" = "$src";test "$(sed -n '3p' prior/source)" = "$tree"
test "$(sha256sum prior/sandtable-native|cut -d' ' -f1)" = 35ab3f536b07ed89d1fd9d78e8c3ac7a3a6c33e75661057504fcab709e198f24
test "$(sha256sum prior/Cargo.lock|cut -d' ' -f1)" = c7a2ba89d39d6dbcae7c84d3338554f8f1a0dba7e05ab94288f90f8b4058da88
cp prior/Cargo.lock crate/Cargo.lock;cp crate/Cargo.lock proof/Cargo.lock
rustc --version >proof/rustc.txt;cmp proof/rustc.txt prior/rustc.txt
git apply --check prior/actual-research-only-overlay.diff;git apply prior/actual-research-only-overlay.diff
cp prior/actual-native-field-observer.rs crate/src/lifetime/stock_hundred_planted_r210.rs
git diff -- crate/src >proof/actual-original-r330-overlay.diff
cmp proof/actual-original-r330-overlay.diff prior/actual-research-only-overlay.diff
cmp crate/src/shared_bed.rs prior/actual-shared-bed.rs
cmp crate/src/botany.rs prior/actual-botany.rs
cmp crate/src/species.rs prior/actual-species.rs
cmp crate/src/lifetime/stock_hundred_planted_r210.rs prior/actual-native-field-observer.rs
git apply --check "$lab/overlay.patch";git apply "$lab/overlay.patch"
sha256sum crate/src/botany.rs crate/src/shared_bed.rs crate/src/lifetime/stock_hundred_planted_r210.rs
test "$(sha256sum crate/src/botany.rs|cut -d' ' -f1)" = 9b4d5e79974adc24f67aaf18d39c14437d2712dd74b8dac0ffe8285e51809692
test "$(sha256sum crate/src/shared_bed.rs|cut -d' ' -f1)" = b0b07d2f73ef012f3e223bd54353516cbab5112c67b005a7ecf0fc888365e649
test "$(sha256sum crate/src/lifetime/stock_hundred_planted_r210.rs|cut -d' ' -f1)" = 02309eaee1b182a52a54b7f41502c455c5208f597aaf36c9842982abc721a366
cmp crate/src/species.rs prior/actual-species.rs
git diff -- crate/src >proof/actual-research-only-overlay.diff
cp crate/src/botany.rs proof/actual-botany.rs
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
assert len(old)==207 and old<=new and new-old=={'botany::r329_secondary_root_spare_mineral_guard::r333_actual_newborn_phase_only_refuses_extra_root_mineral'},(len(old),len(new),sorted(old-new),sorted(new-old))
print('All',len(old),'previous real native tests, and one actual newborn-phase-only subset guard; original paid and neutral controls unchanged.')
PY
grep -Fq 'R320_ACTUAL_SEED_SIDE_DETOUR cases=22 actual_whole_seed_side_moves=10 both_one_and_four_pocket=true material_identity_heat_rng_preserved=true' proof/native-full.log
grep -Fq 'R323_ACTUAL_OCCUPIED_BED_EGRESS cases=12 whole_moves=5 real_existing_claim_preserved=true' proof/native-full.log
cmp crate/Cargo.lock proof/Cargo.lock
grep -Fq 'R326_ACTUAL_OCCUPIED_BED_WET_DESTINATION cases=11 identical_ready_whole_moves=4 ready_alternate=1 actual_unready_route_denials=5 held_claim_material_identity_preserved=true' proof/native-full.log
grep -Fq 'R329_ACTUAL_SECONDARY_ROOT_SPARE_MINERAL cases=13 actual_paid=3 original_neutral=10 same_root_age_no_matter_or_rng_creation=true' proof/native-full.log
grep -Fq 'R330_ACTUAL_ESTABLISHED_SECONDARY_ROOT cases=6 actual_young_route_refused=2 existing_mature_old_paid=3 original_neutral=1 same_direct_transport_matter_age_rng=true' proof/native-full.log
grep -Fq 'R333_ACTUAL_NEWBORN_PHASE_ROOT cases=7 newborn_original_refusals=2 real_later_young_paid=3 original_neutral_or_mature=2 same_material_age_rng=true' proof/native-full.log
