#!/usr/bin/env bash
set -euo pipefail
lab=.r327-proof/experiments/mite-detrital-early-r327
src=5cb81060dec156b9c3192f00fdd579b1a1d6621c
tree=826e480b79b182483c8b572a928661675d4957f6
mkdir -p proof
test "$GITHUB_REPOSITORY" = SeptYagu/sandspiel;test "$GITHUB_REF" = refs/heads/dot/test-visible-seed-own-water-r292
test "$(git rev-parse HEAD)" = "$src";test "$(git rev-parse 'HEAD^{tree}')" = "$tree"
test "$(git -C .r327-proof rev-parse HEAD)" = "$GITHUB_SHA";test "$(git -C .r327-proof rev-parse HEAD^)" = 3c071cd7060dce8f6b7571c05fecf989f8451612;test -z "$(git diff --name-only)"
printf '%s\n' "$GITHUB_SHA" "$src" "$tree" >proof/source
test "$(git hash-object crate/Cargo.toml)" = 5ac1add7877c4a4396921fcf79612f8ff25e566f
test "$(git hash-object crate/src/fauna.rs)" = 884f0bcba3d7c3d544c904dbe7b55b98d7259e63
test "$(git hash-object crate/src/lifetime.rs)" = 7db64f242ab86fe99ab4f25fad1bfa9be9e28801
test "$(git hash-object crate/src/botany.rs)" = f3218fb52fbea793df311800dd8f8703d20c2d26
test "$(git hash-object crate/src/shared_bed.rs)" = 42a6e3e1c1093708a7b7bac5e0a485023cbd2f82
# Reconstruct exactly the previous actual official R313 test-only engine
# from its sealed raw artifact, with no prior world rerun.
(cd prior && sha256sum --strict --check evidence.sha256)
test "$(sha256sum prior/evidence.sha256|cut -d' ' -f1)" = 2734116c808ad08ae91c86d1f351772d2987e70a9eb5d681d49bea112b5409c5
test "$(head -1 prior/source)" = 269b527b38e57e8a1a84acc81371290914c13ecf
test "$(sed -n '2p' prior/source)" = "$src";test "$(sed -n '3p' prior/source)" = "$tree"
test "$(sha256sum prior/sandtable-native|cut -d' ' -f1)" = 00ad0aeb601c31c33f2995d919c65c8bfbe8d877e54f11044f2f6c6e2662a5a3
cmp crate/src/fauna.rs prior/fauna.rs;cmp crate/src/lifetime.rs prior/lifetime.rs;cmp crate/src/botany.rs prior/botany.rs;cmp crate/src/shared_bed.rs prior/shared_bed.rs
cp prior/Cargo.lock crate/Cargo.lock;cp crate/Cargo.lock proof/Cargo.lock
rustc --version | tee proof/rustc.txt;cmp proof/rustc.txt prior/rustc.txt
git apply --check prior/test-only-instrument.diff;git apply prior/test-only-instrument.diff
git diff -- crate/src >proof/actual-original-r313-overlay.diff
cmp proof/actual-original-r313-overlay.diff prior/test-only-instrument.diff
mkdir -p crate/src/fauna crate/src/lifetime
cp prior/mite_window_observation.rs crate/src/fauna/mite_window_observation.rs
cp prior/mite_founder_window_diagnosis.rs crate/src/lifetime/mite_founder_window_diagnosis.rs
test "$(sha256sum crate/src/fauna.rs|cut -d' ' -f1)" = b2f3e03deb574a08011d9fb88ac4fbe26f9b65ed1c604f6374a31e16fccd7006
test "$(sha256sum crate/src/lifetime.rs|cut -d' ' -f1)" = 684810ddf200bf1e0c4e596d582ad7da845ac2c89168e2f5421b9fce66ca05f2
test "$(sha256sum crate/src/fauna/mite_window_observation.rs|cut -d' ' -f1)" = ad518029d65c678249e746f37f8e7ef0bcbfec150abdb08ff6d9a410999cc0a1
test "$(sha256sum crate/src/lifetime/mite_founder_window_diagnosis.rs|cut -d' ' -f1)" = 6dd09ba114e7e15cfc290b056613dd1af2f59b74dd964b3f4fa50819e58a1401
git apply --check "$lab/overlay.patch";git apply "$lab/overlay.patch"
test "$(sha256sum crate/src/fauna.rs|cut -d' ' -f1)" = 552f238de69fc5ff8f777f1cfdee2d0d8bb3d9c9825839e9aed81a8d75c76fd1
test "$(sha256sum crate/src/lifetime.rs|cut -d' ' -f1)" = 2e22066fb0692f652cbc6562e71fcc8a1fb6ea04d451799be6f16489bd4f6f0f
test "$(sha256sum crate/src/fauna/mite_window_observation.rs|cut -d' ' -f1)" = a56838e0329bd364af72b8986a6ad5fd25ea4ebf69c1ec3f885c3f384da8d6bd
test "$(sha256sum crate/src/lifetime/mite_founder_window_diagnosis.rs|cut -d' ' -f1)" = 91b05fa0941991c8a8f134b4df3f72c41fb35976dcd051bd9eb8dbfb53dc4424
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
assert len(old)==200 and old<=new and new-old=={'fauna::r327_actual_detrital_funding_before_existing_brood_window'},(len(old),len(new),sorted(old-new),sorted(new-old));print('All',len(old),'original passing default native tests plus one actual 480-pair earlier mineral guard.')
PY
cmp crate/Cargo.lock proof/Cargo.lock
grep -Fq 'R327_ACTUAL_EARLIER_DETRITAL_N pairs=480 due_payments_unchanged=48 actual_early_paid_no_immediate_birth=48 neutral_controls=384 actual_material_energy_rng_preserved=true' proof/native-full.log
