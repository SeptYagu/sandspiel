#!/usr/bin/env bash
set -euo pipefail
LAB=experiments/map-funded-seedbed-r283b
BASE=c0a9989bf46a017ad2b7622f29aab4996f78e347
GEOMETRY_HEAD=326df29b7d928cf8f56c1f295dcae7b946d0d026
GEOMETRY_BASE=f4988b72eff444076e6930b6861575f9dd451ba1
mkdir -p proof
test "$(git rev-parse HEAD)" = "$GITHUB_SHA"
test "$(git rev-parse HEAD^)" = "$BASE"
printf '%s\n' "$GITHUB_SHA" "$BASE" >proof/source
(cd build && sha256sum --strict --check evidence.sha256)
cmp proof/source build/source
grep -Eq 'test result: ok\. [1-9][0-9]* passed; 0 failed' build/guard.log
(cd old-structure && sha256sum --strict --check evidence.sha256)
test "$(sed -n '1p' old-structure/source)" = bf8bb85691834446a3b2901170b8584fb32e9248
test "$(sed -n '2p' old-structure/source)" = 823754cd5ba6b3e8a19c540dee8305d1aacd6559
(cd selection && sha256sum --strict --check evidence.sha256)
test "$(git -C .original283 rev-parse HEAD)" = "$GEOMETRY_HEAD"
test "$(git -C .original283 rev-parse HEAD^ )" = "$GEOMETRY_BASE"
test "$(sed -n '1p' selection/source)" = "$GEOMETRY_HEAD"
test "$(sed -n '2p' selection/source)" = "$GEOMETRY_BASE"
test "$(sha256sum selection/openings.json | cut -d' ' -f1)" = 43248f50e9afbaacd859ff0a6a0a534160f469d905e47e88790e34df87c9c923
test "$(sha256sum selection/structural.json | cut -d' ' -f1)" = 64fadf26e91265261ee0ab9993832bdc37ab2c2415183696335f688fc2658981
test "$(git hash-object .original283/experiments/map-funded-seedbed-r283/geometry.mjs)" = 87616b916511ae02745cad74bc57ba60516dc92f
node .original283/experiments/map-funded-seedbed-r283/geometry.mjs materialize old-structure "$CASE" selection "$RUNNER_TEMP/seedbed-input" >proof/setup.log
bin="$PWD/build/sandtable-native"
chmod u+x "$bin"
sha256sum "$bin" | cut -d' ' -f1 >proof/binary.sha256
cmp proof/binary.sha256 build/binary.sha256
one(){
 local a="$1";export MEADOW_NATIVE_INPUT="$RUNNER_TEMP/seedbed-input/$a"
 "$bin" lifetime::wet_bank_meadow_0123::wet_bank_meadow_0123_lineages --exact --ignored --nocapture --test-threads=1 >"proof/$a.raw.log" 2>&1 || { tail -100 "proof/$a.raw.log";return 1; }
 grep -q 'test result: ok. 1 passed; 0 failed' "proof/$a.raw.log"
 sed -E 's/^test lifetime::wet_bank_meadow_0123::wet_bank_meadow_0123_lineages \.\.\. (WET_BANK_NATIVE_)/\1/' "proof/$a.raw.log" >"proof/$a.log"
 test "$(grep -c '^WET_BANK_NATIVE_DAY ' "proof/$a.log")" -eq 43
 test "$(grep -c '^WET_BANK_NATIVE_RESIDUAL ' "proof/$a.log")" -eq 1
 test "$(grep -c '^WET_BANK_NATIVE_CLOSED ' "proof/$a.log")" -eq 1
}
one seedbed
if [ "$CASE" = 300-s1 ];then one balanced;fi
test "$(sha256sum "$bin" | cut -d' ' -f1)" = "$(cat proof/binary.sha256)"
