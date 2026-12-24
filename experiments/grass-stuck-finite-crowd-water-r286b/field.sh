#!/usr/bin/env bash
set -euo pipefail
lab=experiments/grass-stuck-finite-crowd-water-r286b
parent=e691d9b8286973b7db7fabbdb0cdee76afe473a6
mkdir -p proof
test "$(git rev-parse HEAD)" = "$GITHUB_SHA";test "$(git rev-parse HEAD^)" = "$parent"
printf '%s\n' "$GITHUB_SHA" "$parent" >proof/source
(cd build && sha256sum --strict --check evidence.sha256)
cmp proof/source build/source
test "$(cat build/historical-engine)" = "$(printf '%s\n' 61683be02216b2d00d6deaad335c28002828450e d33af0a7e50dec606d1493e4ac26137416930a62 73391e40d5e81cc8d340e2e8972d61aaa39b0ec1)"
grep -q 'test result: ok. 1 passed; 0 failed' build/r286b_protect_sole_water_if_last_mineral_or_two_real_grains.log
(cd old && sha256sum --strict --check evidence.sha256)
test "$(git -C .engine rev-parse HEAD)" = 61683be02216b2d00d6deaad335c28002828450e
test "$(git -C .engine/.prior210 rev-parse HEAD)" = 682eb0e396ea8cbeb9fe4e0112adeb4a33de9a97
case "$SCOPE" in
 affected|calibration)
  test "$(sed -n '1p' old/source)" = 73391e40d5e81cc8d340e2e8972d61aaa39b0ec1
  o=experiments/stock-hundred-planted-field-r210
  mkdir -p ".engine/$o";cp ".engine/.prior210/$o/open.mjs" ".engine/$o/"
  test "$(git hash-object ".engine/$o/open.mjs")" = 20d722a774b0d443bbb1b8099c1c0aff80984230
  ;; 
 external)
  test "$(sed -n '1p' old/source)" = c3b520de05b51662b4a6b60e9843114d9cc4e216
  test "$(git -C .engine/.prior259 rev-parse HEAD)" = c3b520de05b51662b4a6b60e9843114d9cc4e216
  o=experiments/grass-four-unseen-terrain-holdouts-r259
  mkdir -p ".engine/$o";cp ".engine/.prior259/$o/open.mjs" ".engine/$o/"
  test "$(git hash-object ".engine/$o/open.mjs")" = 039ae04bff9f96284ce62f098f2af662ac1b7693
  ;;
 *)exit 2;;
esac
case "$SCOPE:$CASE:$ARM" in affected:grass-u:default|calibration:grass-u:holdout|external:grass-u:default) ;;*)exit 2;;esac
node ".engine/$o/open.mjs" "$CASE" "$ARM" "$RUNNER_TEMP/r286b-opening"
cp "$RUNNER_TEMP/r286b-opening/open.json" proof/opening.json
cmp proof/opening.json old/opening.json
if [ "$SCOPE" = external ];then cp "$RUNNER_TEMP/r286b-opening/geometry-screen.json" proof/geometry-screen.json;cmp proof/geometry-screen.json old/geometry-screen.json;fi
bin="$PWD/build/sandtable-native";chmod u+x "$bin";sha256sum "$bin" | cut -d' ' -f1 >proof/binary.sha256;cmp proof/binary.sha256 build/binary.sha256
one(){
 local mode="$1";export R239_MODE=two R244_MODE=two R251_MODE=own R252_MODE=local R256_MODE=stuck R286_MODE="$mode" R210_CASE="$CASE" R210_ARM="$ARM" R210_OPEN="$RUNNER_TEMP/r286b-opening" R210_RESULT="$PWD/proof/$mode.json"
 "$bin" lifetime::stock_hundred_planted_r210::r210_stock_hundred_painted_seeds --exact --ignored --nocapture --test-threads=1 >"proof/$mode.log" 2>&1 || { tail -100 "proof/$mode.log";exit 1; }
 grep -q 'test result: ok. 1 passed; 0 failed' "proof/$mode.log";test -s "$R210_RESULT"
}
if [ "$SCOPE" = external ];then one preserve;fi
one last-or-two
test "$(sha256sum "$bin" | cut -d' ' -f1)" = "$(cat proof/binary.sha256)"
python3 "$lab/compare.py" "$SCOPE" old proof
