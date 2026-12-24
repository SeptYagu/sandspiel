#!/usr/bin/env bash
set -euo pipefail
LAB=experiments/map-balanced-two-basins-r280
mkdir -p proof
test "$(git rev-parse HEAD)" = "$GITHUB_SHA"
test "$(git rev-parse HEAD^)" = 823754cd5ba6b3e8a19c540dee8305d1aacd6559
printf '%s\n' "$GITHUB_SHA" "$(git rev-parse HEAD^)" >proof/source
test "$(git -C .prior275 rev-parse HEAD)" = 530599c5f1f8c5e317934fd921fcbd3fbe411a9e
(cd build && sha256sum --strict --check evidence.sha256)
cmp proof/source build/source
grep -Eq 'test result: ok\. [1-9][0-9]* passed; 0 failed' build/guard.log
(cd old-structure && sha256sum --strict --check evidence.sha256)
test "$(sed -n '1p' old-structure/source)" = 530599c5f1f8c5e317934fd921fcbd3fbe411a9e
test "$(sed -n '2p' old-structure/source)" = a2f1013b222618cce3249e27efb6b7dc5371b93b
(cd old-rim && sha256sum --strict --check evidence.sha256)
test "$(sed -n '1p' old-rim/source)" = 99f134ffe219d497dbefa4c72d085c162ec378ec
test "$(sed -n '2p' old-rim/source)" = 823754cd5ba6b3e8a19c540dee8305d1aacd6559
(cd selection && sha256sum --strict --check evidence.sha256)
cmp proof/source selection/source
node "$LAB/geometry.mjs" materialize old-structure old-rim "$CASE" selection "$RUNNER_TEMP/rim-input" >proof/setup.log
bin="$PWD/build/sandtable-native"
chmod u+x "$bin"
sha256sum "$bin" | cut -d' ' -f1 >proof/binary.sha256
cmp proof/binary.sha256 build/binary.sha256
one(){
 local a="$1";export MEADOW_NATIVE_INPUT="$RUNNER_TEMP/rim-input/$a"
 "$bin" lifetime::wet_bank_meadow_0123::wet_bank_meadow_0123_lineages --exact --ignored --nocapture --test-threads=1 >"proof/$a.raw.log" 2>&1 || { tail -100 "proof/$a.raw.log";return 1; }
 grep -q 'test result: ok. 1 passed; 0 failed' "proof/$a.raw.log"
 sed -E 's/^test lifetime::wet_bank_meadow_0123::wet_bank_meadow_0123_lineages \.\.\. (WET_BANK_NATIVE_)/\1/' "proof/$a.raw.log" >"proof/$a.log"
 test "$(grep -c '^WET_BANK_NATIVE_DAY ' "proof/$a.log")" -eq 43
 test "$(grep -c '^WET_BANK_NATIVE_RESIDUAL ' "proof/$a.log")" -eq 1
 test "$(grep -c '^WET_BANK_NATIVE_CLOSED ' "proof/$a.log")" -eq 1
}
one balanced
if [ "$CASE" = 300-s1 ];then one remote;fi
test "$(sha256sum "$bin" | cut -d' ' -f1)" = "$(cat proof/binary.sha256)"
