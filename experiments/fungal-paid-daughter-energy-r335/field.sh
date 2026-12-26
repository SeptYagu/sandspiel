#!/usr/bin/env bash
set -euo pipefail
lab=.r335-proof/experiments/whole-seed-pocket-r316
src=e614268410156524599eac1d78f204b9e817d289
tree=1ee5e966ff4c34e70884cc944ecb43ce88589757
mkdir -p proof
(cd prior && sha256sum --strict --check evidence.sha256)
test "$(head -1 prior/source)" = d96e06e20321fa9f61c73b772dc1d0294734b613
test "$(cat prior/binary.sha256)" = 66dca2fc64568de286a10d3c5012396dea3d350e9fa76fe587236f5adc75c7ff
case "$LABEL/$ARM" in
 lake-s/replicate-a) priorhash=f5060cf8d867dd45d57333cf9c7a9454dbc902365fa7bb7695ab601fe2bfe4a2;;
 lake-s/replicate-b) priorhash=c847df5b3321602f0cb5a43abb6bc93dbbf58d662fa3fc8bf9a9290c72d10fd1;;
 grass-u/replicate-a) priorhash=0d520bac9a488e913ad8d76fb0b3e57639db2e2b0bc31732de3d71f3b86e2db0;;
 grass-u/replicate-b) priorhash=c8197289caf0a8ec892093be5a6c1d01f43ed87e9c772af184665a984900ecc5;;
 *) exit 2;;
esac
test "$(sha256sum prior/evidence.sha256|cut -d' ' -f1)" = "$priorhash"
test "$(git rev-parse HEAD)" = "$src";test "$(git rev-parse 'HEAD^{tree}')" = "$tree";test "$(git -C .r335-proof rev-parse HEAD)" = "$GITHUB_SHA"
(cd build && sha256sum --strict --check evidence.sha256)
test "$(sed -n '1p' build/source)" = "$GITHUB_SHA";test "$(sed -n '2p' build/source)" = "$src"
test "$(sha256sum build/sandtable-native|cut -d' ' -f1)" = "$(cat build/binary.sha256)"
test "$(git hash-object js/worldgen-recipe.mjs)" = 6579ef97859cfea9dda90427dac5c87f5ec62a75
test "$(git hash-object js/map-recipe-transfer.mjs)" = c05a1fc12b32daccb1df2ca83d7f666ec76e5b2e
test "$(git hash-object js/world-presets.mjs)" = 51f9d5d07863e1222d79bf89bf37edf0ad9ed01b
mkdir -p experiments/whole-seed-pocket-r316
cp "$lab/open.mjs" experiments/whole-seed-pocket-r316/open.mjs
node experiments/whole-seed-pocket-r316/open.mjs "$LABEL" "$ARM" open
cp open/open.json proof/opening.json;cmp proof/opening.json prior/opening.json;cp build/source build/binary.sha256 proof/
printf '%s\n' "$priorhash" >proof/exact-prior-receipt.sha256
chmod +x build/sandtable-native
export R210_OPEN="$PWD/open" R210_CASE="$LABEL" R210_ARM="$ARM" R210_RESULT="$PWD/proof/native.json" R316_MODE="one"
build/sandtable-native lifetime::stock_hundred_planted_r210::r210_stock_hundred_painted_seeds --exact --ignored --nocapture --test-threads=1 >proof/native.log 2>&1 || { tail -160 proof/native.log;exit 1; }
grep -q 'test result: ok. 1 passed; 0 failed' proof/native.log
test -s proof/native.json

python3 .r335-proof/experiments/fungal-paid-daughter-energy-r335/review.py pair prior proof
