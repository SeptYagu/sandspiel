#!/usr/bin/env bash
set -euo pipefail
lab=.r354-proof/experiments/mite-real-paid-seed-alternative-r354
src=5cb81060dec156b9c3192f00fdd579b1a1d6621c
mkdir -p proof
test "$(git rev-parse HEAD)" = "$src";test "$(git -C .r354-proof rev-parse HEAD)" = "$GITHUB_SHA"
(cd build && sha256sum --strict --check evidence.sha256)
test "$(head -1 build/source)" = "$GITHUB_SHA";test "$(sed -n '2p' build/source)" = "$src"
cp build/source proof/source
test "$(git hash-object js/worldgen-recipe.mjs)" = 1d42dd78680ad7af87993cf6077af99a4663cdfe
test "$(git hash-object tests/map00-measure.mjs)" = d14206482ec9fbe1f3abd171d12640b4c004a9dc
test "$(git hash-object "$lab/../mite-f0-diet-producer-r307/open.mjs")" = cef72fc531daca5bab2a19db9e3f683e2512a82b
cp "$lab/../mite-f0-diet-producer-r307/open.mjs" tests/mite-window-open.mjs
node tests/mite-window-open.mjs "$ENVIRONMENT" "$SEED" "$PWD/proof/opening.json"
export MITE_F0_WORLD="$PWD/proof/opening.json" MITE_F0_RESULT="$PWD/proof/window.json" MITE_F0_ARM="$ARM"
bin="$PWD/build/sandtable-native";chmod u+x "$bin"
sha256sum "$bin" | cut -d' ' -f1 >proof/binary.sha256;cmp proof/binary.sha256 build/binary.sha256
(cd prior && sha256sum --strict --check evidence.sha256)
(cd prior-r353 && sha256sum --strict --check evidence.sha256)
"$bin" lifetime::mite_founder_window_diagnosis::actual_founder_window_observation_is_neutral --exact --ignored --nocapture --test-threads=1 >proof/neutral.log 2>&1 || { tail -120 proof/neutral.log;exit 1;}
grep -Fq 'test result: ok. 1 passed; 0 failed' proof/neutral.log
"$bin" lifetime::mite_founder_window_diagnosis::measure_real_founder_brood_windows --exact --ignored --nocapture --test-threads=1 >proof/native.log 2>&1 || { tail -120 proof/native.log;exit 1;}
grep -Fq 'test result: ok. 1 passed; 0 failed' proof/native.log
python3 "$lab/review.py" pair prior prior-r353 proof
