#!/usr/bin/env bash
set -euo pipefail
lab=.r319-proof/experiments/whole-seed-pocket-r316
src=e614268410156524599eac1d78f204b9e817d289
tree=1ee5e966ff4c34e70884cc944ecb43ce88589757
mkdir -p proof
(cd prior && sha256sum --strict --check evidence.sha256)
test "$(head -1 prior/source)" = b03cd193792a561db0993b77c28a6aea4dc3b314
test "$(cat prior/binary.sha256)" = b197e4a033437044ba537c2e05083d8e540e15ca538a608d174b77fc97fd028c
case "$LABEL/$ARM" in
 lake-s/replicate-a) priorhash=51a13a3731bbd3557cee9c6f7a5b91c8d9460f8d222164e1654a2f94d558ffa4;;
 lake-s/replicate-b) priorhash=9b988be84674019d39e6e6202a7f612792a23c0a1febf60e6b2d1cbba9a9675a;;
 grass-u/replicate-a) priorhash=0eb10e5249379f897bf2187a7769bacaf50590f3e922f06c3995aa8bc2d346c6;;
 grass-u/replicate-b) priorhash=b7dd87141b470f1c712583c2a5cfc366579bbf3d2f7bd10ab089e774adc89b17;;
 *) exit 2;;
esac
test "$(sha256sum prior/evidence.sha256|cut -d' ' -f1)" = "$priorhash"
test "$(git rev-parse HEAD)" = "$src";test "$(git rev-parse 'HEAD^{tree}')" = "$tree";test "$(git -C .r319-proof rev-parse HEAD)" = "$GITHUB_SHA"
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
export R210_OPEN="$PWD/open" R210_CASE="$LABEL" R210_ARM="$ARM" R210_RESULT="$PWD/proof/native.json" R316_MODE="four-detour"
build/sandtable-native lifetime::stock_hundred_planted_r210::r210_stock_hundred_painted_seeds --exact --ignored --nocapture --test-threads=1 >proof/native.log 2>&1 || { tail -160 proof/native.log;exit 1; }
grep -q 'test result: ok. 1 passed; 0 failed' proof/native.log
test -s proof/native.json

python3 .r319-proof/experiments/seed-side-collision-r319/review.py pair prior proof
