#!/usr/bin/env bash
set -euo pipefail
LAB=experiments/map-funded-seedbed-r283
BASE=f4988b72eff444076e6930b6861575f9dd451ba1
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
cmp proof/source selection/source
node "$LAB/geometry.mjs" materialize old-structure "$CASE" selection "$RUNNER_TEMP/seedbed-input" >proof/setup.log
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
