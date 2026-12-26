#!/usr/bin/env bash
set -euo pipefail
lab=.r357-proof/experiments/seed-fertile-immigration-r357
src=25501d760297072fd4c5821b811e2c76031cff00
tree=d7022cbf9930ddd079772b86b8db9671f0bb124d
mkdir -p proof
test "$GITHUB_REPOSITORY" = SeptYagu/sandspiel;test "$GITHUB_REF" = refs/heads/dot/test-visible-seed-own-water-r292
test "$(git rev-parse HEAD)" = "$src";test "$(git rev-parse 'HEAD^{tree}')" = "$tree";test "$(git -C .r357-proof rev-parse HEAD)" = "$GITHUB_SHA";test -z "$(git diff --name-only)"
(cd build && sha256sum --strict --check evidence.sha256)
test "$(head -1 build/source)" = "$GITHUB_SHA";test "$(sed -n '2p' build/source)" = "$src";test "$(sed -n '3p' build/source)" = "$tree"
test "$(sha256sum build/sandtable-native|cut -d' ' -f1)" = "$(cat build/binary.sha256)"
grep -Fq 'test result: ok. 201 passed; 0 failed; 22 ignored' build/native-full.log
printf '%s\n' "$GITHUB_SHA" "$src" "$tree" >proof/source
cp build/binary.sha256 proof/
cp "$lab/open.mjs" tests/r357-natural-fertile-opening.mjs
node tests/r357-natural-fertile-opening.mjs "$ENVIRONMENT" "$SEED" "$RECIPE" proof/opening.json
chmod +x build/sandtable-native
R357_WORLD="$PWD/proof/opening.json" R357_RESULT="$PWD/proof/result.json" build/sandtable-native lifetime::r357_fertile_seed_arrival::r357_measure_actual_fertile_seed_arrival_pair --exact --ignored --nocapture --test-threads=1 >proof/native.log 2>&1 || { tail -80 proof/native.log;exit 1; }
grep -Fq 'test result: ok. 1 passed; 0 failed' proof/native.log
python3 "$lab/review.py" field proof
