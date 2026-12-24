#!/usr/bin/env bash
set -euo pipefail
lab=experiments/visible-seed-own-water-r292
parent=59266f4e89bc3b5eee23c982adc638ab0dba74bd
mkdir -p proof
test "$(git rev-parse HEAD)" = "$GITHUB_SHA";test "$(git rev-parse HEAD^)" = "$parent"
printf '%s\n' "$GITHUB_SHA" "$parent" >proof/source
(cd build && sha256sum --strict --check evidence.sha256)
cmp proof/source build/source
grep -q 'test result: ok. 1 passed; 0 failed' build/actual_visible_own_water_seed_pays_real_dry_soil_mineral_only.log
grep -E '^test result: ok\.[ ]+193 passed; 0 failed;' build/native-full.log
(cd old && sha256sum --strict --check evidence.sha256)
test "$(sed -n '1p' old/source)" = c3b520de05b51662b4a6b60e9843114d9cc4e216
case "$CASE:$MODE" in grass-u:old|grass-u:broad|grass-u:last-mineral|lake-s:old|lake-s:broad|lake-s:last-mineral) ;; *)exit 2;;esac
test "$(git -C .engine rev-parse HEAD)" = 61683be02216b2d00d6deaad335c28002828450e
test "$(git -C .prior259 rev-parse HEAD)" = c3b520de05b51662b4a6b60e9843114d9cc4e216
o=experiments/grass-four-unseen-terrain-holdouts-r259
mkdir -p ".engine/$o";cp ".prior259/$o/open.mjs" ".engine/$o/"
test "$(git hash-object ".engine/$o/open.mjs")" = 039ae04bff9f96284ce62f098f2af662ac1b7693
node ".engine/$o/open.mjs" "$CASE" default "$RUNNER_TEMP/r292d-opening"
cp "$RUNNER_TEMP/r292d-opening/open.json" proof/opening.json;cmp proof/opening.json old/opening.json
cp "$RUNNER_TEMP/r292d-opening/geometry-screen.json" proof/geometry-screen.json;cmp proof/geometry-screen.json old/geometry-screen.json
bin="$PWD/build/sandtable-native";chmod u+x "$bin";sha256sum "$bin" | cut -d' ' -f1 >proof/binary.sha256;cmp proof/binary.sha256 build/binary.sha256
export R292_MODE="$MODE" R210_CASE="$CASE" R210_ARM=default R210_OPEN="$RUNNER_TEMP/r292d-opening" R210_RESULT="$PWD/proof/native.json"
"$bin" lifetime::stock_hundred_planted_r210::r210_stock_hundred_painted_seeds --exact --ignored --nocapture --test-threads=1 >proof/native.log 2>&1 || { tail -100 proof/native.log;exit 1; }
grep -q 'test result: ok. 1 passed; 0 failed' proof/native.log;test -s "$R210_RESULT"
test "$(sha256sum "$bin" | cut -d' ' -f1)" = "$(cat proof/binary.sha256)"
python3 "$lab/compare.py" "$CASE:$MODE" old proof
