#!/usr/bin/env bash
set -euo pipefail
src=90e80063b939cf5e95f2aa19f6f16497f1e9bde8
base=25501d760297072fd4c5821b811e2c76031cff00
tree=51eeb67980ed35cc649139d29fdb610363377f13
mkdir -p proof
test "$GITHUB_REPOSITORY" = SeptYagu/sandspiel;test "$GITHUB_REF" = refs/heads/dot/test-visible-seed-own-water-r292
test "$(git rev-parse HEAD)" = "$src";test "$(git rev-parse HEAD^)" = "$base";test "$(git rev-parse 'HEAD^{tree}')" = "$tree"
(cd build && sha256sum --strict --check evidence.sha256)
(cd prior && sha256sum --strict --check evidence.sha256)
test "$(head -1 build/source)" = "$GITHUB_SHA";test "$(sed -n '2p' build/source)" = "$src";test "$(sed -n '3p' build/source)" = "$tree"
test "$(head -1 prior/source)" = 6ad82b173a6bfe5dae4f074b0107561b2674df71;test "$(sed -n '2p' prior/source)" = "$base"
test "$(sha256sum build/sandtable-native|cut -d' ' -f1)" = "$(cat build/binary.sha256)"
python3 - <<'PY'
from pathlib import Path
import json,os,hashlib
p=Path('prior');x=json.loads((p/'result.json').read_text());o=json.loads((p/'opening.json').read_text())
assert x['actualRecipe']==o['recipe']==os.environ['RECIPE'] and x['actualEnvironment']==o['environment']==os.environ['ENVIRONMENT']
assert x['actualExactOpeningSHA256']==hashlib.sha256((p/'opening.json').read_bytes()).hexdigest()
assert len(x['fertileSeedArrival']['actualDaily'])==9 and x['fertileSeedArrival']['actualNovelFertileSeedArrivalReceipts']
PY
printf '%s\n' "$GITHUB_SHA" "$src" "$tree" "$base" >proof/source
cp build/binary.sha256 proof/;cp prior/evidence.sha256 proof/prior-original-field-evidence.sha256
cp prior/source proof/prior-original-source
sha256sum prior/opening.json prior/result.json >proof/prior-original-inputs.sha256
chmod +x build/sandtable-native
R357_WORLD="$PWD/prior/opening.json" R357_EXPECTED="$PWD/prior/result.json" R357_FINAL_RESULT="$PWD/proof/result.json" build/sandtable-native lifetime::r357_final_physical_witness::r357_confirm_exact_default_physical_trajectory --exact --ignored --nocapture --test-threads=1 >proof/native.log 2>&1 || { tail -80 proof/native.log;exit 1; }
grep -Fq 'test result: ok. 1 passed; 0 failed' proof/native.log
