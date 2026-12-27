#!/usr/bin/env bash
# Inactive isolated experimental build; not the candidate of failed formal #110.
set -euo pipefail
ARM="${1:?arm}"
case "$ARM" in
 off) FEATURE=();;
 priority) FEATURE=(--features shared-bed-seed-last-unit-priority);;
 *) exit 2;;
esac
S=b72407973f07b6cbf9f27c7c98d2657ae0729b01
TREE=97eb4c1a6122f6d29b3f6d3ec4472ee50c5881e9
CANDIDATE=f7fa3138ae4dce6be68be97dfa019877f7abfd84
R="$GITHUB_WORKSPACE/research"
P="$R/experiments/shared-bed-last-unit-priority-proposal-20261227/sand-shared-bed-last-unit-priority-candidate-20261227.patch"
PROOF="$GITHUB_WORKSPACE/proof"
LOCK="$GITHUB_WORKSPACE/prior-v330"
REPLAY="$R/experiments/natural-food-chain-arrival-map03-20261227/sand-natural-arrival-factor-paired-replay-20261227.cjs"
mkdir -p "$PROOF"
test "$GITHUB_REPOSITORY" = SeptYagu/sandspiel
test "$GITHUB_REF" = refs/heads/dot/test-visible-seed-own-water-r292
test "$(git -C "$R" rev-parse HEAD)" = "$GITHUB_SHA"
cd "$GITHUB_WORKSPACE/source"
test "$(git rev-parse HEAD)" = "$S"
test "$(git rev-parse HEAD^{tree})" = "$TREE"
test -z "$(git status --porcelain)"
test "$(git hash-object .github/workflows/uz801-release.yml)" = 26267c49aa72e5fab9d9df69f7fe6de040e46ea1
test "$(git hash-object crate/Cargo.toml)" = a599530be8c133981bc3474c5673be41f62eb294
test "$(git hash-object crate/src/botany.rs)" = 31fb7542bd415be46864545720be5a4d1ce141e9
test "$(git hash-object crate/src/shared_bed.rs)" = 4b9a1cdae6081dca3c8350a4a36f294c410bc9ca
test "$(git hash-object "$P")" = e007990390f630465f9e4f76653746648109de04
test "$(sha256sum "$P"|cut -d' ' -f1)" = 41b3323c4a754235de10a2deec4c38471c5471a013eaa8daab92751fdc0617b6
(cd "$LOCK" && sha256sum --strict --check evidence.sha256)
test "$(sha256sum "$LOCK/Cargo.lock"|cut -d' ' -f1)" = a70fee1f7582c1e1be6b099a11bc65d85bbaedac690da15b8034f067a23befdd
test "$(sha256sum "$LOCK/candidate.wasm"|cut -d' ' -f1)" = 87c818e03d87c709eb87b3eeb3b474c7579de770cd76b3e88d8b4858f950744d
test "$(sed -n '2p' "$LOCK/source")" = "$S";test "$(sed -n '3p' "$LOCK/source")" = "$TREE"
cp "$LOCK/Cargo.lock" crate/Cargo.lock
git apply --check "$P";git apply "$P"
printf '%s\n' crate/Cargo.toml crate/src/botany.rs crate/src/shared_bed.rs | diff - <(git diff --name-only | LC_ALL=C sort)
test "$(git hash-object crate/Cargo.toml)" = ebbdf8bfde3ad53518da96c4e133abe3c4aa8095
test "$(git hash-object crate/src/botany.rs)" = 340b6880d2503c34bae1fb39de19244527f7b785
test "$(git hash-object crate/src/shared_bed.rs)" = 7dcf4e5c9748fd27edc330c341385899d0bb3e9d
python3 - <<'PY'
import subprocess,tomllib
from pathlib import Path
before=tomllib.loads(subprocess.check_output(['git','show','HEAD:crate/Cargo.toml']).decode())
after=tomllib.loads(Path('crate/Cargo.toml').read_text())
assert after['features'].pop('shared-bed-seed-last-unit-priority')==[]
assert before==after and after['features']['default']==['console_error_panic_hook']
PY
git add -- crate/Cargo.toml crate/src/botany.rs crate/src/shared_bed.rs
test "$(git write-tree)" = "$CANDIDATE"
{
 printf 'researchHead=%s\nsource=%s\nsourceTree=%s\nexperimentTree=%s\narm=%s\n' "$GITHUB_SHA" "$S" "$TREE" "$CANDIDATE" "$ARM"
 printf 'independentResearchOnly=true\nformalQualification=false\nnoPublication=true\nnoDeployment=true\ndefaultChanged=false\ncanopyAndMiteFactorsExcluded=true\n'
 rustc --version;cargo --version;wasm-pack --version;node --version;git diff --cached --numstat
} >"$PROOF/provenance.txt"
cp "$P" "$PROOF/candidate.patch"
FAIL=0
snapshot(){
 { date -u --iso-8601=seconds;cat /proc/loadavg;head -n1 /proc/stat;grep -E '^(MemTotal|MemAvailable):' /proc/meminfo
   for p in /sys/fs/cgroup/cpu.max /sys/fs/cgroup/cpu.stat /sys/fs/cgroup/memory.current /sys/fs/cgroup/memory.peak;do if test -r "$p";then printf '%s\n' "$p";cat "$p";fi;done
 } >"$1"
}
run(){
 local label="$1";shift;local rc=0
 snapshot "$PROOF/$label-before"
 /usr/bin/time -v -o "$PROOF/$label.time" "$@" >"$PROOF/$label.log" 2>&1 || rc=$?
 snapshot "$PROOF/$label-after"
 printf '%s=%s\n' "$label" "$rc" >>"$PROOF/status.txt"
 if ((rc!=0));then FAIL=1;fi
 return "$rc"
}
# Existing replay pins source b724. Provenance separately records exact experiment tree.
export GITHUB_SHA="$S"
run native-suite cargo test --release --locked --manifest-path crate/Cargo.toml "${FEATURE[@]}" --lib -- --show-output || :
run native-replay cargo test --release --locked --manifest-path crate/Cargo.toml "${FEATURE[@]}" --lib native_replay -- --nocapture || :
if [[ "$ARM" == off ]];then
 run native-history node tests/engine-replay.cjs --native "$PROOF/native-replay.log" || :
fi
if run wasm-pack wasm-pack build ./crate --target bundler --release --out-dir "$RUNNER_TEMP/shared-bed-pkg" -- --locked "${FEATURE[@]}";then
 mapfile -t ws < <(find "$RUNNER_TEMP/shared-bed-pkg" -type f -name '*_bg.wasm')
 test "${#ws[@]}" = 1
 cp "${ws[0]}" "$PROOF/actual.wasm"
 export SAND_RESEARCH_WASM="$PROOF/actual.wasm";export EXPECT_WASM_SHA="$(sha256sum "$SAND_RESEARCH_WASM"|cut -d' ' -f1)"
 printf '%s\n' "$EXPECT_WASM_SHA" >"$PROOF/wasm.sha256"
 if [[ "$ARM" == off ]];then
  run off-exact cmp "$PROOF/actual.wasm" "$LOCK/candidate.wasm" || :
 fi
 run paired-replay node "$REPLAY" "$SAND_RESEARCH_WASM" "$PROOF/native-replay.log" || :
 run historical-replay node tests/engine-replay.cjs "$SAND_RESEARCH_WASM" "$PROOF/native-replay.log" || :
 run mineral-ledger node tests/mineral-ledger.cjs "$SAND_RESEARCH_WASM" || :
 run grass-stage node tests/grass-stage-census.cjs "$SAND_RESEARCH_WASM" || :
 run straight-material node tests/straight-material.cjs "$SAND_RESEARCH_WASM" || :
 run forest-native-wasm node tests/forest-parity.cjs "$SAND_RESEARCH_WASM" "$PROOF/native-suite.log" || :
fi
cmp crate/Cargo.lock "$LOCK/Cargo.lock"
run save-and-observations bash -c 'node tests/worldgen.mjs && node tests/world-opening-season.mjs && node tests/random-checkpoint.mjs && node tests/age-checkpoint.mjs && node tests/shared-bed-format.mjs && node tests/recovery-format.mjs && node tests/world-backup.mjs && node tests/grass-seed-birth-observation.mjs && node tests/grass-reproduction-csv.mjs && node tests/animal-event-csv.mjs' || :
exit "$FAIL"
