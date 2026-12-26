#!/usr/bin/env bash
set -euo pipefail
lab=.next-proof/experiments/paid-proof-wet-one-r374
src=487829c2306577b865e9ca0add3657da7ddad113
tree=d2a11a3681add01af0df8e35a6458ed5f7cf8156
mkdir -p proof
test "$GITHUB_REPOSITORY" = SeptYagu/sandspiel;test "$GITHUB_REF" = refs/heads/dot/test-visible-seed-own-water-r292
test "$(git rev-parse HEAD)" = "$src";test "$(git rev-parse 'HEAD^{tree}')" = "$tree";test "$(git -C .next-proof rev-parse HEAD)" = "$GITHUB_SHA";test -z "$(git diff --name-only)"
(cd build && sha256sum --strict --check evidence.sha256);(cd old && sha256sum --strict --check evidence.sha256)
test "$(head -1 build/source)" = "$GITHUB_SHA";test "$(sed -n '2p' build/source)" = "$src";test "$(sed -n '3p' build/source)" = "$tree"
test "$(head -1 old/source)" = 4f4312a8cb0594fb2555ca1cac79525e1932c69f;test "$(sed -n '2p' old/source)" = "$src";test "$(sed -n '3p' old/source)" = "$tree"
test "$(sha256sum build/sandtable-native|cut -d' ' -f1)" = "$(cat build/binary.sha256)"
grep -Fq 'R374_WET_ONE neutral=620 paidMixedOne=92 denied=4944 total=5656' build/previous-r374-native.log
case "$MODE" in
 upper-operation-gated)
 grep -Fxq 'proof=pass' build/native-status.txt
 grep -Fq 'R374_ACTUAL_PROOF_GATE paidMarked=32 unmarkedTrueDenied=32 independentSameStampDenied=32 actualCoarseFallback=64 actualUnknownAgeYoungNoSeed=32' build/proof-native.log ;;
 upper-wet-one)
 grep -Fxq 'wet=pass' build/native-status.txt
 grep -Fq 'R374_ACTUAL_WET_ONE actualMixedPackets=32 paidRootEplus1=32 identicalActualMiteMeals=32 totalPairs=96' build/wet-native.log ;;
 *) exit 2;;
esac
case "$PROFILE" in
 grass)
 test "$(sha256sum old/evidence.sha256|cut -d' ' -f1)" = 40febee9548f7158b69ffde50e64b74fd8ce0d79ddea05c2fb4318250c2e250e
 test "$(sha256sum old/opening.json|cut -d' ' -f1)" = 7abe1d3fb4799186012e0f4421f0b21a755d38584c6bcd3fabdfc2ece1bc2beb
 test "$(sha256sum old/comparison.json|cut -d' ' -f1)" = 58c4a6cc32ff0ccadf023a3d8b553dd9a2131401fa7724ff77337a9b1d3f6c5e ;;
 wet)
 test "$(sha256sum old/evidence.sha256|cut -d' ' -f1)" = 157c8e34045fe5f1979759567107c40468e2f290485beaeb4addc7e9831d11c2
 test "$(sha256sum old/opening.json|cut -d' ' -f1)" = 67985d759e4f5137ebb16dea4ebdaf50769faf98e5a93c9f1c4d3c0227f6871a
 test "$(sha256sum old/comparison.json|cut -d' ' -f1)" = c52ca6210963fc186487565b7c9c11586b2dd221bac4ec896d6f80f6a9e4e2ec ;;
 *) exit 2 ;;
esac
test "$MODE" = upper-operation-gated || test "$MODE" = upper-wet-one
printf '%s\n' "$GITHUB_SHA" "$src" "$tree" >proof/source;cp build/binary.sha256 proof/
cp old/opening.json old/opening.json.eligible.json proof/;cp old/comparison.json proof/original-comparison.json
cp old/evidence.sha256 proof/original-r373c-field-evidence.sha256;cp old/source proof/original-r373c-source
chmod +x build/sandtable-native
R364_WORLD="$PWD/proof/opening.json" R364_RESULT="$PWD/proof/result.json" R364_MODE="$MODE" build/sandtable-native lifetime::r364_appetite_field::r364_measure_direct100_actual_seed_appetite --exact --ignored --nocapture --test-threads=1 >proof/native.log 2>&1 || { tail -80 proof/native.log;exit 1; }
grep -Fq 'test result: ok. 1 passed; 0 failed' proof/native.log
python3 "$lab/review.py" field proof
