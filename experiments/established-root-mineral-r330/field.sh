#!/usr/bin/env bash
set -euo pipefail
lab=.r330-proof/experiments/whole-seed-pocket-r316
src=e614268410156524599eac1d78f204b9e817d289
tree=1ee5e966ff4c34e70884cc944ecb43ce88589757
mkdir -p proof
(cd prior && sha256sum --strict --check evidence.sha256)
test "$(head -1 prior/source)" = a285cd01b9dda390fd1d0a9a15e93e6afe2bf13b
test "$(cat prior/binary.sha256)" = 00da017b1428e7ff61a43625becad090a2e06a29ea01075c0f55e261263ad20d
case "$LABEL/$ARM" in
 lake-s/replicate-a) priorhash=3e5b82a8db050863bc108eef403e1c6c8b15a8e3f859d6bbb234f7e7a49f8560;;
 lake-s/replicate-b) priorhash=da156200a4ea3c5b914eb12ead2110eacb290fded5e27190047cb5bf814eddc7;;
 grass-u/replicate-a) priorhash=deffdde79e67bcfe5a1ac10f879bccb79560ceec4f0dd4137f1405cc42f9453f;;
 grass-u/replicate-b) priorhash=0123b88014a0b370a82fcb30beac4082af6a0dfd5a332cf494ebbabf53dc7439;;
 *) exit 2;;
esac
test "$(sha256sum prior/evidence.sha256|cut -d' ' -f1)" = "$priorhash"
test "$(git rev-parse HEAD)" = "$src";test "$(git rev-parse 'HEAD^{tree}')" = "$tree";test "$(git -C .r330-proof rev-parse HEAD)" = "$GITHUB_SHA"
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

python3 .r330-proof/experiments/established-root-mineral-r330/review.py pair prior proof
