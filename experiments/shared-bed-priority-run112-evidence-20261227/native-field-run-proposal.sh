#!/usr/bin/env bash
# Inactive independent native identity research proposal; no formal/publication path.
set -euo pipefail
ARM="${1:?arm}";MAP="${2:?map}"
case "$ARM" in stock) F=();; priority) F=(--features shared-bed-seed-last-unit-priority);; *) exit 2;;esac
case "$MAP" in grass-300|wet-300) :;; *) exit 2;;esac
BASE=b72407973f07b6cbf9f27c7c98d2657ae0729b01
R="$GITHUB_WORKSPACE/research"
E="$R/experiments/shared-bed-priority-run112-evidence-20261227"
PRE="$R/experiments/seed-canopy-side-real-evidence-20261227"
PATCH="$R/experiments/shared-bed-last-unit-priority-proposal-20261227/sand-shared-bed-last-unit-priority-candidate-20261227.patch"
P="$GITHUB_WORKSPACE/proof";LOCK="$GITHUB_WORKSPACE/prior-v330"
mkdir -p "$P"
test "$GITHUB_REPOSITORY" = SeptYagu/sandspiel
test "$GITHUB_REF" = refs/heads/dot/test-visible-seed-own-water-r292
test "$(git -C "$R" rev-parse HEAD)" = "$GITHUB_SHA"
cd "$GITHUB_WORKSPACE/source"
test "$(git rev-parse HEAD)" = "$BASE"
test "$(git rev-parse HEAD^{tree})" = 97eb4c1a6122f6d29b3f6d3ec4472ee50c5881e9
test -z "$(git status --porcelain)"
test "$(git hash-object .github/workflows/uz801-release.yml)" = 26267c49aa72e5fab9d9df69f7fe6de040e46ea1
test "$(git hash-object crate/src/lifetime.rs)" = da3f318f7717edf11690fb30ae1b90594504962a
(cd "$LOCK" && sha256sum --strict --check evidence.sha256)
test "$(sha256sum "$LOCK/Cargo.lock"|cut -d' ' -f1)" = a70fee1f7582c1e1be6b099a11bc65d85bbaedac690da15b8034f067a23befdd
test "$(sha256sum "$LOCK/candidate.wasm"|cut -d' ' -f1)" = 87c818e03d87c709eb87b3eeb3b474c7579de770cd76b3e88d8b4858f950744d
cp "$LOCK/Cargo.lock" crate/Cargo.lock
if [[ "$ARM" == priority ]]; then
 test "$(git hash-object "$PATCH")" = e007990390f630465f9e4f76653746648109de04
 git apply --check "$PATCH";git apply "$PATCH";git add -- crate/Cargo.toml crate/src/botany.rs crate/src/shared_bed.rs
 test "$(git write-tree)" = f7fa3138ae4dce6be68be97dfa019877f7abfd84
else
 test "$(git write-tree)" = 97eb4c1a6122f6d29b3f6d3ec4472ee50c5881e9
fi
PHYSICS_TREE="$(git write-tree)"
python3 "$E/native-field-decoder.py" "$E" "$PRE" "$ARM" "$MAP" "$RUNNER_TEMP/native-input" >"$P/inputs.json"
# Entirely test-only module under lifetime, which is already cfg(test).
test "$(git hash-object crate/src/lifetime.rs)" = da3f318f7717edf11690fb30ae1b90594504962a
test ! -e crate/src/lifetime/shared_bed_actual_mother_field.rs
cp "$E/native-mother-field-test.rs" crate/src/lifetime/shared_bed_actual_mother_field.rs
printf '\nmod shared_bed_actual_mother_field;\n' >> crate/src/lifetime.rs
git add -- crate/src/lifetime.rs crate/src/lifetime/shared_bed_actual_mother_field.rs
git diff --cached --name-only | LC_ALL=C sort >"$P/source-paths"
if [[ "$ARM" == priority ]]; then
 printf '%s\n' crate/Cargo.toml crate/src/botany.rs crate/src/lifetime.rs crate/src/lifetime/shared_bed_actual_mother_field.rs crate/src/shared_bed.rs | diff - "$P/source-paths"
else
 printf '%s\n' crate/src/lifetime.rs crate/src/lifetime/shared_bed_actual_mother_field.rs | diff - "$P/source-paths"
fi
{
 printf 'researchHead=%s\nsource=%s\nphysicsTree=%s\nobserverTestTree=%s\narm=%s\nmap=%s\n' "$GITHUB_SHA" "$BASE" "$PHYSICS_TREE" "$(git write-tree)" "$ARM" "$MAP"
 printf 'independentTrueIdentityResearchOnly=true\nnoProduction=true\nnoPublication=true\nnoDeployment=true\nnotFormalQualification=true\n'
 rustc --version;cargo --version
 git diff --cached --numstat
} >"$P/provenance.txt"
cp "$E/native-mother-field-test.rs" "$P/exact-test-only-module.rs"
export GITHUB_SHA="$BASE"
export SAND_NATIVE_FIELD_OPENING="$RUNNER_TEMP/native-input/opening"
export SAND_NATIVE_FIELD_D1="$RUNNER_TEMP/native-input/d1.json"
export SAND_NATIVE_FIELD_WASM_DAILY="$RUNNER_TEMP/native-input/actual-wasm-daily.ndjson"
export SAND_NATIVE_FIELD_OUT="$P/actual-field"
export SAND_NATIVE_FIELD_ARM="$ARM"
snapshot(){
 { date -u --iso-8601=seconds;cat /proc/loadavg;head -n1 /proc/stat;grep -E '^(MemTotal|MemAvailable):' /proc/meminfo
 for n in /sys/fs/cgroup/cpu.max /sys/fs/cgroup/cpu.stat /sys/fs/cgroup/memory.current /sys/fs/cgroup/memory.peak; do if test -r "$n";then printf '%s\n' "$n";cat "$n";fi;done
 } >"$1"
}
snapshot "$P/before.txt"
rc=0
/usr/bin/time -v -o "$P/native-field.time" cargo test --release --locked --manifest-path crate/Cargo.toml "${F[@]}" --lib actual_independent_shared_bed_100_founder_lineage_field -- --ignored --nocapture >"$P/native-field.log" 2>&1 || rc=$?
printf 'actual-native-field=%s\n' "$rc" >"$P/status.txt"
snapshot "$P/after.txt"
cmp crate/Cargo.lock "$LOCK/Cargo.lock"
exit "$rc"
