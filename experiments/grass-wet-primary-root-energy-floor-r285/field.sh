#!/usr/bin/env bash
set -euo pipefail
LAB=experiments/grass-wet-primary-root-energy-floor-r285
mkdir -p proof
test "$(git rev-parse HEAD)" = "$GITHUB_SHA"
test "$(git rev-parse HEAD^)" = 8d82235f24ff8fc1169010b9e5c86921f14d6c5f
printf '%s\n' "$(git rev-parse HEAD)" "$(git rev-parse HEAD^)" >proof/source
test "$(git -C .prior274 rev-parse HEAD)" = 85c92bba3a6373ce297ad3c9f929e67a9bceb1c3
(cd build && sha256sum --strict --check evidence.sha256)
cmp proof/source build/source
test "$(cat build/observer-source)" = "$(printf '%s\n' 85c92bba3a6373ce297ad3c9f929e67a9bceb1c3 8d82235f24ff8fc1169010b9e5c86921f14d6c5f)"
grep -q 'test result: ok. 1 passed; 0 failed' build/guard.log
(cd old-structure && sha256sum --strict --check evidence.sha256)
test "$(sed -n '1p' old-structure/source)" = 85c92bba3a6373ce297ad3c9f929e67a9bceb1c3
test "$(sed -n '2p' old-structure/source)" = b8aa15a7b5a40d67770dd7a12ae2c9c56e985974
node .prior274/experiments/map-fertile-hydration-r274/prepare.mjs materialize "$CASE" old-structure/openings.json "$RUNNER_TEMP/root-input" >proof/setup.log
bin="$PWD/build/sandtable-native"
chmod u+x "$bin"
sha256sum "$bin" | cut -d' ' -f1 >proof/binary.sha256
cmp proof/binary.sha256 build/binary.sha256
one(){
 local a="$1" mode="$2" name="$3";export MEADOW_NATIVE_INPUT="$RUNNER_TEMP/root-input/$a" PRIMARY_ROOT_MODE="$mode"
 "$bin" lifetime::wet_bank_meadow_0123::wet_bank_meadow_0123_lineages --exact --ignored --nocapture --test-threads=1 >"proof/$name.raw.log" 2>&1 || { tail -100 "proof/$name.raw.log";return 1; }
 grep -q 'test result: ok. 1 passed; 0 failed' "proof/$name.raw.log"
 sed -E 's/^test lifetime::wet_bank_meadow_0123::wet_bank_meadow_0123_lineages \.\.\. (WET_BANK_NATIVE_)/\1/' "proof/$name.raw.log" >"proof/$name.log"
 test "$(grep -c '^WET_BANK_NATIVE_DAY ' "proof/$name.log")" -eq 43
 test "$(grep -c '^WET_BANK_PRIMARY_ROOT_ENERGY ' "proof/$name.log")" -eq 1
 test "$(grep -c '^WET_BANK_NATIVE_CLOSED ' "proof/$name.log")" -eq 1
}
(one near candidate near)& p1=$!
(one nearwet candidate nearwet)& p2=$!
if [ "$CASE" = 300-s1 ];then (one near control control)& p3=$!;else p3=;fi
rc=0;wait "$p1" || rc=1;wait "$p2" || rc=1;if [ -n "$p3" ];then wait "$p3" || rc=1;fi;test "$rc" = 0
test "$(sha256sum "$bin" | cut -d' ' -f1)" = "$(cat proof/binary.sha256)"
