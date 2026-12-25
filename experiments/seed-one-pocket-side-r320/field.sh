#!/usr/bin/env bash
set -euo pipefail
lab=.r320-proof/experiments/whole-seed-pocket-r316
src=e614268410156524599eac1d78f204b9e817d289
tree=1ee5e966ff4c34e70884cc944ecb43ce88589757
mkdir -p proof
(cd prior && sha256sum --strict --check evidence.sha256)
test "$(head -1 prior/source)" = b03cd193792a561db0993b77c28a6aea4dc3b314
test "$(cat prior/binary.sha256)" = b197e4a033437044ba537c2e05083d8e540e15ca538a608d174b77fc97fd028c
case "$LABEL/$ARM" in
 lake-s/replicate-a) priorhash=d1c6c2a8bf96c15dae3f0fc5c2f7abf290dd805b713fb9420741c32874010dae;;
 lake-s/replicate-b) priorhash=a0199cf78b8d5b8b22b10ffb26130f14ea30cebfbb18800ff88a425a32510c68;;
 grass-u/replicate-a) priorhash=9c20a9cf506f86fbc5a5691c744bf6247c000425501c7d228a98ab09f609b647;;
 grass-u/replicate-b) priorhash=5f4197bf38185bca0fcf702471660098b59ceebae55c8f673c352f05160d0925;;
 *) exit 2;;
esac
test "$(sha256sum prior/evidence.sha256|cut -d' ' -f1)" = "$priorhash"
test "$(git rev-parse HEAD)" = "$src";test "$(git rev-parse 'HEAD^{tree}')" = "$tree";test "$(git -C .r320-proof rev-parse HEAD)" = "$GITHUB_SHA"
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
export R210_OPEN="$PWD/open" R210_CASE="$LABEL" R210_ARM="$ARM" R210_RESULT="$PWD/proof/native.json" R316_MODE="one-detour"
build/sandtable-native lifetime::stock_hundred_planted_r210::r210_stock_hundred_painted_seeds --exact --ignored --nocapture --test-threads=1 >proof/native.log 2>&1 || { tail -160 proof/native.log;exit 1; }
grep -q 'test result: ok. 1 passed; 0 failed' proof/native.log
test -s proof/native.json

python3 .r320-proof/experiments/seed-one-pocket-side-r320/review.py pair prior proof
