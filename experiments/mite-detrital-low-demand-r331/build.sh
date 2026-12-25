#!/usr/bin/env bash
set -euo pipefail
lab=.r331-proof/experiments/mite-detrital-low-demand-r331
src=5cb81060dec156b9c3192f00fdd579b1a1d6621c
tree=826e480b79b182483c8b572a928661675d4957f6
mkdir -p proof
test "$GITHUB_REPOSITORY" = SeptYagu/sandspiel;test "$GITHUB_REF" = refs/heads/dot/test-visible-seed-own-water-r292
test "$(git rev-parse HEAD)" = "$src";test "$(git rev-parse 'HEAD^{tree}')" = "$tree"
test "$(git -C .r331-proof rev-parse HEAD)" = "$GITHUB_SHA";test "$(git -C .r331-proof rev-parse HEAD^)" = 4048127405ab59501e08b478c6054e901cf9f2c6;test -z "$(git diff --name-only)"
printf '%s\n' "$GITHUB_SHA" "$src" "$tree" >proof/source
test "$(git hash-object crate/Cargo.toml)" = 5ac1add7877c4a4396921fcf79612f8ff25e566f
test "$(git hash-object crate/src/fauna.rs)" = 884f0bcba3d7c3d544c904dbe7b55b98d7259e63
test "$(git hash-object crate/src/lifetime.rs)" = 7db64f242ab86fe99ab4f25fad1bfa9be9e28801
test "$(git hash-object crate/src/botany.rs)" = f3218fb52fbea793df311800dd8f8703d20c2d26
test "$(git hash-object crate/src/shared_bed.rs)" = 42a6e3e1c1093708a7b7bac5e0a485023cbd2f82
# Reconstruct exactly the previous actual official R318 test-only engine
# from its sealed raw artifact, with no prior world rerun.
(cd prior && sha256sum --strict --check evidence.sha256)
(cd prior-early && sha256sum --strict --check evidence.sha256)
test "$(head -1 prior-early/source)" = 74cb67b6d79be47b86ef20761bcd406f54401b65
test "$(sha256sum prior-early/evidence.sha256|cut -d' ' -f1)" = 7aeb280e93007255862a2701ff15e1d83dbc6ffd7539dc86c56f4ed2025f8b2e
test "$(sha256sum prior-early/sandtable-native|cut -d' ' -f1)" = f9fe8e3646b8f4c8ddaedba873818681475b947ba9dbff033357e4af6401edfb
test "$(sha256sum prior/evidence.sha256|cut -d' ' -f1)" = fb24334f4732df6504b80d4f7c702154e1cc531753fd4f0ae819633bf1b94dc6
test "$(head -1 prior/source)" = 46db9c6c6685deaecedd390e95121940971b0a9d
test "$(sed -n '2p' prior/source)" = "$src";test "$(sed -n '3p' prior/source)" = "$tree"
test "$(sha256sum prior/sandtable-native|cut -d' ' -f1)" = b161bca27349dbd285feaad0ba452c4757fb1c81c53b1a79596740df25b86392
cp prior/Cargo.lock crate/Cargo.lock;cp crate/Cargo.lock proof/Cargo.lock
rustc --version | tee proof/rustc.txt;cmp proof/rustc.txt prior/rustc.txt
git apply --check prior/test-only-instrument.diff;git apply prior/test-only-instrument.diff
git diff -- crate/src >proof/actual-original-r318-overlay.diff
cmp proof/actual-original-r318-overlay.diff prior/test-only-instrument.diff
mkdir -p crate/src/fauna crate/src/lifetime
cp prior/mite_window_observation.rs crate/src/fauna/mite_window_observation.rs
cp prior/mite_founder_window_diagnosis.rs crate/src/lifetime/mite_founder_window_diagnosis.rs
sha256sum crate/src/{fauna.rs,lifetime.rs,botany.rs,shared_bed.rs,fauna/mite_window_observation.rs,lifetime/mite_founder_window_diagnosis.rs}
test "$(sha256sum crate/src/fauna.rs|cut -d' ' -f1)" = c033427e19cbad56e0034ef4f9ad64a0dd189814c701eeaf5be4d1f96fc61e87
test "$(sha256sum crate/src/lifetime.rs|cut -d' ' -f1)" = f2282fffc0d853a1cc03585dec1ff5ebccfb887102d3572454eace0a18e0a695
test "$(sha256sum crate/src/fauna/mite_window_observation.rs|cut -d' ' -f1)" = 2c8a8378fff150318989e6c8992fcf8b0e582987caa878ecda4fe8fae09050db
test "$(sha256sum crate/src/lifetime/mite_founder_window_diagnosis.rs|cut -d' ' -f1)" = d39fd3ffb5dd9ad2a8101488a051f0ada62bf4f8d744603f1cfec63a5b79082c
test "$(sha256sum crate/src/botany.rs|cut -d' ' -f1)" = d3506ee40ad835e9db66b1f2515d1cb761aabef118ee2bb72f8f2b4848b02f5a
test "$(sha256sum crate/src/shared_bed.rs|cut -d' ' -f1)" = 38ee953cd49ececf528cb7b783234d4be15f5d8af21364c14261d4607c162f67
git apply --check "$lab/overlay.patch";git apply "$lab/overlay.patch"
test "$(sha256sum crate/src/fauna.rs|cut -d' ' -f1)" = b4915fbad21797a2de07f398f282d8c9cb67f9ab1240f7dfc5104f7cf5b31ff5
test "$(sha256sum crate/src/lifetime.rs|cut -d' ' -f1)" = 0983ea154838a122c9f2963402ac4910dab54746d6819ef020110a1d302f57ff
test "$(sha256sum crate/src/fauna/mite_window_observation.rs|cut -d' ' -f1)" = 16531140695018a23b9475efcdefbdd03c97e977f30c3ab194b0617219943d51
test "$(sha256sum crate/src/lifetime/mite_founder_window_diagnosis.rs|cut -d' ' -f1)" = f2d3fc30c37ef7c7785440801ae3c4d433a02ca4ecc34506c77ca7f9f4cab5a7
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
old=passed('prior-early/native-full.log');new=passed('proof/native-full.log')
assert len(old)==201 and old<=new and new-old=={'fauna::actual_mild_hydrated_mite_cost_reduction_is_a_real_single_payment','fauna::r331_actual_combination_of_earlier_paid_mineral_and_single_real_demand_debit'},(len(old),len(new),sorted(old-new),sorted(new-old));print('All',len(old),'old actual earlier tests and exact lower-demand plus new combination guard.')
PY
cmp crate/Cargo.lock proof/Cargo.lock
grep -Fq 'R327_ACTUAL_EARLIER_DETRITAL_N pairs=480 due_payments_unchanged=48 actual_early_paid_no_immediate_birth=48 neutral_controls=384 actual_material_energy_rng_preserved=true' proof/native-full.log
grep -Fq 'ACTUAL_MITE_METABOLIC_PAYMENT pairs=384 finite_one_unit=48 genuine_exhaustion_deferred=48' proof/native-full.log
grep -Fq 'R331_ACTUAL_EARLIER_N_LOWER_DEMAND_COMBINATION cases=288 threshold_real_joint_pay=48 ordinary_earlier_pay=48 negative_or_original_192=true no_immediate_brood_and_material_rng_preserved=true' proof/native-full.log
