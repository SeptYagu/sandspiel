#!/usr/bin/env bash
set -euo pipefail
lab=.next-proof/experiments/real-young-settlement-r381
src=487829c2306577b865e9ca0add3657da7ddad113
tree=d2a11a3681add01af0df8e35a6458ed5f7cf8156
mkdir -p proof
test "$GITHUB_REPOSITORY" = SeptYagu/sandspiel;test "$GITHUB_REF" = refs/heads/dot/test-visible-seed-own-water-r292
test "$(git rev-parse HEAD)" = "$src";test "$(git rev-parse 'HEAD^{tree}')" = "$tree";test "$(git -C .next-proof rev-parse HEAD)" = "$GITHUB_SHA";test -z "$(git diff --name-only)"
(cd build && sha256sum --strict --check evidence.sha256);(cd old && sha256sum --strict --check evidence.sha256)
test "$(head -1 build/source)" = "$GITHUB_SHA";test "$(sed -n '2p' build/source)" = "$src";test "$(sed -n '3p' build/source)" = "$tree"
test "$(head -1 old/source)" = 532ca58883c53b51d36845f37ee0c8b917657bb8;test "$(sed -n '2p' old/source)" = "$src";test "$(sed -n '3p' old/source)" = "$tree"
test "$(sha256sum build/sandtable-native|cut -d' ' -f1)" = "$(cat build/binary.sha256)"
grep -Fq 'R381_REAL_YOUNG_SETTLEMENT actualFallsToRealSoilOrOrganic=32 actualMatureMissingBedObstructedClumpExistingRootHazardsRealClaimNeutral=144 samePaidWaterMineralAndRng=true' build/native.log
case "$PROFILE" in
 grass)
 test "$(sha256sum old/evidence.sha256|cut -d' ' -f1)" = 8662c3ded2611c3e56f543c71ceeec65c81b27a83b467859c31b348ce504e2d7
 test "$(sha256sum old/opening.json|cut -d' ' -f1)" = 7abe1d3fb4799186012e0f4421f0b21a755d38584c6bcd3fabdfc2ece1bc2beb
 test "$(sha256sum old/comparison.json|cut -d' ' -f1)" = 28d10f07d8b79bbc548d390387cf15324548211a8e199ec24c2967a7248cd39d ;;
 wet)
 test "$(sha256sum old/evidence.sha256|cut -d' ' -f1)" = b6bc321628e6f831b40fd7861723d0afbe1f1d978249c2c1d2c0fff078c2b516
 test "$(sha256sum old/opening.json|cut -d' ' -f1)" = 67985d759e4f5137ebb16dea4ebdaf50769faf98e5a93c9f1c4d3c0227f6871a
 test "$(sha256sum old/comparison.json|cut -d' ' -f1)" = 4c8cc22f1a0d812cb0fcbbaff723ab91e248f23e19d457f87088b52d30b9c61d ;;
 *) exit 2 ;;
esac
printf '%s\n' "$GITHUB_SHA" "$src" "$tree" >proof/source;cp build/binary.sha256 proof/
cp old/opening.json old/opening.json.eligible.json proof/;cp old/comparison.json proof/original-comparison.json
cp old/evidence.sha256 proof/original-r379-field-evidence.sha256;cp old/source proof/original-r379-source
chmod +x build/sandtable-native
R364_WORLD="$PWD/proof/opening.json" R364_RESULT="$PWD/proof/result.json" R364_MODE=upper-operation-graph-cold-reserve-young-settle build/sandtable-native lifetime::r364_appetite_field::r364_measure_direct100_actual_seed_appetite --exact --ignored --nocapture --test-threads=1 >proof/native.log 2>&1 || { tail -80 proof/native.log;exit 1; }
grep -Fq 'test result: ok. 1 passed; 0 failed' proof/native.log
python3 "$lab/review.py" field proof
