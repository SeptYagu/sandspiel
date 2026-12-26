#!/usr/bin/env bash
set -euo pipefail
lab=.next-proof/experiments/atomic-host-restore-r376
src=487829c2306577b865e9ca0add3657da7ddad113
tree=d2a11a3681add01af0df8e35a6458ed5f7cf8156
mkdir -p proof
test "$GITHUB_REPOSITORY" = SeptYagu/sandspiel;test "$GITHUB_REF" = refs/heads/dot/test-visible-seed-own-water-r292
test "$(git rev-parse HEAD)" = "$src";test "$(git rev-parse 'HEAD^{tree}')" = "$tree";test "$(git -C .next-proof rev-parse HEAD)" = "$GITHUB_SHA";test -z "$(git diff --name-only)"
(cd build && sha256sum --strict --check evidence.sha256);(cd old && sha256sum --strict --check evidence.sha256)
test "$(head -1 build/source)" = "$GITHUB_SHA";test "$(sed -n '2p' build/source)" = "$src";test "$(sed -n '3p' build/source)" = "$tree"
test "$(head -1 old/source)" = 74d4cece744225589babe5d3b1eca1f10e82229d;test "$(sed -n '2p' old/source)" = "$src";test "$(sed -n '3p' old/source)" = "$tree"
test "$(sha256sum build/sandtable-native|cut -d' ' -f1)" = "$(cat build/binary.sha256)"
grep -Fq 'R376_ACTUAL_ATOMIC_HOST parkedMiteConsumption=32 actualHazardProjection=32 actualDetachmentProjection=32 trueNeighborReplacementRejected=32 identicalPhysicalIdentityAndRng=true' build/native.log
case "$PROFILE" in
 grass)
 test "$(sha256sum old/evidence.sha256|cut -d' ' -f1)" = e125f3ac240bdfce8f8808e6c3ae1686340bf710f091aa645d0c0150e692dec9
 test "$(sha256sum old/opening.json|cut -d' ' -f1)" = 7abe1d3fb4799186012e0f4421f0b21a755d38584c6bcd3fabdfc2ece1bc2beb
 test "$(sha256sum old/comparison.json|cut -d' ' -f1)" = f68d8cf7a4777b39ecaae42a4510566a703d4354951a467a31f027d4631c3232 ;;
 wet)
 test "$(sha256sum old/evidence.sha256|cut -d' ' -f1)" = e87a14c28606d5d14dad7b8a74ca2b9dd2fc1ea0eb50ef43a33476c54b7ae47f
 test "$(sha256sum old/opening.json|cut -d' ' -f1)" = 67985d759e4f5137ebb16dea4ebdaf50769faf98e5a93c9f1c4d3c0227f6871a
 test "$(sha256sum old/comparison.json|cut -d' ' -f1)" = 4f5d3f18d98aba891d3880c725c26128f1257160b3c64eb9482b3635744d9c7f ;;
 *) exit 2 ;;
esac
printf '%s\n' "$GITHUB_SHA" "$src" "$tree" >proof/source;cp build/binary.sha256 proof/
cp old/opening.json old/opening.json.eligible.json proof/;cp old/comparison.json proof/original-comparison.json
cp old/evidence.sha256 proof/original-r374b-field-evidence.sha256;cp old/source proof/original-r374b-source
chmod +x build/sandtable-native
R364_WORLD="$PWD/proof/opening.json" R364_RESULT="$PWD/proof/result.json" R364_MODE=upper-operation-restored build/sandtable-native lifetime::r364_appetite_field::r364_measure_direct100_actual_seed_appetite --exact --ignored --nocapture --test-threads=1 >proof/native.log 2>&1 || { tail -80 proof/native.log;exit 1; }
grep -Fq 'test result: ok. 1 passed; 0 failed' proof/native.log
python3 "$lab/review.py" field proof
