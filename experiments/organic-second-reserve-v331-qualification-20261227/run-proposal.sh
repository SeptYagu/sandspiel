#!/usr/bin/env bash
# Existing research workflow only. Current v331 isolated eligibility, not publisher.
set -euo pipefail
ARM="${1:?arm}";case "$ARM" in off) F=();;root) F=(--features grass-root-organic-mineral);;second) F=(--features grass-root-organic-second-reserve);;*)exit 2;;esac
BASE=cf73d78a2c3fee45b278e8b75c3c3d4600ac9645
BASE_TREE=e6386a067e9278e6003db3cae6fdd68275d360b6
R="$GITHUB_WORKSPACE/research";E="$R/experiments/organic-second-reserve-v331-qualification-20261227"
LOCK="$GITHUB_WORKSPACE/prior-v330";P="$GITHUB_WORKSPACE/proof"
OLD="$R/experiments/natural-food-chain-arrival-map03-20261227"
mkdir -p "$P"
test "$GITHUB_REPOSITORY" = SeptYagu/sandspiel
test "$GITHUB_REF" = refs/heads/dot/test-visible-seed-own-water-r292
test "$(git -C "$R" rev-parse HEAD)" = "$GITHUB_SHA"
cd "$GITHUB_WORKSPACE/source"
test "$(git rev-parse HEAD)" = "$BASE"
test "$(git rev-parse HEAD^{tree})" = "$BASE_TREE"
test -z "$(git status --porcelain)"
test "$(git hash-object .github/workflows/uz801-release.yml)" = 26267c49aa72e5fab9d9df69f7fe6de040e46ea1
test "$(git hash-object crate/Cargo.toml)" = 4813e7196b77c39287848f8b58cde6cc42187a5c
test "$(git hash-object crate/src/botany.rs)" = 31fb7542bd415be46864545720be5a4d1ce141e9
test "$(git hash-object crate/src/species.rs)" = 580051e0590efd366a113cb4c273761015d9b777
test "$(git hash-object crate/src/scenarios.rs)" = 888e9c8bad806986260119b727f35506bf53cad0
test ! -e crate/src/root_organic_mineral_research.rs
(cd "$LOCK" && sha256sum --strict --check evidence.sha256)
test "$(sha256sum "$LOCK/Cargo.lock"|cut -d' ' -f1)" = a70fee1f7582c1e1be6b099a11bc65d85bbaedac690da15b8034f067a23befdd
test "$(sha256sum "$LOCK/candidate.wasm"|cut -d' ' -f1)" = 87c818e03d87c709eb87b3eeb3b474c7579de770cd76b3e88d8b4858f950744d
test "$(sed -n '2p' "$LOCK/source")" = b72407973f07b6cbf9f27c7c98d2657ae0729b01
cp "$LOCK/Cargo.lock" crate/Cargo.lock
test "$(git hash-object "$E/standalone-candidate.patch")" = 154360ca0cbf650c2c7db5f221adb5987a6cfa84
test "$(sha256sum "$E/standalone-candidate.patch"|cut -d' ' -f1)" = 16530a059fab83b9fe9150fa0f4370cb71fc239c6369849b7d4908c081919830
git apply --check "$E/standalone-candidate.patch";git apply "$E/standalone-candidate.patch"
git add -- crate/Cargo.toml crate/src/botany.rs crate/src/root_organic_mineral_research.rs
printf '%s\n' crate/Cargo.toml crate/src/botany.rs crate/src/root_organic_mineral_research.rs | diff - <(git diff --cached --name-only | LC_ALL=C sort)
test "$(git hash-object crate/Cargo.toml)" = 7f559149412f56c992cd87ed28499dcdea781cec
test "$(git hash-object crate/src/botany.rs)" = 26bcf26368f4a3fec8572e53edb9956142ef4f42
test "$(git hash-object crate/src/root_organic_mineral_research.rs)" = a6fe157613120cdcd3fbdb5987e61f150c8f26d5
test "$(git write-tree)" = 4b880c6688b60e2bc7978a9e19c02879269ebaaa
test "$(git hash-object crate/src/species.rs)" = 580051e0590efd366a113cb4c273761015d9b777
test "$(git hash-object crate/src/scenarios.rs)" = 888e9c8bad806986260119b727f35506bf53cad0
python3 - <<'PY'
import subprocess,tomllib
from pathlib import Path
old=tomllib.loads(subprocess.check_output(['git','show','HEAD:crate/Cargo.toml']).decode())
new=tomllib.loads(Path('crate/Cargo.toml').read_text())
assert new['features'].pop('grass-root-organic-mineral')==[]
assert new['features'].pop('grass-root-organic-second-reserve')==['grass-root-organic-mineral']
assert old==new and new['features']['default']==['console_error_panic_hook']
PY
{
 printf 'researchHead=%s\nsource=%s\nsourceTree=%s\ncandidateTree=%s\narm=%s\n' "$GITHUB_SHA" "$BASE" "$BASE_TREE" "$(git write-tree)" "$ARM"
 printf 'formalCurrentPublicWasmSHA=%s\n' 87c818e03d87c709eb87b3eeb3b474c7579de770cd76b3e88d8b4858f950744d
 printf 'currentOfficialRun=52134143946\ncurrentOfficialDist=517ec87d0ccb9e79e78a90c2475008bde5b0d006\n'
 printf 'mechanicalResearchOptionsExcluded=true\ndefaultChanged=false\nnoPublication=true\nnoDeployment=true\nnotFullFormalGate=true\n'
 rustc --version;cargo --version;wasm-pack --version;node --version;git diff --cached --numstat
} >"$P/provenance.txt"
cp "$E/standalone-candidate.patch" "$P/exact-candidate.patch"
snapshot(){ { date -u --iso-8601=seconds;cat /proc/loadavg;head -n1 /proc/stat;grep -E '^(MemTotal|MemAvailable):' /proc/meminfo;for n in /sys/fs/cgroup/cpu.max /sys/fs/cgroup/cpu.stat /sys/fs/cgroup/memory.current /sys/fs/cgroup/memory.peak;do if test -r "$n";then printf '%s\n' "$n";cat "$n";fi;done; } >"$1"; }
snapshot "$P/before.txt"
export GITHUB_SHA="$BASE"
FAIL=0
run(){ local label="$1";shift;local rc=0;/usr/bin/time -v -o "$P/$label.time" "$@" >"$P/$label.log" 2>&1 || rc=$?;printf '%s=%s\n' "$label" "$rc" >>"$P/status.txt";if ((rc!=0));then FAIL=1;fi;return "$rc"; }
run native-suite cargo test --release --locked --manifest-path crate/Cargo.toml "${F[@]}" --lib -- --show-output || :
run native-replay cargo test --release --locked --manifest-path crate/Cargo.toml "${F[@]}" --lib native_replay -- --nocapture || :
if [[ "$ARM" == second ]];then
 run existing-side-composition cargo test --release --locked --manifest-path crate/Cargo.toml --features seed-open-side-clearance,seed-canopy-open-side-clearance,grass-root-organic-second-reserve --lib open_side -- --nocapture || :
fi
if run wasm-pack wasm-pack build ./crate --target bundler --release --out-dir "$RUNNER_TEMP/standalone-pkg" -- --locked "${F[@]}";then
 mapfile -t ws < <(find "$RUNNER_TEMP/standalone-pkg" -type f -name '*_bg.wasm')
 test "${#ws[@]}" = 1; cp "${ws[0]}" "$P/actual.wasm"
 export EXPECT_WASM_SHA="$(sha256sum "$P/actual.wasm"|cut -d' ' -f1)"
 printf '%s\n' "$EXPECT_WASM_SHA" >"$P/wasm.sha256"
 if [[ "$ARM" == off ]];then run exact-current-default-wasm cmp "$P/actual.wasm" "$LOCK/candidate.wasm" || :;fi
 run paired-replay node "$OLD/sand-natural-arrival-factor-paired-replay-20261227.cjs" "$P/actual.wasm" "$P/native-replay.log" || :
 run historical-replay node tests/engine-replay.cjs "$P/actual.wasm" "$P/native-replay.log" || :
 run mineral-ledger node tests/mineral-ledger.cjs "$P/actual.wasm" || :
 run grass-stage node tests/grass-stage-census.cjs "$P/actual.wasm" || :
 run straight-material node tests/straight-material.cjs "$P/actual.wasm" || :
 run forest-native-wasm node tests/forest-parity.cjs "$P/actual.wasm" "$P/native-suite.log" || :
 if run public-native-wasm node "$E/public-wasm-controls.cjs" "$P/actual.wasm" "$P/native-suite.log" "$ARM";then
  cp "$P/public-native-wasm.log" "$P/actual-public-wasm.ndjson"
 fi
fi
if [[ "$ARM" == off ]];then
 run save-and-observations bash -c 'node tests/worldgen.mjs && node tests/world-opening-season.mjs && node tests/random-checkpoint.mjs && node tests/age-checkpoint.mjs && node tests/shared-bed-format.mjs && node tests/recovery-format.mjs && node tests/world-backup.mjs && node tests/grass-seed-birth-observation.mjs && node tests/grass-reproduction-csv.mjs && node tests/animal-event-csv.mjs' || :
fi
cmp crate/Cargo.lock "$LOCK/Cargo.lock"
snapshot "$P/after.txt";exit "$FAIL"
