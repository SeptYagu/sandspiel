#!/usr/bin/env bash
set -euo pipefail
lab=experiments/mite-satiety-water-split-r305b
parent=4271dab6f71a0ff4cf290871c4341c07c38832aa
mkdir -p proof
test "$(git rev-parse HEAD)" = "$GITHUB_SHA";test "$(git rev-parse HEAD^)" = "$parent"
printf '%s\n' "$GITHUB_SHA" "$parent" >proof/source
(cd build && sha256sum --strict --check evidence.sha256)
cmp proof/source build/source
grep -q 'test result: ok. 1 passed; 0 failed' build/actual_old_crown_seed_moves_only_into_fertile_chute_and_true_new_seed_is_paid.log
for name in visible_paid_germination_keeps_material_age_and_firm_ground spent_litter_seat_declines_existing_sparse_bed_claims;do grep -q 'test result: ok. 1 passed; 0 failed' "build/$name.log";done
grep -E '^test result: ok\.[ ]+[0-9]+ passed; 0 failed;' build/native-full.log
grep -Fq 'test result: ok. 1 passed; 0 failed' build/actual-quarter-guard.log
for name in r301_actual_capacity_defers_only_real_avoidable_overflow r301_actual_appetite_prefers_sufficient_tiny_or_true_seed_and_keeps_root r302_actual_urgent_water_mineral_not_displaced_by_less_nutritious_food;do grep -Fq 'test result: ok. 1 passed; 0 failed' "build/$name.log";done
grep -Fq 'test result: ok. 1 passed; 0 failed' build/r303-actual-grazing.log
grep -Fq 'test result: ok. 1 passed; 0 failed' build/r304-actual-mature.log
grep -Fq 'test result: ok. 1 passed; 0 failed' build/r305-actual-sated.log
grep -Fq 'test result: ok. 1 passed; 0 failed' build/r305b-actual-water-split.log
(cd old && sha256sum --strict --check evidence.sha256)
(cd broad && sha256sum --strict --check evidence.sha256)
test "$(git -C .engine rev-parse HEAD)" = 61683be02216b2d00d6deaad335c28002828450e
if [[ "$KEY" == external-* ]];then
 test "$ARM" = default;test "$(git -C .prior259 rev-parse HEAD)" = c3b520de05b51662b4a6b60e9843114d9cc4e216
 o=experiments/grass-four-unseen-terrain-holdouts-r259
 mkdir -p ".engine/$o";cp ".prior259/$o/open.mjs" ".engine/$o/"
 test "$(git hash-object ".engine/$o/open.mjs")" = 039ae04bff9f96284ce62f098f2af662ac1b7693
else
 test "$KEY" = "$CASE-$ARM"
 test "$(git -C .prior210 rev-parse HEAD)" = 682eb0e396ea8cbeb9fe4e0112adeb4a33de9a97
 o=experiments/stock-hundred-planted-field-r210
 mkdir -p ".engine/$o";cp ".prior210/$o/open.mjs" ".engine/$o/"
 test "$(git hash-object ".engine/$o/open.mjs")" = 20d722a774b0d443bbb1b8099c1c0aff80984230
fi
node ".engine/$o/open.mjs" "$CASE" "$ARM" "$RUNNER_TEMP/r293-opening"
cp "$RUNNER_TEMP/r293-opening/open.json" proof/opening.json
cmp proof/opening.json old/opening.json
if [[ "$KEY" == external-* ]];then
 cp "$RUNNER_TEMP/r293-opening/geometry-screen.json" proof/geometry-screen.json
 cmp proof/geometry-screen.json old/geometry-screen.json
fi
bin="$PWD/build/sandtable-native";chmod u+x "$bin";sha256sum "$bin" | cut -d' ' -f1 >proof/binary.sha256;cmp proof/binary.sha256 build/binary.sha256
test "$BUCKET" = dry || test "$BUCKET" = wet
export R305B_MODE="$BUCKET" R301_MODE=adequate R300_MODE=quarter R293_MODE=active R210_CASE="$CASE" R210_ARM="$ARM" R210_OPEN="$RUNNER_TEMP/r293-opening" R210_RESULT="$PWD/proof/native.json"
"$bin" lifetime::stock_hundred_planted_r210::r210_stock_hundred_painted_seeds --exact --ignored --nocapture --test-threads=1 >proof/native.log 2>&1 || { tail -100 proof/native.log;exit 1; }
grep -q 'test result: ok. 1 passed; 0 failed' proof/native.log;test -s "$R210_RESULT"
test "$(sha256sum "$bin" | cut -d' ' -f1)" = "$(cat proof/binary.sha256)"
python3 "$lab/compare.py" "$KEY" "$BUCKET" old broad proof
