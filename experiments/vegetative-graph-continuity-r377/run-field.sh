#!/usr/bin/env bash
set -euo pipefail
lab=.next-proof/experiments/vegetative-graph-continuity-r377
src=487829c2306577b865e9ca0add3657da7ddad113
tree=d2a11a3681add01af0df8e35a6458ed5f7cf8156
mkdir -p proof
test "$GITHUB_REPOSITORY" = SeptYagu/sandspiel;test "$GITHUB_REF" = refs/heads/dot/test-visible-seed-own-water-r292
test "$(git rev-parse HEAD)" = "$src";test "$(git rev-parse 'HEAD^{tree}')" = "$tree";test "$(git -C .next-proof rev-parse HEAD)" = "$GITHUB_SHA";test -z "$(git diff --name-only)"
(cd build && sha256sum --strict --check evidence.sha256);(cd old && sha256sum --strict --check evidence.sha256)
test "$(head -1 build/source)" = "$GITHUB_SHA";test "$(sed -n '2p' build/source)" = "$src";test "$(sed -n '3p' build/source)" = "$tree"
test "$(head -1 old/source)" = 52e8c2d461a6e3125f12deeb1d8883cb078740d1;test "$(sed -n '2p' old/source)" = "$src";test "$(sed -n '3p' old/source)" = "$tree"
test "$(sha256sum build/sandtable-native|cut -d' ' -f1)" = "$(cat build/binary.sha256)"
grep -Fq 'R377_ACTUAL_VEGETATIVE_GRAPH squarePaths=32 realIntermediateReplacementNoProof=32 independentSameStampNoProof=32 samePhysicalIdentityAndRng=true' build/native.log
case "$PROFILE" in
 grass)
 test "$(sha256sum old/evidence.sha256|cut -d' ' -f1)" = 76bf6fb4abd01f22227646f514a9385d357d734da95095430bfd08e73b85fb85
 test "$(sha256sum old/opening.json|cut -d' ' -f1)" = 7abe1d3fb4799186012e0f4421f0b21a755d38584c6bcd3fabdfc2ece1bc2beb
 test "$(sha256sum old/comparison.json|cut -d' ' -f1)" = 5a544eeae13cc3c7ffb8c3fd5039f2f47f8c1c1d9cad3b4a937d29fc3ef6c3be ;;
 wet)
 test "$(sha256sum old/evidence.sha256|cut -d' ' -f1)" = ad29ab08727be9d474813a398e9c03e1578660d75a37c5c0c4f294762feb9328
 test "$(sha256sum old/opening.json|cut -d' ' -f1)" = 67985d759e4f5137ebb16dea4ebdaf50769faf98e5a93c9f1c4d3c0227f6871a
 test "$(sha256sum old/comparison.json|cut -d' ' -f1)" = a583c341bd99d90ae310b919770b28ff1704039165ed5fda3979b5a6c75b7e85 ;;
 *) exit 2 ;;
esac
printf '%s\n' "$GITHUB_SHA" "$src" "$tree" >proof/source;cp build/binary.sha256 proof/
cp old/opening.json old/opening.json.eligible.json proof/;cp old/comparison.json proof/original-comparison.json
cp old/evidence.sha256 proof/original-r376-field-evidence.sha256;cp old/source proof/original-r376-source
chmod +x build/sandtable-native
R364_WORLD="$PWD/proof/opening.json" R364_RESULT="$PWD/proof/result.json" R364_MODE=upper-operation-graph build/sandtable-native lifetime::r364_appetite_field::r364_measure_direct100_actual_seed_appetite --exact --ignored --nocapture --test-threads=1 >proof/native.log 2>&1 || { tail -80 proof/native.log;exit 1; }
grep -Fq 'test result: ok. 1 passed; 0 failed' proof/native.log
python3 "$lab/review.py" field proof
