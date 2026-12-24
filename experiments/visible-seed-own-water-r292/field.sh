#!/usr/bin/env bash
set -euo pipefail
lab=experiments/visible-seed-own-water-r292
parent=7cf664c8b1a1be7fcc5d6ba27d2179459d2a1031
mkdir -p proof
test "$(git rev-parse HEAD)" = "$GITHUB_SHA";test "$(git rev-parse HEAD^)" = "$parent"
printf '%s\n' "$GITHUB_SHA" "$parent" >proof/source
(cd build && sha256sum --strict --check evidence.sha256)
cmp proof/source build/source
grep -q 'test result: ok. 1 passed; 0 failed' build/actual_visible_own_water_seed_pays_real_dry_soil_mineral_only.log
grep -E '^test result: ok\.[ ]+193 passed; 0 failed;' build/native-full.log
for k in old broad last; do (cd "$k" && sha256sum --strict --check evidence.sha256);done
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
node ".engine/$o/open.mjs" "$CASE" "$ARM" "$RUNNER_TEMP/r292e-opening"
cp "$RUNNER_TEMP/r292e-opening/open.json" proof/opening.json
for k in old broad last;do cmp proof/opening.json "$k/opening.json";done
if [[ "$KEY" == external-* ]];then
 cp "$RUNNER_TEMP/r292e-opening/geometry-screen.json" proof/geometry-screen.json
 for k in old broad last;do cmp proof/geometry-screen.json "$k/geometry-screen.json";done
fi
bin="$PWD/build/sandtable-native";chmod u+x "$bin";sha256sum "$bin" | cut -d' ' -f1 >proof/binary.sha256;cmp proof/binary.sha256 build/binary.sha256
export R292_MODE=active R210_CASE="$CASE" R210_ARM="$ARM" R210_OPEN="$RUNNER_TEMP/r292e-opening" R210_RESULT="$PWD/proof/native.json"
"$bin" lifetime::stock_hundred_planted_r210::r210_stock_hundred_painted_seeds --exact --ignored --nocapture --test-threads=1 >proof/native.log 2>&1 || { tail -100 proof/native.log;exit 1; }
grep -q 'test result: ok. 1 passed; 0 failed' proof/native.log;test -s "$R210_RESULT"
test "$(sha256sum "$bin" | cut -d' ' -f1)" = "$(cat proof/binary.sha256)"
python3 "$lab/compare.py" "$KEY" old broad last proof
