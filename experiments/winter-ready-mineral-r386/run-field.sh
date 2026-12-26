#!/usr/bin/env bash
set -euo pipefail
lab=experiments/winter-ready-mineral-r386
src=5548cfa0c9e2468d8f2d7223b7e242eab40bb03d
tree=a406be65fa053baa8ffe9f685da7236da2fa176c
mkdir -p proof
test "$GITHUB_REPOSITORY" = SeptYagu/sandspiel;test "$GITHUB_REF" = refs/heads/dot/test-visible-seed-own-water-r292;test "$(git rev-parse HEAD)" = "$GITHUB_SHA"
case "$SEED" in 13|14|15|17|18) ;; *)exit 2;;esac
(cd build && sha256sum --strict --check evidence.sha256)
test "$(head -1 build/source)" = "$GITHUB_SHA";test "$(sed -n '2p' build/source)" = "$src";test "$(sed -n '3p' build/source)" = "$tree"
test "$(sha256sum build/sandtable-native|cut -d' ' -f1)" = "$(cat build/binary.sha256)"
grep -Fq 'R386_ACTUAL_SPARE_MINERAL_SEED_PRIORITY visiblePaidOne=16 realParkedPaidOne=16 noSpareFrozenDeficitOtherFoodNeutral=144 twoConsumersOneSpareAndOriginalLastMineral=16 unchangedEnergyWaterDecayIdentity=true' build/native.log
printf '%s\n' "$GITHUB_SHA" "$src" "$tree" >proof/source;cp build/binary.sha256 proof/
cp build/evidence.sha256 proof/original-build-evidence.sha256
old="$PWD/prior-life/3-$SEED-0"
chmod +x build/sandtable-native
R386_PRIOR_WORLD="$old" R386_RESULT="$PWD/proof" build/sandtable-native lifetime::checkpoint::r386_actual_spare_mineral_seed_wait_winter_from_sealed_cold_opening --exact --ignored --nocapture --test-threads=1 >proof/native.log 2>&1 || { tail -120 proof/native.log;exit 1; }
grep -Fq 'test result: ok. 1 passed; 0 failed' proof/native.log
python3 "$lab/review.py" field proof "$old" prior-r385
