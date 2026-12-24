#!/usr/bin/env bash
set -euo pipefail
lab=experiments/grass-stuck-preserve-last-bed-water-r286
parent=e691d9b8286973b7db7fabbdb0cdee76afe473a6
mkdir -p proof
test "$(git rev-parse HEAD)" = "$GITHUB_SHA";test "$(git rev-parse HEAD^)" = "$parent"
printf '%s
' "$GITHUB_SHA" "$parent" >proof/source
(cd build && sha256sum --strict --check evidence.sha256)
cmp proof/source build/source
test "$(cat build/historical-engine)" = "$(printf '%s
' 61683be02216b2d00d6deaad335c28002828450e d33af0a7e50dec606d1493e4ac26137416930a62)"
grep -q 'test result: ok. 1 passed; 0 failed' build/r286_actual_soil_last_water_remains_with_real_paid_crowded_grain.log
(cd old && sha256sum --strict --check evidence.sha256)
test "$(sed -n '1p' old/source)" = d33af0a7e50dec606d1493e4ac26137416930a62
case "$CASE:$ARM" in grass-u:default|grass-u:holdout|lake-s:default|lake-s:holdout) ;; *)exit 2;;esac
test "$(git -C .engine rev-parse HEAD)" = 61683be02216b2d00d6deaad335c28002828450e
test "$(git -C .engine/.prior210 rev-parse HEAD)" = 682eb0e396ea8cbeb9fe4e0112adeb4a33de9a97
o=experiments/stock-hundred-planted-field-r210
mkdir -p ".engine/$o";cp ".engine/.prior210/$o/open.mjs" ".engine/$o/"
test "$(git hash-object ".engine/$o/open.mjs")" = 20d722a774b0d443bbb1b8099c1c0aff80984230
node ".engine/$o/open.mjs" "$CASE" "$ARM" "$RUNNER_TEMP/r286-opening"
cp "$RUNNER_TEMP/r286-opening/open.json" proof/opening.json
cmp proof/opening.json old/opening.json
bin="$PWD/build/sandtable-native";chmod u+x "$bin";sha256sum "$bin" | cut -d' ' -f1 >proof/binary.sha256;cmp proof/binary.sha256 build/binary.sha256
one(){
 local mode="$1";export R239_MODE=two R244_MODE=two R251_MODE=own R252_MODE=local R256_MODE=stuck R286_MODE="$mode" R210_CASE="$CASE" R210_ARM="$ARM" R210_OPEN="$RUNNER_TEMP/r286-opening" R210_RESULT="$PWD/proof/$mode.json"
 "$bin" lifetime::stock_hundred_planted_r210::r210_stock_hundred_painted_seeds --exact --ignored --nocapture --test-threads=1 >"proof/$mode.log" 2>&1 || { cat "proof/$mode.log";exit 1; }
 grep -q 'test result: ok. 1 passed; 0 failed' "proof/$mode.log";test -s "$R210_RESULT"
}
one preserve
if [ "$CASE-$ARM" = grass-u-holdout ];then one stuck;fi
test "$(sha256sum "$bin" | cut -d' ' -f1)" = "$(cat proof/binary.sha256)"
python3 "$lab/compare.py" "$CASE-$ARM" old proof
