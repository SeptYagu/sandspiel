#!/usr/bin/env bash
set -euo pipefail
lab=.next-proof/experiments/quarter-paid-bridge-r361
src=487829c2306577b865e9ca0add3657da7ddad113
tree=d2a11a3681add01af0df8e35a6458ed5f7cf8156
mkdir -p proof
test "$GITHUB_REPOSITORY" = SeptYagu/sandspiel;test "$GITHUB_REF" = refs/heads/dot/test-visible-seed-own-water-r292
test "$(git rev-parse HEAD)" = "$src";test "$(git rev-parse 'HEAD^{tree}')" = "$tree";test "$(git -C .next-proof rev-parse HEAD)" = "$GITHUB_SHA";test -z "$(git diff --name-only)"
(cd build && sha256sum --strict --check evidence.sha256)
(cd baseline && sha256sum --strict --check evidence.sha256)
test "$(head -1 build/source)" = "$GITHUB_SHA";test "$(sed -n '2p' build/source)" = "$src";test "$(sed -n '3p' build/source)" = "$tree"
test "$(head -1 baseline/source)" = 5b2f2db5c367bda784e38d080b65b8fef1e3f117;test "$(sed -n '2p' baseline/source)" = "$src";test "$(sed -n '3p' baseline/source)" = "$tree"
test "$(sha256sum build/sandtable-native|cut -d' ' -f1)" = "$(cat build/binary.sha256)"
grep -Fq 'test result: ok. 203 passed; 0 failed; 22 ignored' build/native-full.log
printf '%s\n' "$GITHUB_SHA" "$src" "$tree" >proof/source;cp build/binary.sha256 proof/
cp baseline/opening.json proof/opening.json
cp baseline/comparison.json proof/original-r360-comparison.json;cp baseline/evidence.sha256 proof/original-r360-evidence.sha256
chmod +x build/sandtable-native
R361_WORLD="$PWD/proof/opening.json" R361_RESULT="$PWD/proof/result.json" R361_MODE="$MODE" build/sandtable-native lifetime::r361_quarter_field::r361_measure_direct100_paid_quarter_bank --exact --ignored --nocapture --test-threads=1 >proof/native.log 2>&1 || { tail -80 proof/native.log;exit 1; }
grep -Fq 'test result: ok. 1 passed; 0 failed' proof/native.log
python3 "$lab/review.py" field proof baseline
