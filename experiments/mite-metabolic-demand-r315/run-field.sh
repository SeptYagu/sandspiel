#!/usr/bin/env bash
set -euo pipefail
lab=.r315-proof/experiments/mite-metabolic-demand-r315
src=5cb81060dec156b9c3192f00fdd579b1a1d6621c
mkdir -p proof
test "$(git rev-parse HEAD)" = "$src";test "$(git -C .r315-proof rev-parse HEAD)" = "$GITHUB_SHA"
(cd build && sha256sum --strict --check evidence.sha256)
test "$(head -1 build/source)" = 8d0ee7c0cb76b328d956937e78e9f3b52950b5c6;test "$(sed -n '2p' build/source)" = "$src"
test "$(head -1 build/replay-source)" = "$GITHUB_SHA";test "$(sed -n '2p' build/replay-source)" = "$(head -1 build/source)"
test "$(sed -n '3p' build/replay-source)" = 51802326493;test "$(sed -n '4p' build/replay-source)" = "$(cat build/binary.sha256)"
cp build/source build/replay-source proof/
test "$(git hash-object js/worldgen-recipe.mjs)" = 1d42dd78680ad7af87993cf6077af99a4663cdfe
test "$(git hash-object tests/map00-measure.mjs)" = d14206482ec9fbe1f3abd171d12640b4c004a9dc
cp "$lab/../mite-f0-diet-producer-r307/open.mjs" tests/mite-window-open.mjs
node tests/mite-window-open.mjs "$ENVIRONMENT" "$SEED" "$PWD/proof/opening.json"
export MITE_F0_WORLD="$PWD/proof/opening.json" MITE_F0_RESULT="$PWD/proof/window.json" MITE_F0_ARM="$ARM"
bin="$PWD/build/sandtable-native";chmod u+x "$bin"
sha256sum "$bin" | cut -d' ' -f1 >proof/binary.sha256;cmp proof/binary.sha256 build/binary.sha256
(cd prior-combo && sha256sum --strict --check evidence.sha256)
cp build/neutral.log build/actual-neutral-receipt.txt proof/
grep -Fx 'MITE_WINDOW_NEUTRAL ad697a95eed60f05d5f69c3014c42c9cc5f7a56df527170bb57d77440d0c6006 real_windows=400' proof/actual-neutral-receipt.txt
grep -Fq 'test result: ok. 1 passed; 0 failed' proof/neutral.log
grep -Fq 'MITE_WINDOW_NEUTRAL' proof/neutral.log
"$bin" lifetime::mite_founder_window_diagnosis::measure_real_founder_brood_windows --exact --ignored --nocapture --test-threads=1 >proof/native.log 2>&1 || { tail -120 proof/native.log;exit 1;}
grep -Fq 'test result: ok. 1 passed; 0 failed' proof/native.log
(cd prior-r313 && sha256sum --strict --check evidence.sha256)
python3 "$lab/review.py" old prior-combo prior-r313 proof
