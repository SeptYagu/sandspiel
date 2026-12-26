#!/usr/bin/env bash
set -euo pipefail
lab=.r339-proof/experiments/mite-paid-detrital-energy-r339
src=5cb81060dec156b9c3192f00fdd579b1a1d6621c
tree=826e480b79b182483c8b572a928661675d4957f6
mkdir -p proof
test "$GITHUB_REPOSITORY" = SeptYagu/sandspiel;test "$GITHUB_REF" = refs/heads/dot/test-visible-seed-own-water-r292
test "$(git rev-parse HEAD)" = "$src";test "$(git rev-parse 'HEAD^{tree}')" = "$tree"
test "$(git -C .r339-proof rev-parse HEAD)" = "$GITHUB_SHA";test "$(git -C .r339-proof rev-parse HEAD^)" = 714763bba7ce77bb1ac7152451082763f43f6ce3;test -z "$(git diff --name-only)"
printf '%s\n' "$GITHUB_SHA" "$src" "$tree" >proof/source
test "$(git hash-object crate/Cargo.toml)" = 5ac1add7877c4a4396921fcf79612f8ff25e566f
test "$(git hash-object crate/src/fauna.rs)" = 884f0bcba3d7c3d544c904dbe7b55b98d7259e63
test "$(git hash-object crate/src/lifetime.rs)" = 7db64f242ab86fe99ab4f25fad1bfa9be9e28801
test "$(git hash-object crate/src/botany.rs)" = f3218fb52fbea793df311800dd8f8703d20c2d26
test "$(git hash-object crate/src/shared_bed.rs)" = 42a6e3e1c1093708a7b7bac5e0a485023cbd2f82
# Reuse actual old R334 sealed source and native artifact, not old worlds.
(cd prior && sha256sum --strict --check evidence.sha256)
test "$(sha256sum prior/evidence.sha256|cut -d' ' -f1)" = 926b9d258c79992bca7e4d22ce7fa9cac557bd95e26ea70937a9e720202f107d
test "$(head -1 prior/source)" = 714763bba7ce77bb1ac7152451082763f43f6ce3
test "$(sed -n '2p' prior/source)" = "$src";test "$(sed -n '3p' prior/source)" = "$tree"
test "$(sha256sum prior/sandtable-native|cut -d' ' -f1)" = 5045337940fbb19d82e5f27cae5077c748df6a9e735bf95ddc2adac0bf692ee5
cp prior/Cargo.lock crate/Cargo.lock;cp crate/Cargo.lock proof/Cargo.lock
rustc --version | tee proof/rustc.txt;cmp proof/rustc.txt prior/rustc.txt
git apply --check prior/actual-research-only-overlay.diff;git apply prior/actual-research-only-overlay.diff
git diff -- crate/src >proof/actual-original-r334-overlay.diff
cmp proof/actual-original-r334-overlay.diff prior/actual-research-only-overlay.diff
mkdir -p crate/src/fauna crate/src/lifetime
cp prior/mite_window_observation.rs crate/src/fauna/mite_window_observation.rs
cp prior/mite_founder_window_diagnosis.rs crate/src/lifetime/mite_founder_window_diagnosis.rs
cmp crate/src/fauna.rs prior/fauna.rs
cmp crate/src/lifetime.rs prior/lifetime.rs
test "$(sha256sum crate/src/fauna.rs|cut -d' ' -f1)" = e216218430fa0bd4e366701d4640d5b94d949216301ca225b4d798187a621847
test "$(sha256sum crate/src/lifetime.rs|cut -d' ' -f1)" = b17b0eaba51d1d374f6be1f7fa944d1517eef262e34d5c1b571c53c696f2c443
test "$(sha256sum crate/src/fauna/mite_window_observation.rs|cut -d' ' -f1)" = 85300a27d037c506152e81e5874746ba99edbbcf781ae78a8ca8b0fac0e078f6
test "$(sha256sum crate/src/lifetime/mite_founder_window_diagnosis.rs|cut -d' ' -f1)" = 8996847349b6d0187eb695784f5873214fa757fafff39fb1c13aa5870f32ad3e
git apply --check "$lab/overlay.patch";git apply "$lab/overlay.patch"
test "$(sha256sum crate/src/fauna.rs|cut -d' ' -f1)" = 03e960726b97f1749ca185fd348e07248b060a1da220cff7bde8c156f5adfad4
test "$(sha256sum crate/src/lifetime.rs|cut -d' ' -f1)" = 23584f997f434bc1ab9ff93633c0eb6d100b6f2c6945d885838fa26d2be2fe70
test "$(sha256sum crate/src/fauna/mite_window_observation.rs|cut -d' ' -f1)" = 0e0c4a83d4fcdc0df88fcae31377c6f9d18f0180434d102357f8f1294eb998aa
test "$(sha256sum crate/src/lifetime/mite_founder_window_diagnosis.rs|cut -d' ' -f1)" = e6949d254eff73d27b9ec47bc40bc89e06475e3b256cbb242a4730e337e88acc
git diff -- crate/src >proof/actual-research-only-overlay.diff
cp crate/src/fauna.rs crate/src/lifetime.rs crate/src/fauna/mite_window_observation.rs crate/src/lifetime/mite_founder_window_diagnosis.rs proof/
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
assert len(old)==204 and old<=new and new-old=={'fauna::r339_actual_detrital_decay_pays_energy_and_only_real_spare_mineral'},(len(old),len(new),sorted(old-new),sorted(new-old));print('All',len(old),'old actual earlier tests and exact old near-brood plus new paid detrital physical guard.')
PY
cmp crate/Cargo.lock proof/Cargo.lock
grep -Fq 'R327_ACTUAL_EARLIER_DETRITAL_N pairs=480 due_payments_unchanged=48 actual_early_paid_no_immediate_birth=48 neutral_controls=384 actual_material_energy_rng_preserved=true' proof/native-full.log
grep -Fq 'ACTUAL_MITE_METABOLIC_PAYMENT pairs=384 finite_one_unit=48 genuine_exhaustion_deferred=48' proof/native-full.log
grep -Fq 'R331_ACTUAL_EARLIER_N_LOWER_DEMAND_COMBINATION cases=288 threshold_real_joint_pay=48 ordinary_earlier_pay=48 negative_or_original_192=true no_immediate_brood_and_material_rng_preserved=true' proof/native-full.log
grep -Fq 'R334_ACTUAL_NEAR_BROOD_MINERAL cases=384 actual_due_or_near_paid=144 actual_far_route_refused=96 neutral=144 true_same_material_age_rng=true' proof/native-full.log
grep -Fq 'R339_ACTUAL_PAID_DETRITAL_ENERGY cases=672 paid=288 real_spare_n=144 neutral=384 decay_and_wn_closed=true native_full_update_real=true' proof/native-full.log
