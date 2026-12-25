#!/usr/bin/env bash
set -euo pipefail
lab=experiments/mature-foliage-priority-r304
parent=2cdffc9cd321fa7be492e7cda9de76e2e0c30bd8
parent_tree=4e646a84ab88892570e694766365f286e1e7765e
mkdir -p proof
test "$GITHUB_REPOSITORY" = SeptYagu/sandspiel
test "$GITHUB_REF" = refs/heads/dot/test-visible-seed-own-water-r292
test "$(git rev-parse HEAD)" = "$GITHUB_SHA";test "$(git rev-parse HEAD^)" = "$parent";test "$(git rev-parse 'HEAD^^{tree}')" = "$parent_tree"
# Checkout uses fetch-depth 2; the previous commit's raw parent header is still exact.
test "$(git cat-file -p HEAD^ | sed -n 's/^parent //p')" = 2d3d76826f63fccf454b8bbb752d5b0427400a8c
printf '%s\n' .github/workflows/visible-seed-own-water-r292.yml "$lab"/{PREREG.md,build.sh,field.sh,instrument.py,module.rs,guard.rs,compare.py,prior-lock.json,probe.cjs,mode-on.sh,option-compare.py} | LC_ALL=C sort >proof/allowed.txt
git diff --name-only HEAD^ HEAD | LC_ALL=C sort | diff - proof/allowed.txt
(cd previous && sha256sum --strict --check evidence.sha256)
test "$(sha256sum previous/evidence.sha256 | cut -d' ' -f1)" = 6dddadb12d3ab05fb0f98fd03a7d26a438f83ac9a4d1657e97fd79eb5143085d
test "$(cat previous/binary.sha256)" = 90c268663ec8c2255c4007dcf6efd1e4b020bf8233b2583ba9634b3506f4cf9f
test "$(head -1 previous/source)" = 2cdffc9cd321fa7be492e7cda9de76e2e0c30bd8
printf '%s\n' "$GITHUB_SHA" "$parent" >proof/source
# Future freeze must update the candidate hash only if source actually rebased.
test "$(git hash-object crate/src/botany.rs)" = 22b29147fa8e4c9b34f8d3c53f226da6980eea86
test "$(git hash-object crate/src/fauna.rs)" = 66c4a522cdbe452e85b769106e6a9256753013cd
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
base301=experiments/mite-capacity-appetite-r301
test "$(git hash-object "$base301/instrument.py")" = 29c5ae3d0cb753b643bd471684c865fcd55491ce
test "$(git hash-object "$base301/module.rs")" = 17d583dd5ce40b4adb1d86f635fcde74f93b5e15
test "$(git hash-object "$base301/guard.rs")" = f739d2d611c7925da9cebd5413c2e2cc45ac40a3
python3 "$base301/instrument.py" crate/src "$base301"
base302=experiments/mite-adequate-appetite-r302
test "$(git hash-object "$base302/instrument.py")" = 868230345692676b83598e15e54f569b75fda55c
test "$(git hash-object "$base302/module.rs")" = 5ab19fee23f4ac9e066b9cbadbec1c977afd899f
test "$(git hash-object "$base302/guard.rs")" = 9bc44a242cc980aaf01aae72873550f873c4ef06
python3 "$base302/instrument.py" crate/src "$base302"
base303=experiments/grazing-capacity-r303
test "$(git hash-object "$base303/instrument.py")" = 17d77fbb263237edf901cc4d02563ed401d0d615
test "$(git hash-object "$base303/module.rs")" = fa7af56d36741884454e8f233468ed21da82bbaa
python3 "$base303/instrument.py" crate/src "$base303"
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
for name in r301_actual_capacity_defers_only_real_avoidable_overflow r301_actual_appetite_prefers_sufficient_tiny_or_true_seed_and_keeps_root r302_actual_urgent_water_mineral_not_displaced_by_less_nutritious_food;do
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
proof/sandtable-native fauna::tests::grazing_intact_leaf_never_loses_energy_above_real_consumer_capacity --exact --nocapture --test-threads=1 >proof/r303-actual-grazing.log 2>&1 || { cat proof/r303-actual-grazing.log;exit 1; }
grep -q 'test result: ok. 1 passed; 0 failed' proof/r303-actual-grazing.log
proof/sandtable-native lifetime::seed_grains_r70::guards::r304_equivalent_mature_leaf_saves_whole_living_root_without_harming_consumer --exact --nocapture --test-threads=1 >proof/r304-actual-mature.log 2>&1 || { cat proof/r304-actual-mature.log;exit 1; }
grep -q 'test result: ok. 1 passed; 0 failed' proof/r304-actual-mature.log
# One compiled binary. Existing full native unit suite includes prior save, lifecycle,
# scalar movement, and current exact optional-source tests; no skip of failures.
proof/sandtable-native --show-output --test-threads=1 >proof/native-full.log 2>&1 || { tail -100 proof/native-full.log;exit 1; }
grep -E '^test result: ok\.[ ]+[0-9]+ passed; 0 failed;' proof/native-full.log
test "$(sha256sum proof/sandtable-native | cut -d' ' -f1)" = "$(cat proof/binary.sha256)"
python3 - <<'PY0'
import re
def passed(p):return set(re.findall(r'^test (\S+) \.\.\. ok$',open(p).read(),re.M))
old=passed('previous/native-full.log');new=passed('proof/native-full.log')
assert len(old)==211 and old<=new,sorted(old-new)
assert sum('r301_actual_' in j for j in new)==2 and sum('r302_actual_' in j for j in new)==1
assert new-old=={'lifetime::seed_grains_r70::guards::r304_equivalent_mature_leaf_saves_whole_living_root_without_harming_consumer'}
print('All original',len(old),'native successful tests retained; new/transport total',len(new))
PY0
