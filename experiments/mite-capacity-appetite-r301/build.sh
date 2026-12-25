#!/usr/bin/env bash
set -euo pipefail
lab=experiments/mite-capacity-appetite-r301
parent=ed8e13e78e10a787cf59d75197ce9e18b5b2f28a
parent_tree=7a69036d349cdd4d53404e2f28f55229f95096fe
mkdir -p proof
test "$GITHUB_REPOSITORY" = SeptYagu/sandspiel
test "$GITHUB_REF" = refs/heads/dot/test-visible-seed-own-water-r292
test "$(git rev-parse HEAD)" = "$GITHUB_SHA";test "$(git rev-parse HEAD^)" = "$parent";test "$(git rev-parse 'HEAD^^{tree}')" = "$parent_tree"
# Checkout uses fetch-depth 2; the previous commit's raw parent header is still exact.
test "$(git cat-file -p HEAD^ | sed -n 's/^parent //p')" = c6d7e70904c6857d60147c0bc3341e5d424c88f1
printf '%s\n' .github/workflows/visible-seed-own-water-r292.yml "$lab"/{PREREG.md,build.sh,field.sh,instrument.py,module.rs,guard.rs,compare.py,prior-lock.json} | LC_ALL=C sort >proof/allowed.txt
git diff --name-only HEAD^ HEAD | LC_ALL=C sort | diff - proof/allowed.txt
(cd previous && sha256sum --strict --check evidence.sha256)
test "$(sha256sum previous/evidence.sha256 | cut -d' ' -f1)" = 8c104161ae173244b19f0c1e68b7e4925061e6cd6cc077b3f1f1190672cf5dbf
test "$(cat previous/binary.sha256)" = 20133ac5dd2ebec903f331420f2c6ce352d8553f3bc9d000c6a0277b599f1126
test "$(head -1 previous/source)" = c6d7e70904c6857d60147c0bc3341e5d424c88f1
printf '%s\n' "$GITHUB_SHA" "$parent" >proof/source
# Future freeze must update the candidate hash only if source actually rebased.
test "$(git hash-object crate/src/botany.rs)" = 22b29147fa8e4c9b34f8d3c53f226da6980eea86
test "$(git hash-object crate/src/fauna.rs)" = 44763875895157f295fe289f690bdeb065484b89
test "$(git hash-object crate/src/shared_bed.rs)" = 42a6e3e1c1093708a7b7bac5e0a485023cbd2f82
test "$(git hash-object crate/src/lifetime.rs)" = 7db64f242ab86fe99ab4f25fad1bfa9be9e28801
test "$(git hash-object crate/Cargo.toml)" = 8c87123c2ae8e938e0179d8972f9d502fe3a863f
test "$(git hash-object crate/src/lib.rs)" = 28eb8e2a7c4b2f9fff2b55ad94d6393591e25407
cp crate/src/lib.rs proof/exact-product-lib.rs
cp crate/src/botany.rs proof/exact-product-botany.rs
cp crate/src/fauna.rs proof/exact-product-fauna.rs;cp crate/src/shared_bed.rs proof/exact-product-shared-bed.rs
cp crate/Cargo.toml proof/exact-product-Cargo.toml;cp crate/src/lifetime.rs proof/exact-product-lifetime.rs
orig=.prior210/experiments/stock-hundred-planted-field-r210
test "$(git -C .prior210 rev-parse HEAD)" = 682eb0e396ea8cbeb9fe4e0112adeb4a33de9a97
test "$(git hash-object "$orig/observe.patch")" = b58db4b583477a0cbc2d7c73707fd21125eae8f7
test "$(git hash-object "$orig/native.rs")" = c1f5d6fa382d6b1b19d597e76004a73e4bea8e16
git apply --check "$orig/observe.patch";git apply "$orig/observe.patch"
cp "$orig/native.rs" crate/src/lifetime/stock_hundred_planted_r210.rs
test "$(git hash-object experiments/whole-seed-saturated-cap-r295/instrument.py)" = 380c8bed1c6fca649b02e367d1e745be015ee806
test "$(git hash-object experiments/whole-seed-saturated-cap-r295/observer.rs)" = de5766202f96256315a4044e6be48bd9eea827b8
test "$(git hash-object experiments/whole-seed-saturated-cap-r295/audit.py)" = 81fea289a37359b3fd924cf9ff8a43073b836a93
python3 - "$lab" <<'PY'
from pathlib import Path
import runpy,sys
p=Path('experiments/hydrated-firm-soil-only-r299');runpy.run_path(str(p/'instrument.py'))['instrument'](Path('crate/src/botany.rs'),Path('crate/src/lifetime/stock_hundred_planted_r210.rs'),p/'observer.rs')
PY
base=experiments/paid-quarter-current-root-r300
test "$(git hash-object "$base/integration.py")" = a3ae8c6e1b2d80db0cef311f7178b4c7eeba0019
python3 "$base/integration.py" crate/src "$base"
python3 "$lab/instrument.py" crate/src "$lab"
git diff -- crate/src >proof/test-only-observer.diff
cp -a crate/src/lifetime/seed_grains_r70 proof/actual-seed-grains
sha256sum "$base"/seed_grains_r70/*.rs >proof/historical-kernel-input.sha256

cp crate/src/lifetime/stock_hundred_planted_r210.rs proof/native-field-observer.rs
rustc --version >proof/rustc.txt;grep -Fx 'rustc 1.100.1 (20ddd0171 2026-11-25)' proof/rustc.txt
test "$(sha256sum "experiments/visible-seed-own-water-r292/Cargo.lock" | cut -d' ' -f1)" = d9da96469540b2ca4a8849c567ef226e497addfd6c091976cdddef195b525dff
cp "experiments/visible-seed-own-water-r292/Cargo.lock" crate/Cargo.lock;cp "experiments/visible-seed-own-water-r292/Cargo.lock" proof/Cargo.lock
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
proof/sandtable-native lifetime::seed_grains_r70::guards::r300_retained_helper_actual_four_independent_conserved_native_grains --exact --nocapture --test-threads=1 >proof/actual-quarter-guard.log 2>&1 || { cat proof/actual-quarter-guard.log;exit 1; }
grep -q 'test result: ok. 1 passed; 0 failed' proof/actual-quarter-guard.log
for name in r301_actual_capacity_defers_only_real_avoidable_overflow r301_actual_appetite_prefers_sufficient_tiny_or_true_seed_and_keeps_root;do
 proof/sandtable-native "lifetime::seed_grains_r70::guards::$name" --exact --nocapture --test-threads=1 >"proof/$name.log" 2>&1 || { cat "proof/$name.log";exit 1; }
 grep -q 'test result: ok. 1 passed; 0 failed' "proof/$name.log"
done
for name in actual_old_crown_seed_moves_only_into_fertile_chute_and_true_new_seed_is_paid;do
 proof/sandtable-native "botany::ripe_head_chute_tests::$name" --exact --nocapture --test-threads=1 >"proof/$name.log" 2>&1 || { cat "proof/$name.log";exit 1; }
 grep -q 'test result: ok. 1 passed; 0 failed' "proof/$name.log"
done
for name in visible_paid_germination_keeps_material_age_and_firm_ground spent_litter_seat_declines_existing_sparse_bed_claims;do
 proof/sandtable-native "botany::spent_litter_seat_tests::$name" --exact --nocapture --test-threads=1 >"proof/$name.log" 2>&1 || { cat "proof/$name.log";exit 1; }
 grep -q 'test result: ok. 1 passed; 0 failed' "proof/$name.log"
done
# One compiled binary. Existing full native unit suite includes prior save, lifecycle,
# scalar movement, and current exact optional-source tests; no skip of failures.
proof/sandtable-native --show-output --test-threads=1 >proof/native-full.log 2>&1 || { tail -100 proof/native-full.log;exit 1; }
grep -E '^test result: ok\.[ ]+[0-9]+ passed; 0 failed;' proof/native-full.log
test "$(sha256sum proof/sandtable-native | cut -d' ' -f1)" = "$(cat proof/binary.sha256)"
python3 - <<'PY0'
import re
def passed(p):return set(re.findall(r'^test (\S+) \.\.\. ok$',open(p).read(),re.M))
old=passed('previous/native-full.log');new=passed('proof/native-full.log')
assert len(old)==207 and old<=new,sorted(old-new)
assert sum('r301_actual_' in j for j in new)==2
print('All original',len(old),'native successful tests retained; new/transport total',len(new))
PY0
