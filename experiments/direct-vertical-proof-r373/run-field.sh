#!/usr/bin/env bash
set -euo pipefail
lab=.next-proof/experiments/direct-vertical-proof-r373
src=487829c2306577b865e9ca0add3657da7ddad113
tree=d2a11a3681add01af0df8e35a6458ed5f7cf8156
mkdir -p proof
test "$GITHUB_REPOSITORY" = SeptYagu/sandspiel;test "$GITHUB_REF" = refs/heads/dot/test-visible-seed-own-water-r292
test "$(git rev-parse HEAD)" = "$src";test "$(git rev-parse 'HEAD^{tree}')" = "$tree";test "$(git -C .next-proof rev-parse HEAD)" = "$GITHUB_SHA";test -z "$(git diff --name-only)"
(cd build && sha256sum --strict --check evidence.sha256)
test "$(head -1 build/source)" = "$GITHUB_SHA";test "$(sed -n '2p' build/source)" = "$src";test "$(sed -n '3p' build/source)" = "$tree"
test "$(sha256sum build/sandtable-native|cut -d' ' -f1)" = "$(cat build/binary.sha256)"
grep -Fq 'R373_ACTUAL_OPERATION_EDGE parityContexts=96 trueVertical=32 sameStampIndependentBrushCleared=32 sameSpeciesSameStampSwapCleared=32 noPhysicalOrRngChange=true' build/appetite-native.log
grep -Fq 'R373_SHARED_PROJECTION actualProjectionPrimitivePairs=32 sameOwnerPreservedButProofConservativelyCleared=32' build/appetite-native.log
printf '%s\n' "$GITHUB_SHA" "$src" "$tree" >proof/source;cp build/binary.sha256 proof/
test "$(git hash-object js/worldgen-recipe.mjs)" = 6579ef97859cfea9dda90427dac5c87f5ec62a75
cp "$lab/open.mjs" tests/r373-external-opening.mjs
node tests/r373-external-opening.mjs "$PROFILE" proof/opening.json
chmod +x build/sandtable-native
R364_WORLD="$PWD/proof/opening.json" R364_RESULT="$PWD/proof/result.json" R364_MODE="$MODE" build/sandtable-native lifetime::r364_appetite_field::r364_measure_direct100_actual_seed_appetite --exact --ignored --nocapture --test-threads=1 >proof/native.log 2>&1 || { tail -80 proof/native.log;exit 1; }
grep -Fq 'test result: ok. 1 passed; 0 failed' proof/native.log
python3 "$lab/review.py" field proof
