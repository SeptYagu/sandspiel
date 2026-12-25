#!/usr/bin/env bash
set -euo pipefail
lab=.r328-proof/experiments/whole-seed-pocket-r316
src=e614268410156524599eac1d78f204b9e817d289
tree=1ee5e966ff4c34e70884cc944ecb43ce88589757
mkdir -p proof
(cd prior && sha256sum --strict --check evidence.sha256)
test "$(head -1 prior/source)" = f593a561e4e5cdfbc847987e885ab3647e60cac5
test "$(cat prior/binary.sha256)" = b19375be802b625d062b4df991e96aee55e2069a75c70a1a4e94ba4905b67ade
case "$LABEL/$ARM" in
 lake-s/replicate-a) priorhash=73e26cbd1951fcc5bf9112fc4e4ac6c80ad3ef8252522e5995ecc5aa166caf05;;
 lake-s/replicate-b) priorhash=1653cdaa862d0d8b91f9460ce7a54fc517f1df5d0413fff74eb89729c9d73013;;
 grass-u/replicate-a) priorhash=e271d5edb31d50c22f657733a9254b7d0569919a7f1017f7f7755961ab0e4ead;;
 grass-u/replicate-b) priorhash=93df7be2756500dda4f78a4b2f4e134aa471b99d87aa858ab6b979e6a1f96d59;;
 *) exit 2;;
esac
test "$(sha256sum prior/evidence.sha256|cut -d' ' -f1)" = "$priorhash"
test "$(git rev-parse HEAD)" = "$src";test "$(git rev-parse 'HEAD^{tree}')" = "$tree";test "$(git -C .r328-proof rev-parse HEAD)" = "$GITHUB_SHA"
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

python3 .r328-proof/experiments/fungal-low-reserve-r328/review.py pair prior proof
