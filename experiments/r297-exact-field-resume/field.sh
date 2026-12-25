#!/usr/bin/env bash
set -euo pipefail
lab=experiments/r297-exact-field-resume
parent=f7b273e3e2c5cb9ab315bcbf3b3f4132c2265b20
mkdir -p proof
test "$(git rev-parse HEAD)" = "$GITHUB_SHA";test "$(git rev-parse HEAD^)" = "$parent"
export EXACT_NATIVE_SOURCE=7bf54175661eeaeaf5ec30178f5b7c223b7862e6
printf '%s\n' "$EXACT_NATIVE_SOURCE" f07b68c2e1d9bbc10fb193e2148ec5ed0c1eb057 >proof/source
printf '%s\n' "$GITHUB_SHA" >proof/workflow-head
(cd build && sha256sum --strict --check evidence.sha256)
cmp proof/source build/source
cp verified/receipt.json proof/verified-original-evidence.json
python3 - <<'PY'
import json,os
v=json.load(open('verified/receipt.json'));assert v['workflowHead']==os.environ['GITHUB_SHA'] and v['exactNativeSource']==os.environ['EXACT_NATIVE_SOURCE'] and v['originalFullNativeFailureRetained'] and v['actualPairedMaterialVerified'] and v['nativeBinarySHA']=='660586f6ae26e2e99b3d5a991021b0508893e622d4605a60353a481b902dbcb9' and not v['formalFullNativePass']
PY
grep -q 'test result: ok. 1 passed; 0 failed' build/actual_old_crown_seed_moves_only_into_fertile_chute_and_true_new_seed_is_paid.log
for name in visible_paid_germination_keeps_material_age_and_firm_ground spent_litter_seat_declines_existing_sparse_bed_claims;do grep -q 'test result: ok. 1 passed; 0 failed' "build/$name.log";done
grep -F 'DROUGHT remaining=37 peak=69' build/native-full.log
grep -F 'test result: FAILED. 194 passed; 1 failed; 22 ignored;' build/native-full.log
test "$(cat build/binary.sha256)" = 660586f6ae26e2e99b3d5a991021b0508893e622d4605a60353a481b902dbcb9
(cd old && sha256sum --strict --check evidence.sha256)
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
export R293_MODE=active R210_CASE="$CASE" R210_ARM="$ARM" R210_OPEN="$RUNNER_TEMP/r293-opening" R210_RESULT="$PWD/proof/native.json"
"$bin" lifetime::stock_hundred_planted_r210::r210_stock_hundred_painted_seeds --exact --ignored --nocapture --test-threads=1 >proof/native.log 2>&1 || { tail -100 proof/native.log;exit 1; }
grep -q 'test result: ok. 1 passed; 0 failed' proof/native.log;test -s "$R210_RESULT"
test "$(sha256sum "$bin" | cut -d' ' -f1)" = "$(cat proof/binary.sha256)"
python3 "$lab/compare.py" "$KEY" old proof
