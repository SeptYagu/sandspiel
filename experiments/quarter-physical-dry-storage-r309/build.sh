#!/usr/bin/env bash
set -euo pipefail
lab=.r309-proof/experiments/quarter-physical-dry-storage-r309
parent=b9e55346f127148a42388e19d25cf4448476baf7
mkdir -p proof
test "$GITHUB_REPOSITORY" = SeptYagu/sandspiel
test "$GITHUB_REF" = refs/heads/dot/test-visible-seed-own-water-r292
test "$(git rev-parse HEAD)" = "$parent"
test "$(git -C .r309-proof rev-parse HEAD)" = "$GITHUB_SHA"
(cd previous && sha256sum --strict --check evidence.sha256)
test "$(sha256sum previous/evidence.sha256 | cut -d' ' -f1)" = 61f87d37f99b4e5dd62d7dd5d5f84af6e658f93aa92721bcdc6fac0b72bbe7a7
test "$(cat previous/binary.sha256)" = a52570cd1cb16defaf46cc3c9e44f7f91dd52425c1fa03f9888e3567d8e3f41e
test "$(head -1 previous/source)" = "$parent"
printf '%s\n' "$GITHUB_SHA" "$parent" >proof/source
test "$(git hash-object crate/src/botany/seed_packet_receipts.json)" = da9b7ebd635bb2df500e08363e1c3477fc8effe4
git apply --check previous/test-only-observer.diff
git apply previous/test-only-observer.diff
mkdir -p crate/src/lifetime/seed_grains_r70
cp -a previous/actual-seed-grains/. crate/src/lifetime/seed_grains_r70/
cp previous/native-field-observer.rs crate/src/lifetime/stock_hundred_planted_r210.rs
cmp previous/actual-seed-grains/mod.rs crate/src/lifetime/seed_grains_r70/mod.rs
cmp previous/native-field-observer.rs crate/src/lifetime/stock_hundred_planted_r210.rs
cp "$lab/quarter_storage.rs" "$lab/quarter_physical_dry_key.rs" crate/src/botany/
cat "$lab/wrappers.rs" >>crate/src/botany.rs
python3 "$lab/instrument.py" crate/src "$lab"
git diff -- crate/src >proof/test-only-observer.diff
cp -a crate/src/lifetime/seed_grains_r70 proof/actual-seed-grains
cp crate/src/lifetime/stock_hundred_planted_r210.rs proof/native-field-observer.rs
cp crate/src/botany.rs crate/src/botany/quarter_storage.rs crate/src/botany/quarter_physical_dry_key.rs proof/
cp previous/Cargo.lock crate/Cargo.lock;cp previous/Cargo.lock proof/Cargo.lock
rustc --version >proof/rustc.txt;cmp proof/rustc.txt previous/rustc.txt
export CARGO_TARGET_DIR="$(mktemp -d "$RUNNER_TEMP/r292-XXXXXXXX")/target"
if ! cargo test --release --locked --manifest-path crate/Cargo.toml --features fertile-crown-seed,firm-visible-root-seat --lib --no-run --message-format=json >proof/build.messages.jsonl 2>proof/build.log;then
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
import sys,json
from pathlib import Path
root=Path(sys.argv[2]).resolve();j=[json.loads(l)for l in open(sys.argv[1])];rows=[Path(x['executable']).resolve()for x in j if x.get('reason')=='compiler-artifact' and x.get('executable') and x.get('target',{}).get('name')=='sandtable' and x.get('profile',{}).get('test')is True];assert len(rows)==1 and rows[0].is_file()and rows[0].is_relative_to(root);print(rows[0])
PY
)"
cp "$bin" proof/sandtable-native;sha256sum proof/sandtable-native | cut -d' ' -f1 >proof/binary.sha256
# One compiled binary. Existing full native unit suite includes prior save, lifecycle,
# scalar movement, and current exact optional-source tests; no skip of failures.
proof/sandtable-native --show-output --test-threads=1 >proof/native-full.log 2>&1 || { tail -100 proof/native-full.log;exit 1; }
grep -E '^test result: ok\.[ ]+[0-9]+ passed; 0 failed;' proof/native-full.log
test "$(sha256sum proof/sandtable-native | cut -d' ' -f1)" = "$(cat proof/binary.sha256)"
python3 - <<'PY0'
import re
def passed(p):return set(re.findall(r'^test (\S+) \.\.\. ok$',open(p).read(),re.M))
old=passed('previous/native-full.log');new=passed('proof/native-full.log')
assert len(old)==215 and old<=new,sorted(old-new)
assert new-old=={'botany::quarter_physical_dry_key::tests::physical_key_is_slot_birth_tick_and_existing_state_only','botany::quarter_storage::tests::sparse_paid_packet_checkpoint_and_real_shell_storage','botany::quarter_storage::tests::absent_state_and_bad_grain_are_atomic','botany::quarter_storage::tests::actual_archived_packet_materials_round_trip_sparse_collision_state'},sorted(new-old)
print('All original',len(old),'native successful tests retained; new physical checkpoint/key tests',len(new)-len(old))
PY0
