#!/usr/bin/env bash
set -euo pipefail
lab=.r344-proof/experiments/mite-isolated-last-organic-r344
src=5cb81060dec156b9c3192f00fdd579b1a1d6621c
tree=826e480b79b182483c8b572a928661675d4957f6
mkdir -p proof
test "$GITHUB_REPOSITORY" = SeptYagu/sandspiel;test "$GITHUB_REF" = refs/heads/dot/test-visible-seed-own-water-r292
test "$(git rev-parse HEAD)" = "$src";test "$(git rev-parse 'HEAD^{tree}')" = "$tree"
test "$(git -C .r344-proof rev-parse HEAD)" = "$GITHUB_SHA";test "$(git -C .r344-proof rev-parse HEAD^)" = ac2b0af975c8f711f2262b961b7391d7e9bba2fc;test -z "$(git diff --name-only)"
printf '%s\n' "$GITHUB_SHA" "$src" "$tree" >proof/source
test "$(git hash-object crate/Cargo.toml)" = 5ac1add7877c4a4396921fcf79612f8ff25e566f
test "$(git hash-object crate/src/fauna.rs)" = 884f0bcba3d7c3d544c904dbe7b55b98d7259e63
test "$(git hash-object crate/src/lifetime.rs)" = 7db64f242ab86fe99ab4f25fad1bfa9be9e28801
test "$(git hash-object crate/src/botany.rs)" = f3218fb52fbea793df311800dd8f8703d20c2d26
test "$(git hash-object crate/src/shared_bed.rs)" = 42a6e3e1c1093708a7b7bac5e0a485023cbd2f82
# Reuse actual old R339 sealed source and native artifact, not old worlds.
(cd prior && sha256sum --strict --check evidence.sha256)
test "$(sha256sum prior/evidence.sha256|cut -d' ' -f1)" = 5d63127db7970fc40c7f95c53927c03bb1214b24a1e79d397396f82da0925073
test "$(head -1 prior/source)" = e533ba9a51024782800c54130921972715a3ae8e
test "$(sed -n '2p' prior/source)" = "$src";test "$(sed -n '3p' prior/source)" = "$tree"
test "$(sha256sum prior/sandtable-native|cut -d' ' -f1)" = 0482ab519dd696a164f79f5af3295a926f818e320ad334501ac8735f330bbef2
cp prior/Cargo.lock crate/Cargo.lock;cp crate/Cargo.lock proof/Cargo.lock
rustc --version | tee proof/rustc.txt;cmp proof/rustc.txt prior/rustc.txt
git apply --check prior/actual-research-only-overlay.diff;git apply prior/actual-research-only-overlay.diff
git diff -- crate/src >proof/actual-original-r339-overlay.diff
cmp proof/actual-original-r339-overlay.diff prior/actual-research-only-overlay.diff
mkdir -p crate/src/fauna crate/src/lifetime
cp prior/mite_window_observation.rs crate/src/fauna/mite_window_observation.rs
cp prior/mite_founder_window_diagnosis.rs crate/src/lifetime/mite_founder_window_diagnosis.rs
cmp crate/src/fauna.rs prior/fauna.rs
cmp crate/src/lifetime.rs prior/lifetime.rs
test "$(sha256sum crate/src/fauna.rs|cut -d' ' -f1)" = 03e960726b97f1749ca185fd348e07248b060a1da220cff7bde8c156f5adfad4
test "$(sha256sum crate/src/lifetime.rs|cut -d' ' -f1)" = 23584f997f434bc1ab9ff93633c0eb6d100b6f2c6945d885838fa26d2be2fe70
test "$(sha256sum crate/src/fauna/mite_window_observation.rs|cut -d' ' -f1)" = 0e0c4a83d4fcdc0df88fcae31377c6f9d18f0180434d102357f8f1294eb998aa
test "$(sha256sum crate/src/lifetime/mite_founder_window_diagnosis.rs|cut -d' ' -f1)" = e6949d254eff73d27b9ec47bc40bc89e06475e3b256cbb242a4730e337e88acc
git apply --check "$lab/overlay.patch";git apply "$lab/overlay.patch"
test "$(sha256sum crate/src/fauna.rs|cut -d' ' -f1)" = a9db5d820ec0de7f6071d23bcfb161d8d7b6744151f87c85c9083753027a985b
test "$(sha256sum crate/src/lifetime.rs|cut -d' ' -f1)" = feed2cd29aeaed2799069b674531e316b2dcb8602dae32c1e0d9e83c37370a35
test "$(sha256sum crate/src/fauna/mite_window_observation.rs|cut -d' ' -f1)" = 96cad3006a2be4bec049e21c9d723101210e8bf94841c73ea790bf84453b5917
test "$(sha256sum crate/src/lifetime/mite_founder_window_diagnosis.rs|cut -d' ' -f1)" = 8a3c9b538c96b86fe76fab2ef556eb65f7d5ecd32a212e1d3baf473e65c2ab72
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
assert len(old)==205 and old<=new and new-old=={'fauna::r344_actual_isolated_lone_litter_n_only_near_paid_reproduction'},(len(old),len(new),sorted(old-new),sorted(new-old));print('All',len(old),'old actual earlier tests and exact old near-brood plus new paid detrital physical guard.')
PY
cmp crate/Cargo.lock proof/Cargo.lock
grep -Fq 'R327_ACTUAL_EARLIER_DETRITAL_N pairs=480 due_payments_unchanged=48 actual_early_paid_no_immediate_birth=48 neutral_controls=384 actual_material_energy_rng_preserved=true' proof/native-full.log
grep -Fq 'ACTUAL_MITE_METABOLIC_PAYMENT pairs=384 finite_one_unit=48 genuine_exhaustion_deferred=48' proof/native-full.log
grep -Fq 'R331_ACTUAL_EARLIER_N_LOWER_DEMAND_COMBINATION cases=288 threshold_real_joint_pay=48 ordinary_earlier_pay=48 negative_or_original_192=true no_immediate_brood_and_material_rng_preserved=true' proof/native-full.log
grep -Fq 'R334_ACTUAL_NEAR_BROOD_MINERAL cases=384 actual_due_or_near_paid=144 actual_far_route_refused=96 neutral=144 true_same_material_age_rng=true' proof/native-full.log
grep -Fq 'R339_ACTUAL_PAID_DETRITAL_ENERGY cases=672 paid=288 real_spare_n=144 neutral=384 decay_and_wn_closed=true native_full_update_real=true' proof/native-full.log
grep -Fq 'R344_ACTUAL_ISOLATED_LAST_ORGANIC_N pairs=672 new_true_last_n=96 original_spare_same=48 neutral=528 direct_material_heat_birth_rng_preserved=true actual_native_full_update_paid=true' proof/native-full.log
