#!/usr/bin/env bash
set -euo pipefail
lab=.r315-proof/experiments/mite-metabolic-demand-r315
source=5cb81060dec156b9c3192f00fdd579b1a1d6621c
tree=826e480b79b182483c8b572a928661675d4957f6
original=8d0ee7c0cb76b328d956937e78e9f3b52950b5c6
sig=1236da6fbe5981c9d21f7101b90f6a40b5ac96becd70c7fd68bd6bef322cff6b
mkdir -p proof
test "$GITHUB_REPOSITORY" = SeptYagu/sandspiel;test "$GITHUB_REF" = refs/heads/dot/test-visible-seed-own-water-r292
test "$(git rev-parse HEAD)" = "$source";test "$(git rev-parse 'HEAD^{tree}')" = "$tree"
test "$(git -C .r315-proof rev-parse HEAD)" = "$GITHUB_SHA";test "$(git -C .r315-proof rev-parse HEAD^)" = "$original"
(cd original-build && sha256sum --strict --check evidence.sha256)
test "$(sha256sum original-build/evidence.sha256|cut -d' ' -f1)" = 8d7a194edfa51a1272f04509913fae5197943c6d22c4f74e25fd1fd24e0cda77
test "$(cat original-build/binary.sha256)" = "$sig";test "$(sha256sum original-build/sandtable-native|cut -d' ' -f1)" = "$sig"
test "$(sed -n '1p' original-build/source)" = "$original";test "$(sed -n '2p' original-build/source)" = "$source";test "$(sed -n '3p' original-build/source)" = "$tree"
grep -Fq 'supply the official generator fixture: NotPresent' original-build/neutral.log
grep -Fq 'test result: ok. 201 passed; 0 failed; 23 ignored;' original-build/native-full.log
grep -Fq 'ACTUAL_MITE_METABOLIC_PAYMENT pairs=384 finite_one_unit=48 genuine_exhaustion_deferred=48' original-build/native-full.log
(cd old-native && sha256sum --strict --check evidence.sha256)
python3 - <<'PY'
import re
s=lambda p:set(re.findall(r'^test (\S+) \.\.\. ok$',open(p).read(),re.M))
a=s('old-native/native-full.log');b=s('original-build/native-full.log')
assert len(a)==200 and len(b)==201 and a<=b and b-a=={'fauna::actual_mild_hydrated_mite_cost_reduction_is_a_real_single_payment'}
PY
(cd old-grass && sha256sum --strict --check evidence.sha256)
test "$(sha256sum old-grass/evidence.sha256|cut -d' ' -f1)" = 50f267490070c5cc7155f671a05bbdfcf4124d74aa9db55f90c271ec7ef46b6e
test "$(sha256sum old-grass/opening.json|cut -d' ' -f1)" = 3d4c4ed4f795aa52871c23f8d00f9b617a774a7d6fde43794b76d23c2683dd6f
test "$(git hash-object js/worldgen-recipe.mjs)" = 1d42dd78680ad7af87993cf6077af99a4663cdfe
test "$(git hash-object tests/map00-measure.mjs)" = d14206482ec9fbe1f3abd171d12640b4c004a9dc
cp "$lab/../mite-f0-diet-producer-r307/open.mjs" tests/mite-window-open.mjs
node tests/mite-window-open.mjs grassland f0-meadow-01 "$PWD/proof/neutral-opening.json"
cmp proof/neutral-opening.json old-grass/opening.json
cp original-build/source original-build/binary.sha256 original-build/sandtable-native proof/
sha256sum original-build/evidence.sha256 original-build/native-full.log original-build/neutral.log >proof/reused-original.sha256
printf '%s\n' "$GITHUB_SHA" "$original" 51802326493 "$sig" >proof/replay-source
chmod u+x proof/sandtable-native
export MITE_F0_WORLD="$PWD/proof/neutral-opening.json"
proof/sandtable-native lifetime::mite_founder_window_diagnosis::actual_founder_window_observation_is_neutral --exact --ignored --nocapture --test-threads=1 >proof/neutral.log 2>&1 || { tail -120 proof/neutral.log;exit 1; }
grep -Fq 'test result: ok. 1 passed; 0 failed' proof/neutral.log
grep -F 'MITE_WINDOW_NEUTRAL' proof/neutral.log >proof/actual-neutral-receipt.txt
grep -F 'MITE_WINDOW_NEUTRAL' old-grass/neutral.log >proof/previous-neutral-receipt.txt
cmp proof/actual-neutral-receipt.txt proof/previous-neutral-receipt.txt
grep -Fx 'MITE_WINDOW_NEUTRAL ad697a95eed60f05d5f69c3014c42c9cc5f7a56df527170bb57d77440d0c6006 real_windows=400' proof/actual-neutral-receipt.txt
