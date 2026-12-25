#!/usr/bin/env bash
set -euo pipefail
lab=.r329-proof/experiments/whole-seed-pocket-r316
src=e614268410156524599eac1d78f204b9e817d289
tree=1ee5e966ff4c34e70884cc944ecb43ce88589757
mkdir -p proof
(cd prior && sha256sum --strict --check evidence.sha256)
test "$(head -1 prior/source)" = e5c844b066239647eaca049261afd1ff8329489f
test "$(cat prior/binary.sha256)" = 3854060b774665788e617f92b3ef0d05a566468b4327d5057b1f70c8a85356f0
case "$LABEL/$ARM" in
 lake-s/replicate-a) priorhash=25878cde78b6c0f72707921e0aa50e08a253b6ddb1b6aeeca82e7fcaae906d69;;
 lake-s/replicate-b) priorhash=786a55d7f30a2b5a4755b65e32be625f452928a5079e9f7eb3300e55354b3ce6;;
 grass-u/replicate-a) priorhash=f64fc12258de88c6e19729d5c2ebcf3550ad0ab1e20e4095cdbe7e52e624e878;;
 grass-u/replicate-b) priorhash=ee4d1c9fb144bb732cc3544bda02d247383a57a8b05fab203e3932874161f68c;;
 *) exit 2;;
esac
test "$(sha256sum prior/evidence.sha256|cut -d' ' -f1)" = "$priorhash"
test "$(git rev-parse HEAD)" = "$src";test "$(git rev-parse 'HEAD^{tree}')" = "$tree";test "$(git -C .r329-proof rev-parse HEAD)" = "$GITHUB_SHA"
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
export R210_OPEN="$PWD/open" R210_CASE="$LABEL" R210_ARM="$ARM" R210_RESULT="$PWD/proof/native.json" R316_MODE="one-full-bed-wet"
build/sandtable-native lifetime::stock_hundred_planted_r210::r210_stock_hundred_painted_seeds --exact --ignored --nocapture --test-threads=1 >proof/native.log 2>&1 || { tail -160 proof/native.log;exit 1; }
grep -q 'test result: ok. 1 passed; 0 failed' proof/native.log
test -s proof/native.json

python3 .r329-proof/experiments/root-secondary-mineral-r329/review.py pair prior proof
