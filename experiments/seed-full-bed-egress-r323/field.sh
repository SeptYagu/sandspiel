#!/usr/bin/env bash
set -euo pipefail
lab=.r323-proof/experiments/whole-seed-pocket-r316
src=e614268410156524599eac1d78f204b9e817d289
tree=1ee5e966ff4c34e70884cc944ecb43ce88589757
mkdir -p proof
(cd prior && sha256sum --strict --check evidence.sha256)
test "$(head -1 prior/source)" = 46db9c6c6685deaecedd390e95121940971b0a9d
test "$(cat prior/binary.sha256)" = 178f330e621aa7c6cf451be081ef680cabdf397288020d27e5a1c98277354ef6
case "$LABEL/$ARM" in
 lake-s/replicate-a) priorhash=7b9169f78caa4b8658008c66f928c2a7d8132cbc3a0c1cc3ce341bfd2b5c57a9;;
 lake-s/replicate-b) priorhash=625d96f715bd5b1c74e8d02071cdf97bd518adcec2d2deb550b9812f2303331a;;
 grass-u/replicate-a) priorhash=92a05ede48633d2a9b2392b8d9c06f2f046094a7c744a899fb7c5d08d4e83c65;;
 grass-u/replicate-b) priorhash=d7a8d41b47970d93afc7d6c563c2e767550eb6dbfd9937cd597909d807c6c60a;;
 *) exit 2;;
esac
test "$(sha256sum prior/evidence.sha256|cut -d' ' -f1)" = "$priorhash"
test "$(git rev-parse HEAD)" = "$src";test "$(git rev-parse 'HEAD^{tree}')" = "$tree";test "$(git -C .r323-proof rev-parse HEAD)" = "$GITHUB_SHA"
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
export R210_OPEN="$PWD/open" R210_CASE="$LABEL" R210_ARM="$ARM" R210_RESULT="$PWD/proof/native.json" R316_MODE="one-full-bed-detour"
build/sandtable-native lifetime::stock_hundred_planted_r210::r210_stock_hundred_painted_seeds --exact --ignored --nocapture --test-threads=1 >proof/native.log 2>&1 || { tail -160 proof/native.log;exit 1; }
grep -q 'test result: ok. 1 passed; 0 failed' proof/native.log
test -s proof/native.json

python3 .r323-proof/experiments/seed-full-bed-egress-r323/review.py pair prior proof
