#!/usr/bin/env bash
set -euo pipefail
lab=.next-proof/experiments/public-hydrated-cold-r380
mkdir -p proof
test "$GITHUB_REPOSITORY" = SeptYagu/sandspiel;test "$GITHUB_REF" = refs/heads/dot/test-visible-seed-own-water-r292
test "$(git -C .next-proof rev-parse HEAD)" = "$GITHUB_SHA"
case "$MODE" in
 old) src=7785737819c4df3d0ac164e7c6e971bc114be69f;tree=a2cf3b7d0cbc84e2a7eeb6ab7aad953ca1910e39 ;;
 cold-rest) src=a358c7aedbac4c5c2dceeaefbee6bb47f7ad9d8c;tree=571815fb750f6408759a265614530c76779df744 ;;
 *) exit 2 ;;
esac
(cd build && sha256sum --strict --check evidence.sha256);(cd opening && sha256sum --strict --check evidence.sha256)
test "$(head -1 build/source)" = "$GITHUB_SHA";test "$(sed -n '2p' build/source)" = "$src";test "$(sed -n '3p' build/source)" = "$tree";test "$(sed -n '4p' build/source)" = "$MODE"
test "$(git rev-parse HEAD)" = "$src";test "$(git rev-parse 'HEAD^{tree}')" = "$tree"
test "$(sha256sum build/sandtable-native|cut -d' ' -f1)" = "$(cat build/binary.sha256)"
if test "$MODE" = cold-rest;then grep -Fq 'R380_REAL_PUBLIC_GENEROUS_HYDRATED_COLD restedPaidFourDay=32 originalE37 newE49 warmDryYoungOldHazardExpiryNeutral=96 unchangedWaterMineralIdentityRng=true' build/native.log;fi
test "$(head -1 opening/source)" = a541ed990119244ee8bc1319bf2fd6b142adb18f
case "$PROFILE" in
 grass)
 test "$(sha256sum opening/evidence.sha256|cut -d' ' -f1)" = b47f87a5f781de2c6a5cc525499ff6f6a6b260932a03c2b209f6db43f1f23e36
 test "$(sha256sum opening/opening.json|cut -d' ' -f1)" = 7abe1d3fb4799186012e0f4421f0b21a755d38584c6bcd3fabdfc2ece1bc2beb ;;
 wet)
 test "$(sha256sum opening/evidence.sha256|cut -d' ' -f1)" = 9ffbff87c35cb6bd416476c0450973eb9963239b5f03dd064ec72b07ac736db7
 test "$(sha256sum opening/opening.json|cut -d' ' -f1)" = 67985d759e4f5137ebb16dea4ebdaf50769faf98e5a93c9f1c4d3c0227f6871a ;;
 *) exit 2 ;;
esac
cp build/source build/binary.sha256 proof/;cp opening/opening.json opening/opening.json.eligible.json proof/
cp opening/evidence.sha256 proof/original-r377-opening-evidence.sha256;cp opening/source proof/original-r377-opening-source
chmod +x build/sandtable-native
R380_MODE="$MODE" R380_WORLD="$PWD/proof/opening.json" R380_RESULT="$PWD/proof/result.json" build/sandtable-native lifetime::r380_coarse_field::r380_measure_direct100_production_coarse --exact --ignored --nocapture --test-threads=1 >proof/native.log 2>&1 || { tail -100 proof/native.log;exit 1; }
grep -Fq 'R380_REAL_PUBLIC_COARSE_100 exact sealed opening, actual100 F0, normal age, no quarter activation or added nutrition' proof/native.log
grep -Fq 'test result: ok. 1 passed; 0 failed' proof/native.log
python3 "$lab/review.py" field proof
