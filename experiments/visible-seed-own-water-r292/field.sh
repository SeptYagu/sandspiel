#!/usr/bin/env bash
set -euo pipefail
lab=experiments/visible-seed-own-water-r292
parent=cb58f6ebb70af8bca56cf271a7923e577049cea2
mkdir -p proof
test "$(git rev-parse HEAD)" = "$GITHUB_SHA";test "$(git rev-parse HEAD^)" = "$parent"
printf '%s\n' "$GITHUB_SHA" "$parent" >proof/source
(cd build && sha256sum --strict --check evidence.sha256)
cmp proof/source build/source
for n in actual_visible_own_water_seed_pays_real_dry_soil_mineral_only;do grep -q 'test result: ok. 1 passed; 0 failed' "build/$n.log";done
grep -E '^test result: ok\.[ ]+[0-9]+ passed; 0 failed;' build/native-full.log
(cd old && sha256sum --strict --check evidence.sha256)
(cd broad && sha256sum --strict --check evidence.sha256)
test "$(sed -n '1p' broad/source)" = cb58f6ebb70af8bca56cf271a7923e577049cea2
test "$(sed -n '1p' old/source)" = 7967a4609604d0c0a9b698bb1341eff3a0eb774c
case "$CASE:$ARM" in grass-u:default|grass-u:holdout|lake-s:default|lake-s:holdout) ;; *)exit 2;;esac
test "$(git -C .opening-engine rev-parse HEAD)" = 61683be02216b2d00d6deaad335c28002828450e
test "$(git -C .prior210 rev-parse HEAD)" = 682eb0e396ea8cbeb9fe4e0112adeb4a33de9a97
o=experiments/stock-hundred-planted-field-r210
mkdir -p ".opening-engine/$o";cp ".prior210/$o/open.mjs" ".opening-engine/$o/"
test "$(git hash-object ".opening-engine/$o/open.mjs")" = 20d722a774b0d443bbb1b8099c1c0aff80984230
node ".opening-engine/$o/open.mjs" "$CASE" "$ARM" "$RUNNER_TEMP/r292-opening"
cp "$RUNNER_TEMP/r292-opening/open.json" proof/opening.json
cmp proof/opening.json old/opening.json
cmp proof/opening.json broad/opening.json
bin="$PWD/build/sandtable-native";chmod u+x "$bin";sha256sum "$bin" | cut -d' ' -f1 >proof/binary.sha256;cmp proof/binary.sha256 build/binary.sha256
one(){
 local mode="$1";export R292_MODE="$mode" R210_CASE="$CASE" R210_ARM="$ARM" R210_OPEN="$RUNNER_TEMP/r292-opening" R210_RESULT="$PWD/proof/$mode.json"
 "$bin" lifetime::stock_hundred_planted_r210::r210_stock_hundred_painted_seeds --exact --ignored --nocapture --test-threads=1 >"proof/$mode.log" 2>&1 || { tail -100 "proof/$mode.log";exit 1; }
 grep -q 'test result: ok. 1 passed; 0 failed' "proof/$mode.log";test -s "$R210_RESULT"
}
one active
test "$(sha256sum "$bin" | cut -d' ' -f1)" = "$(cat proof/binary.sha256)"
python3 "$lab/compare.py" "$CASE-$ARM" old broad proof
