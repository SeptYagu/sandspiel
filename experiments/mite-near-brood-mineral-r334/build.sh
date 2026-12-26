#!/usr/bin/env bash
set -euo pipefail
lab=.r334-proof/experiments/mite-near-brood-mineral-r334
src=5cb81060dec156b9c3192f00fdd579b1a1d6621c
tree=826e480b79b182483c8b572a928661675d4957f6
mkdir -p proof
test "$GITHUB_REPOSITORY" = SeptYagu/sandspiel;test "$GITHUB_REF" = refs/heads/dot/test-visible-seed-own-water-r292
test "$(git rev-parse HEAD)" = "$src";test "$(git rev-parse 'HEAD^{tree}')" = "$tree"
test "$(git -C .r334-proof rev-parse HEAD)" = "$GITHUB_SHA";test "$(git -C .r334-proof rev-parse HEAD^)" = 6d40719ea380c8952b66abace943d1b4728946e8;test -z "$(git diff --name-only)"
printf '%s\n' "$GITHUB_SHA" "$src" "$tree" >proof/source
test "$(git hash-object crate/Cargo.toml)" = 5ac1add7877c4a4396921fcf79612f8ff25e566f
test "$(git hash-object crate/src/fauna.rs)" = 884f0bcba3d7c3d544c904dbe7b55b98d7259e63
test "$(git hash-object crate/src/lifetime.rs)" = 7db64f242ab86fe99ab4f25fad1bfa9be9e28801
test "$(git hash-object crate/src/botany.rs)" = f3218fb52fbea793df311800dd8f8703d20c2d26
test "$(git hash-object crate/src/shared_bed.rs)" = 42a6e3e1c1093708a7b7bac5e0a485023cbd2f82
# Reconstruct exactly the previous actual official R331b test-only engine
# from its sealed raw artifact, with no prior world rerun.
(cd prior && sha256sum --strict --check evidence.sha256)
test "$(sha256sum prior/evidence.sha256|cut -d' ' -f1)" = b142af517c76268d301cff958861eaf91708ef7462b28243f8acb33354cccf1d
test "$(head -1 prior/source)" = 444cf5ff2acffa9b0518407fdf28fd0f1efa2e57
test "$(sed -n '2p' prior/source)" = "$src";test "$(sed -n '3p' prior/source)" = "$tree"
test "$(sha256sum prior/sandtable-native|cut -d' ' -f1)" = eacd1119743c2d73d37924d0f5aaeffa9d364512c260a04401e23fc07ffb6423
cp prior/Cargo.lock crate/Cargo.lock;cp crate/Cargo.lock proof/Cargo.lock
rustc --version | tee proof/rustc.txt;cmp proof/rustc.txt prior/rustc.txt
git apply --check prior/actual-research-only-overlay.diff;git apply prior/actual-research-only-overlay.diff
git diff -- crate/src >proof/actual-original-r331b-overlay.diff
cmp proof/actual-original-r331b-overlay.diff prior/actual-research-only-overlay.diff
mkdir -p crate/src/fauna crate/src/lifetime
cp prior/mite_window_observation.rs crate/src/fauna/mite_window_observation.rs
cp prior/mite_founder_window_diagnosis.rs crate/src/lifetime/mite_founder_window_diagnosis.rs
sha256sum crate/src/{fauna.rs,lifetime.rs,botany.rs,shared_bed.rs,fauna/mite_window_observation.rs,lifetime/mite_founder_window_diagnosis.rs}
test "$(sha256sum crate/src/fauna.rs|cut -d' ' -f1)" = b4915fbad21797a2de07f398f282d8c9cb67f9ab1240f7dfc5104f7cf5b31ff5
test "$(sha256sum crate/src/lifetime.rs|cut -d' ' -f1)" = 0983ea154838a122c9f2963402ac4910dab54746d6819ef020110a1d302f57ff
test "$(sha256sum crate/src/fauna/mite_window_observation.rs|cut -d' ' -f1)" = 16531140695018a23b9475efcdefbdd03c97e977f30c3ab194b0617219943d51
test "$(sha256sum crate/src/lifetime/mite_founder_window_diagnosis.rs|cut -d' ' -f1)" = f2d3fc30c37ef7c7785440801ae3c4d433a02ca4ecc34506c77ca7f9f4cab5a7
test "$(sha256sum crate/src/botany.rs|cut -d' ' -f1)" = d3506ee40ad835e9db66b1f2515d1cb761aabef118ee2bb72f8f2b4848b02f5a
test "$(sha256sum crate/src/shared_bed.rs|cut -d' ' -f1)" = 38ee953cd49ececf528cb7b783234d4be15f5d8af21364c14261d4607c162f67
git apply --check "$lab/overlay.patch";git apply "$lab/overlay.patch"
test "$(sha256sum crate/src/fauna.rs|cut -d' ' -f1)" = e216218430fa0bd4e366701d4640d5b94d949216301ca225b4d798187a621847
test "$(sha256sum crate/src/lifetime.rs|cut -d' ' -f1)" = b17b0eaba51d1d374f6be1f7fa944d1517eef262e34d5c1b571c53c696f2c443
test "$(sha256sum crate/src/fauna/mite_window_observation.rs|cut -d' ' -f1)" = 85300a27d037c506152e81e5874746ba99edbbcf781ae78a8ca8b0fac0e078f6
test "$(sha256sum crate/src/lifetime/mite_founder_window_diagnosis.rs|cut -d' ' -f1)" = 8996847349b6d0187eb695784f5873214fa757fafff39fb1c13aa5870f32ad3e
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
assert len(old)==203 and old<=new and new-old=={'fauna::r334_actual_paid_mineral_within_existing_one_maintenance_interval'},(len(old),len(new),sorted(old-new),sorted(new-old));print('All',len(old),'old actual earlier tests and exact lower-demand plus new combination guard.')
PY
cmp crate/Cargo.lock proof/Cargo.lock
grep -Fq 'R327_ACTUAL_EARLIER_DETRITAL_N pairs=480 due_payments_unchanged=48 actual_early_paid_no_immediate_birth=48 neutral_controls=384 actual_material_energy_rng_preserved=true' proof/native-full.log
grep -Fq 'ACTUAL_MITE_METABOLIC_PAYMENT pairs=384 finite_one_unit=48 genuine_exhaustion_deferred=48' proof/native-full.log
grep -Fq 'R331_ACTUAL_EARLIER_N_LOWER_DEMAND_COMBINATION cases=288 threshold_real_joint_pay=48 ordinary_earlier_pay=48 negative_or_original_192=true no_immediate_brood_and_material_rng_preserved=true' proof/native-full.log
grep -Fq 'R334_ACTUAL_NEAR_BROOD_MINERAL cases=384 actual_due_or_near_paid=144 actual_far_route_refused=96 neutral=144 true_same_material_age_rng=true' proof/native-full.log
