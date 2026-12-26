#!/usr/bin/env bash
set -euo pipefail
lab=.r353-proof/experiments/mite-selected-seed-priority-r353
src=5cb81060dec156b9c3192f00fdd579b1a1d6621c
tree=826e480b79b182483c8b572a928661675d4957f6
mkdir -p proof
test "$GITHUB_REPOSITORY" = SeptYagu/sandspiel;test "$GITHUB_REF" = refs/heads/dot/test-visible-seed-own-water-r292
test "$(git rev-parse HEAD)" = "$src";test "$(git rev-parse 'HEAD^{tree}')" = "$tree"
test "$(git -C .r353-proof rev-parse HEAD)" = "$GITHUB_SHA";test "$(git -C .r353-proof rev-parse HEAD^)" = 42d0b8b7a08820b9db720222b2ada7b614c1cb9a;test -z "$(git diff --name-only)"
printf '%s\n' "$GITHUB_SHA" "$src" "$tree" >proof/source
test "$(git hash-object crate/Cargo.toml)" = 5ac1add7877c4a4396921fcf79612f8ff25e566f
test "$(git hash-object crate/src/fauna.rs)" = 884f0bcba3d7c3d544c904dbe7b55b98d7259e63
test "$(git hash-object crate/src/lifetime.rs)" = 7db64f242ab86fe99ab4f25fad1bfa9be9e28801
test "$(git hash-object crate/src/botany.rs)" = f3218fb52fbea793df311800dd8f8703d20c2d26
test "$(git hash-object crate/src/shared_bed.rs)" = 42a6e3e1c1093708a7b7bac5e0a485023cbd2f82
# Reconstruct exactly the actual R352 physical source and sealed native records.
(cd prior && sha256sum --strict --check evidence.sha256)
test "$(sha256sum prior/evidence.sha256|cut -d' ' -f1)" = bcc2e802b9310af44531983e6a558b75c9c470d4de9fab1ae56bd88086784cec
test "$(head -1 prior/source)" = 42d0b8b7a08820b9db720222b2ada7b614c1cb9a
test "$(sed -n '2p' prior/source)" = "$src";test "$(sed -n '3p' prior/source)" = "$tree"
test "$(sha256sum prior/sandtable-native|cut -d' ' -f1)" = b450203502dc85b17b4cb31246eabd353133f730a2e5e06dda084f3d8f189a70
cp prior/Cargo.lock crate/Cargo.lock;cp crate/Cargo.lock proof/Cargo.lock
rustc --version | tee proof/rustc.txt;cmp proof/rustc.txt prior/rustc.txt
git apply --check prior/actual-research-only-overlay.diff;git apply prior/actual-research-only-overlay.diff
git diff -- crate/src >proof/actual-original-r352-overlay.diff
cmp proof/actual-original-r352-overlay.diff prior/actual-research-only-overlay.diff
mkdir -p crate/src/fauna crate/src/lifetime
cp prior/mite_window_observation.rs crate/src/fauna/mite_window_observation.rs
cp prior/mite_founder_window_diagnosis.rs crate/src/lifetime/mite_founder_window_diagnosis.rs
cmp crate/src/fauna.rs prior/fauna.rs;cmp crate/src/lifetime.rs prior/lifetime.rs;cmp crate/src/botany.rs prior/botany.rs
test "$(sha256sum crate/src/botany.rs|cut -d' ' -f1)" = d3506ee40ad835e9db66b1f2515d1cb761aabef118ee2bb72f8f2b4848b02f5a
test "$(sha256sum crate/src/fauna.rs|cut -d' ' -f1)" = 8d9e1ac9d2c41c5763b8266c2dd7a32e618f4eb2b0d19415d1eed7bbcf7d6e93
test "$(sha256sum crate/src/lifetime.rs|cut -d' ' -f1)" = 2cf3b165b3fbfd17b2225b5721c87871f3ef28e24694952d72f2ec37d76e0389
test "$(sha256sum crate/src/fauna/mite_window_observation.rs|cut -d' ' -f1)" = e850f5c3e7133f488774e6b68e69b153bcfad56550a41303adc08bb6c7d37dca
test "$(sha256sum crate/src/lifetime/mite_founder_window_diagnosis.rs|cut -d' ' -f1)" = 5d750b70acd392ac969d6dbb577c2a3d1c4679ab02cd4e4cb5f5f75ad5eb6790
git apply --check "$lab/overlay.patch";git apply "$lab/overlay.patch"
test "$(sha256sum crate/src/botany.rs|cut -d' ' -f1)" = d3506ee40ad835e9db66b1f2515d1cb761aabef118ee2bb72f8f2b4848b02f5a
test "$(sha256sum crate/src/fauna/mite_window_observation.rs|cut -d' ' -f1)" = e850f5c3e7133f488774e6b68e69b153bcfad56550a41303adc08bb6c7d37dca
test "$(sha256sum crate/src/fauna.rs|cut -d' ' -f1)" = 08bfb5fa0f1eab21cf0c67f8f2cecd006427ff103739f59730b6d3f326ff10f4
test "$(sha256sum crate/src/lifetime.rs|cut -d' ' -f1)" = ef9b53ccb72fc78fabaf1e6e116c350200c92bfee5f066398c90411b4a75a639
test "$(sha256sum crate/src/lifetime/mite_founder_window_diagnosis.rs|cut -d' ' -f1)" = 15911452ba1196a1373c10e694171991136d13c8d7d550baa88af7b5cec7c523
git diff -- crate/src >proof/actual-research-only-overlay.diff
cp crate/src/fauna.rs crate/src/lifetime.rs crate/src/botany.rs crate/src/fauna/mite_window_observation.rs crate/src/lifetime/mite_founder_window_diagnosis.rs proof/
export CARGO_TARGET_DIR="$(mktemp -d "$RUNNER_TEMP/mite-window-XXXXXXXX")/target"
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
cp "$bin" proof/sandtable-native;sha256sum proof/sandtable-native | cut -d' ' -f1 >proof/binary.sha256
proof/sandtable-native --show-output --test-threads=1 >proof/native-full.log 2>&1 || { tail -150 proof/native-full.log;exit 1; }
grep -E '^test result: ok\.[ ]+[0-9]+ passed; 0 failed;' proof/native-full.log
python3 - <<'PY'
import re
def passed(p):return set(re.findall(r'^test (\S+) \.\.\. ok$',open(p).read(),re.M))
old=passed('prior/native-full.log');new=passed('proof/native-full.log')
assert len(old)==209 and old<=new and new-old=={'fauna::r353_actual_selected_seed_appetite_priority_boundaries'},(len(old),len(new),sorted(old-new),sorted(new-old));print('All',len(old),'old actual earlier tests and old actual paid physical controls plus independently selected first-seed priority guard.')
PY
cmp crate/Cargo.lock proof/Cargo.lock
grep -Fq 'R327_ACTUAL_EARLIER_DETRITAL_N pairs=480 due_payments_unchanged=48 actual_early_paid_no_immediate_birth=48 neutral_controls=384 actual_material_energy_rng_preserved=true' proof/native-full.log
grep -Fq 'ACTUAL_MITE_METABOLIC_PAYMENT pairs=384 finite_one_unit=48 genuine_exhaustion_deferred=48' proof/native-full.log
grep -Fq 'R331_ACTUAL_EARLIER_N_LOWER_DEMAND_COMBINATION cases=288 threshold_real_joint_pay=48 ordinary_earlier_pay=48 negative_or_original_192=true no_immediate_brood_and_material_rng_preserved=true' proof/native-full.log
grep -Fq 'R334_ACTUAL_NEAR_BROOD_MINERAL cases=384 actual_due_or_near_paid=144 actual_far_route_refused=96 neutral=144 true_same_material_age_rng=true' proof/native-full.log
grep -Fq 'R339_ACTUAL_PAID_DETRITAL_ENERGY cases=672 paid=288 real_spare_n=144 neutral=384 decay_and_wn_closed=true native_full_update_real=true' proof/native-full.log
grep -Fq 'R344_ACTUAL_ISOLATED_LAST_ORGANIC_N pairs=672 new_true_last_n=96 original_spare_same=48 neutral=528 direct_material_heat_birth_rng_preserved=true actual_native_full_update_paid=true' proof/native-full.log
grep -Fq 'R348_ACTUAL_LOW_PLANT_GRAZE pairs=624 paid=192 neutral=432 true_mineral_water_identity_and_paid_energy=true' proof/native-full.log
grep -Fq 'R348 actual distinct native movement meal fixtures=' proof/native-full.log
grep -Fq 'R351_ACTUAL_RESOURCE_READY_APPETITE pairs=960 actual_near_skips=48 actual_broad_skips=96 original_neutral=816 real_material_and_identity_closed=true' proof/native-full.log
grep -Eq 'R352_ACTUAL_SINGLE_MINERAL_APPETITE triples=1056 actual_restored_one_mineral_meals=144 previous_spare_mineral_appetite_preserved=240 due_one_mineral_priority_preserved=96 original_neutral=576 actual_due_broods_unchanged=[1-9][0-9]* true_material_identity_and_neutral_rng_closed=true' proof/native-full.log
grep -Eq 'R353_ACTUAL_SELECTED_SEED_APPETITE triples=1152 actual_seed_preserved=240 unchanged_other=816 actual_mixed_seed_first=[1-9][0-9]* actual_mixed_plant_first_unchanged=[1-9][0-9]* true_material_identity_and_neutral_rng_closed=true' proof/native-full.log
