#!/usr/bin/env bash
set -euo pipefail
lab=.next-proof/experiments/direct100-crown-r360
src=487829c2306577b865e9ca0add3657da7ddad113
tree=d2a11a3681add01af0df8e35a6458ed5f7cf8156
mkdir -p proof
test "$GITHUB_REPOSITORY" = SeptYagu/sandspiel;test "$GITHUB_REF" = refs/heads/dot/test-visible-seed-own-water-r292
test "$(git rev-parse HEAD)" = "$src";test "$(git rev-parse 'HEAD^{tree}')" = "$tree";test "$(git -C .next-proof rev-parse HEAD)" = "$GITHUB_SHA";test -z "$(git diff --name-only)"
(cd build && sha256sum --strict --check evidence.sha256)
test "$(head -1 build/source)" = "$GITHUB_SHA";test "$(sed -n '2p' build/source)" = "$src";test "$(sed -n '3p' build/source)" = "$tree"
test "$(sha256sum build/sandtable-native|cut -d' ' -f1)" = "$(cat build/binary.sha256)";test "$(cat build/mode)" = "$MODE"
printf '%s\n' "$GITHUB_SHA" "$src" "$tree" >proof/source;cp build/binary.sha256 proof/
cp "$lab/open.mjs" tests/r360-direct-founder-opening.mjs
node tests/r360-direct-founder-opening.mjs "$ENVIRONMENT" "$SEED" proof/opening.json
chmod +x build/sandtable-native
R360_WORLD="$PWD/proof/opening.json" R360_RESULT="$PWD/proof/result.json" build/sandtable-native lifetime::r360_ordinary_founder::r360_measure_direct100_ordinary_founder_plants --exact --ignored --nocapture --test-threads=1 >proof/native.log 2>&1 || { tail -80 proof/native.log;exit 1; }
grep -Fq 'test result: ok. 1 passed; 0 failed' proof/native.log
python3 - <<'PY'
import os,json
x=json.load(open('proof/result.json'));assert x['actualMode']==os.environ['MODE']
PY
python3 "$lab/review.py" field proof
