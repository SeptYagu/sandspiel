#!/usr/bin/env bash
set -euo pipefail
lab=.r326-proof/experiments/whole-seed-pocket-r316
src=e614268410156524599eac1d78f204b9e817d289
tree=1ee5e966ff4c34e70884cc944ecb43ce88589757
mkdir -p proof
(cd prior && sha256sum --strict --check evidence.sha256)
test "$(head -1 prior/source)" = 6723231959b0ebe9b0dd070cc12904b9670e48d4
test "$(cat prior/binary.sha256)" = 345503ea83b6d6c24573c85bb54d4811f0225c70187b0169b451e084498f736b
case "$LABEL/$ARM" in
 lake-s/replicate-a) priorhash=3bca5c6a2ca9ad33a849340d6f21997e8d02f4f2c8e70fe7bcd5c1df9c9a436f;;
 lake-s/replicate-b) priorhash=e2dffa2bd451f0d988ec729e83ef2569b6aa6e6c528561e50360ef0190063e02;;
 grass-u/replicate-a) priorhash=061adad0b4abad4ca2bf6ac510fccf7f96230676dddc7ade4b496a6199e54c99;;
 grass-u/replicate-b) priorhash=b2b50bbed68639c691682affa8e6bfba2f5eb28e5514191f26b3e081bf41d49d;;
 *) exit 2;;
esac
test "$(sha256sum prior/evidence.sha256|cut -d' ' -f1)" = "$priorhash"
test "$(git rev-parse HEAD)" = "$src";test "$(git rev-parse 'HEAD^{tree}')" = "$tree";test "$(git -C .r326-proof rev-parse HEAD)" = "$GITHUB_SHA"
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

python3 .r326-proof/experiments/seed-wet-destination-r326/review.py pair prior proof
