#!/usr/bin/env bash
set -euo pipefail
lab=.r312-proof/experiments/quarter-cross-supported-r312
parent=b9e55346f127148a42388e19d25cf4448476baf7
mkdir -p proof
test "$GITHUB_REPOSITORY" = SeptYagu/sandspiel
test "$GITHUB_REF" = refs/heads/dot/test-visible-seed-own-water-r292
test "$(git rev-parse HEAD)" = "$parent"
test "$(git -C .r312-proof rev-parse HEAD)" = "$GITHUB_SHA"
(cd previous && sha256sum --strict --check evidence.sha256)
test "$(sha256sum previous/evidence.sha256 | cut -d' ' -f1)" = ad35042fddbf777899d244ca8725ffc5710f4b44d2c17d2d8c379b9652ba92d9
test "$(cat previous/binary.sha256)" = 4ae46a95836cd373d2dcb8bb1cbf9cc1172ceb6fb3143e2cc27d8165ed4f1aad
test "$(head -1 previous/source)" = cc9fe00ec3ac473b88b199812e310f31e47a2630
test "$(sed -n '2p' previous/source)" = "$parent"
printf '%s\n' "$GITHUB_SHA" "$parent" >proof/source
test "$(git hash-object crate/src/botany/seed_packet_receipts.json)" = da9b7ebd635bb2df500e08363e1c3477fc8effe4
git apply --check previous/test-only-observer.diff
git apply previous/test-only-observer.diff
mkdir -p crate/src/lifetime/seed_grains_r70
cp -a previous/actual-seed-grains/. crate/src/lifetime/seed_grains_r70/
cp previous/native-field-observer.rs crate/src/lifetime/stock_hundred_planted_r210.rs
cmp previous/actual-seed-grains/mod.rs crate/src/lifetime/seed_grains_r70/mod.rs
cmp previous/native-field-observer.rs crate/src/lifetime/stock_hundred_planted_r210.rs
cp previous/quarter_storage.rs previous/quarter_physical_dry_key.rs crate/src/botany/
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
assert len(old)==219 and old<=new,sorted(old-new)
assert new-old=={'lifetime::seed_grains_r70::guards::r312_cross_supported_actual_mother_keeps_remaining_true_parts'},sorted(new-old)
print('All original',len(old),'native successful tests retained; new true remaining mother test',len(new)-len(old))
PY0
