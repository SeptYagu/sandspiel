#!/usr/bin/env bash
set -euo pipefail
lab=experiments/visible-seed-own-water-r292
parent=62dfd0d03f6485b2f28d6be1262c28be04b23d43
parent_tree=c5b25bbc989eeaffe898de48eac0ad3bad0b480c
mkdir -p proof
test "$GITHUB_REPOSITORY" = SeptYagu/sandspiel
test "$GITHUB_REF" = refs/heads/dot/test-visible-seed-own-water-r292
test "$(git rev-parse HEAD)" = "$GITHUB_SHA";test "$(git rev-parse HEAD^)" = "$parent";test "$(git rev-parse 'HEAD^^{tree}')" = "$parent_tree"
# Checkout uses fetch-depth 2; the previous commit's raw parent header is still exact.
test "$(git cat-file -p HEAD^ | sed -n 's/^parent //p')" = 59266f4e89bc3b5eee23c982adc638ab0dba74bd
printf '%s\n' .github/workflows/visible-seed-own-water-r292.yml crate/src/botany.rs "$lab"/{PREREG.md,observer.rs,instrument.py,audit.py,compare.py,build.sh,field.sh,historical-lock.json} "$lab"/optional/{Cargo.toml,botany.rs,source-check.sh,wasm-fixture.cjs,compare.py} | LC_ALL=C sort >proof/allowed.txt
git diff --name-only HEAD^ HEAD | LC_ALL=C sort | diff - proof/allowed.txt
printf '%s\n' "$GITHUB_SHA" "$parent" >proof/source
# Future freeze must update the candidate hash only if source actually rebased.
test "$(git hash-object crate/src/botany.rs)" = 7cd96305484494e8d53165af0e2fa6005788a537
test "$(git hash-object crate/src/fauna.rs)" = 44763875895157f295fe289f690bdeb065484b89
test "$(git hash-object crate/src/lifetime.rs)" = 361297253d4f84ad3a357f67e83bb9c2f5370219
test "$(git hash-object crate/Cargo.toml)" = 4bfda35c274d3db48be9f62e002091c1bea04746
test "$(git hash-object crate/src/lib.rs)" = 01c922cfc81a47ec2620bff0bd09421e67e6e55f
cp crate/src/lib.rs proof/exact-product-lib.rs
cp crate/src/botany.rs proof/exact-product-botany.rs
orig=.prior210/experiments/stock-hundred-planted-field-r210
test "$(git -C .prior210 rev-parse HEAD)" = 682eb0e396ea8cbeb9fe4e0112adeb4a33de9a97
test "$(git hash-object "$orig/observe.patch")" = b58db4b583477a0cbc2d7c73707fd21125eae8f7
test "$(git hash-object "$orig/native.rs")" = c1f5d6fa382d6b1b19d597e76004a73e4bea8e16
git apply --check "$orig/observe.patch";git apply "$orig/observe.patch"
cp "$orig/native.rs" crate/src/lifetime/stock_hundred_planted_r210.rs
python3 - "$lab" <<'PY'
from pathlib import Path
import runpy,sys
p=Path(sys.argv[1]);runpy.run_path(str(p/'instrument.py'))['instrument'](Path('crate/src/botany.rs'),Path('crate/src/lifetime/stock_hundred_planted_r210.rs'),p/'observer.rs')
PY
git diff -- crate/src >proof/test-only-observer.diff
cp crate/src/lifetime/stock_hundred_planted_r210.rs proof/native-field-observer.rs
rustc --version >proof/rustc.txt;grep -Fx 'rustc 1.100.1 (20ddd0171 2026-11-25)' proof/rustc.txt
test "$(sha256sum "$lab/Cargo.lock" | cut -d' ' -f1)" = d9da96469540b2ca4a8849c567ef226e497addfd6c091976cdddef195b525dff
cp "$lab/Cargo.lock" crate/Cargo.lock;cp "$lab/Cargo.lock" proof/Cargo.lock
export CARGO_TARGET_DIR="$(mktemp -d "$RUNNER_TEMP/r292-XXXXXXXX")/target"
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
import sys,json
from pathlib import Path
root=Path(sys.argv[2]).resolve();j=[json.loads(l)for l in open(sys.argv[1])];rows=[Path(x['executable']).resolve()for x in j if x.get('reason')=='compiler-artifact' and x.get('executable') and x.get('target',{}).get('name')=='sandtable' and x.get('profile',{}).get('test')is True];assert len(rows)==1 and rows[0].is_file()and rows[0].is_relative_to(root);print(rows[0])
PY
)"
cp "$bin" proof/sandtable-native;sha256sum proof/sandtable-native | cut -d' ' -f1 >proof/binary.sha256
for name in actual_visible_own_water_seed_pays_real_dry_soil_mineral_only;do
 proof/sandtable-native "botany::visible_own_water_tests::$name" --exact --nocapture --test-threads=1 >"proof/$name.log" 2>&1 || { cat "proof/$name.log";exit 1; }
 grep -q 'test result: ok. 1 passed; 0 failed' "proof/$name.log"
done
# One compiled binary. Existing full native unit suite includes prior save, lifecycle,
# scalar movement, and current exact optional-source tests; no skip of failures.
proof/sandtable-native --test-threads=1 >proof/native-full.log 2>&1 || { tail -100 proof/native-full.log;exit 1; }
grep -E '^test result: ok\.[ ]+[0-9]+ passed; 0 failed;' proof/native-full.log
test "$(sha256sum proof/sandtable-native | cut -d' ' -f1)" = "$(cat proof/binary.sha256)"
