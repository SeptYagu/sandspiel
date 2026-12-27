#!/usr/bin/env bash
set -euo pipefail
lab=.next-proof/experiments/direct-organic-root-water-preserve-last-r391
src=487829c2306577b865e9ca0add3657da7ddad113
tree=d2a11a3681add01af0df8e35a6458ed5f7cf8156
mkdir -p proof
test "$GITHUB_REPOSITORY" = SeptYagu/sandspiel;test "$GITHUB_REF" = refs/heads/dot/test-visible-seed-own-water-r292
test "$(git rev-parse HEAD)" = "$src";test "$(git rev-parse 'HEAD^{tree}')" = "$tree";test "$(git -C .next-proof rev-parse HEAD)" = "$GITHUB_SHA";test -z "$(git diff --name-only)"
(cd build && sha256sum --strict --check evidence.sha256);(cd old && sha256sum --strict --check evidence.sha256)
test "$(head -1 build/source)" = "$GITHUB_SHA";test "$(sed -n '2p' build/source)" = "$src";test "$(sed -n '3p' build/source)" = "$tree"
test "$(head -1 old/source)" = 07db335ffad24fce9011b0df4a0619907bc5674b;test "$(sed -n '2p' old/source)" = "$src";test "$(sed -n '3p' old/source)" = "$tree"
test "$(sha256sum build/sandtable-native|cut -d' ' -f1)" = "$(cat build/binary.sha256)"
grep -Fq 'R391_ACTUAL_LAST_DECAY_WATER protectedLast=32 exactOriginalOther=288 genuineSpareOrWetOrOutsideDecay=160 unchangedMineralEnergyOwnerRng=true' build/native.log
case "$PROFILE" in
 grass)
 test "$(sha256sum old/evidence.sha256|cut -d' ' -f1)" = 9b56c1aaf91b7c45082dc8093aaf83b674e781d007ee32dc72c5393daa70a0fd
 test "$(sha256sum old/opening.json|cut -d' ' -f1)" = 7abe1d3fb4799186012e0f4421f0b21a755d38584c6bcd3fabdfc2ece1bc2beb
 test "$(sha256sum old/comparison.json|cut -d' ' -f1)" = 221165e2f0b69db6cd9a8eb72af9940764b9bc68b135ed2e29468f0a33e03d8b ;;
 wet)
 test "$(sha256sum old/evidence.sha256|cut -d' ' -f1)" = 990e6f32b2f9ea8a002326de5cb060c3ac712d854601214c6d8e318cab8a46d0
 test "$(sha256sum old/opening.json|cut -d' ' -f1)" = 67985d759e4f5137ebb16dea4ebdaf50769faf98e5a93c9f1c4d3c0227f6871a
 test "$(sha256sum old/comparison.json|cut -d' ' -f1)" = 9d8176649c689642079384a4cc6698762217a5ab24724d67874663babeaefd9b ;;
 *) exit 2 ;;
esac
printf '%s\n' "$GITHUB_SHA" "$src" "$tree" >proof/source;cp build/binary.sha256 proof/
cp old/opening.json old/opening.json.eligible.json proof/;cp old/comparison.json proof/original-comparison.json
cp old/evidence.sha256 proof/original-r381-field-evidence.sha256;cp old/source proof/original-r381-source
# Preserve small, exact daily species counts from the already sealed old field,
# not another simulation or duplicated old result. Fungus/Organic food effects
# are observations, not a new ecological eligibility gate.
python3 - <<'PY'
from pathlib import Path
import json,hashlib,os
p=Path('old/result.json');b=p.read_bytes();h=hashlib.sha256(b).hexdigest()
assert h=={'grass':'4a7c55ca920476d2afd812ed469bb29e8832bbd63aa491c8d982d3c1e3fe1df1','wet':'739c31d87e149538f61514b7ac929ba95f30340e3f4f952be25a4296500d65ec'}[os.environ['PROFILE']]
old=json.loads(b);rows=[{'day':q['actualDay'],'tick':q['actualTick'],'species':q['actualSpeciesCounts']}for q in old['actualDaily']]
Path('proof/old-actual-daily-species.json').write_text(json.dumps({'originalResultSHA':h,'actualOldDailySpeciesRows':rows},sort_keys=True,indent=2)+'\n')
PY
chmod +x build/sandtable-native
R364_WORLD="$PWD/proof/opening.json" R364_RESULT="$PWD/proof/result.json" R364_MODE=upper-operation-graph-cold-reserve-young-settle-organic-water-preserve-last build/sandtable-native lifetime::r364_appetite_field::r364_measure_direct100_actual_seed_appetite --exact --ignored --nocapture --test-threads=1 >proof/native.log 2>&1 || { tail -80 proof/native.log;exit 1; }
grep -Fq 'test result: ok. 1 passed; 0 failed' proof/native.log
(cd prior-r383b && sha256sum --strict --check evidence.sha256)
python3 "$lab/review.py" field proof prior-r383b
