#!/usr/bin/env bash
# INACTIVE: one test-only original stock observation, no release.
set -euo pipefail
BASE=b72407973f07b6cbf9f27c7c98d2657ae0729b01
R="$GITHUB_WORKSPACE/research"
E="$R/experiments/true-founder-fertility-gate-probe-proposal-20261227"
N112="$R/experiments/shared-bed-priority-run112-evidence-20261227"
N113="$R/experiments/shared-bed-native-lineage-run113-evidence-20261227"
STOCK="$R/experiments/seed-canopy-side-real-evidence-20261227"
PATCH="$E/test-only-gate-probe.patch"
LOCK="$GITHUB_WORKSPACE/prior-v330"
P="$GITHUB_WORKSPACE/proof"
mkdir -p "$P"
test "$GITHUB_REPOSITORY" = SeptYagu/sandspiel
test "$GITHUB_REF" = refs/heads/dot/test-visible-seed-own-water-r292
test "$(git -C "$R" rev-parse HEAD)" = "$GITHUB_SHA"
cd "$GITHUB_WORKSPACE/source"
test "$(git rev-parse HEAD)" = "$BASE"
test "$(git rev-parse HEAD^{tree})" = 97eb4c1a6122f6d29b3f6d3ec4472ee50c5881e9
test -z "$(git status --porcelain)"
test "$(git hash-object .github/workflows/uz801-release.yml)" = 26267c49aa72e5fab9d9df69f7fe6de040e46ea1
test "$(git hash-object crate/src/botany.rs)" = 31fb7542bd415be46864545720be5a4d1ce141e9
test "$(git hash-object crate/src/lifetime.rs)" = da3f318f7717edf11690fb30ae1b90594504962a
test "$(git hash-object "$PATCH")" = 2a0045d5fd990039dcc689e85cd0503f376e3cd0
test "$(sha256sum "$PATCH"|cut -d' ' -f1)" = 9da5e687edab14a6de6ef17806cc2952465848645b07f2f5b5834cf6c9e7c461
(cd "$LOCK" && sha256sum --strict --check evidence.sha256)
test "$(sha256sum "$LOCK/Cargo.lock"|cut -d' ' -f1)" = a70fee1f7582c1e1be6b099a11bc65d85bbaedac690da15b8034f067a23befdd
test "$(sha256sum "$LOCK/candidate.wasm"|cut -d' ' -f1)" = 87c818e03d87c709eb87b3eeb3b474c7579de770cd76b3e88d8b4858f950744d
cp "$LOCK/Cargo.lock" crate/Cargo.lock
git apply --check "$PATCH";git apply "$PATCH"
git add -- crate/src/botany.rs crate/src/lifetime.rs crate/src/lifetime/founder_gate_probe.rs crate/src/lifetime/shared_bed_actual_mother_field.rs
printf '%s\n' crate/src/botany.rs crate/src/lifetime.rs crate/src/lifetime/founder_gate_probe.rs crate/src/lifetime/shared_bed_actual_mother_field.rs | diff - <(git diff --cached --name-only | LC_ALL=C sort)
test "$(git hash-object crate/src/botany.rs)" = f55b42f9b3f44f046163fcad3e0bd23044cb3136
test "$(git hash-object crate/src/lifetime.rs)" = 061d34f1521a314e6094f4448817ea3044f07f43
test "$(git hash-object crate/src/lifetime/founder_gate_probe.rs)" = 42ceb1110eec490cce148c4a8ff7a63725e48129
test "$(git hash-object crate/src/lifetime/shared_bed_actual_mother_field.rs)" = 90e28d56b1635b2659556fdd5f3c741ee9612719
test "$(git write-tree)" = 6e5ad40286cf5544531c298fd1dc0defc0988e18
test "$(git hash-object "$N112/native-field-decoder.py")" = f94365cae99ae2ea3c28a95475a47a38a3cc0cd8
python3 "$N112/native-field-decoder.py" "$N112" "$STOCK" stock wet-300 "$RUNNER_TEMP/native-input" >"$P/actual-wasm-inputs.json"
python3 "$E/native-reference-decoder.py" "$N113" "$RUNNER_TEMP/native-input/actual-native-reference.ndjson" >"$P/actual-native-inputs.json"
{
 printf 'researchHead=%s\noriginalPhysics=%s\nobserverTestTree=%s\n' "$GITHUB_SHA" "$BASE" "$(git write-tree)"
 printf 'scope=actual-passive-wet-stock-D1-D26-native-reproduction-gates\nnoProduction=true\nnoPublication=true\nnoDeployment=true\nnotFormalQualification=true\n'
 rustc --version;cargo --version;git diff --cached --numstat
} >"$P/provenance.txt"
cp "$PATCH" "$P/exact-test-only.patch"
export GITHUB_SHA="$BASE"
export SAND_NATIVE_FIELD_OPENING="$RUNNER_TEMP/native-input/opening"
export SAND_NATIVE_FIELD_D1="$RUNNER_TEMP/native-input/d1.json"
export SAND_NATIVE_FIELD_WASM_DAILY="$RUNNER_TEMP/native-input/actual-wasm-daily.ndjson"
export SAND_NATIVE_GATE_NATIVE_REFERENCE="$RUNNER_TEMP/native-input/actual-native-reference.ndjson"
export SAND_NATIVE_FIELD_OUT="$P/actual-gate-field"
snapshot(){
 { date -u --iso-8601=seconds;cat /proc/loadavg;head -n1 /proc/stat;grep -E '^(MemTotal|MemAvailable):' /proc/meminfo
 for n in /sys/fs/cgroup/cpu.max /sys/fs/cgroup/cpu.stat /sys/fs/cgroup/memory.current /sys/fs/cgroup/memory.peak;do if test -r "$n";then printf '%s\n' "$n";cat "$n";fi;done
 } >"$1"
}
snapshot "$P/before.txt"
rc=0
/usr/bin/time -v -o "$P/native-probe.time" cargo test --release --locked --manifest-path crate/Cargo.toml --lib actual_wet_founder_gate_probe_matches_named_reference -- --ignored --nocapture >"$P/native-probe.log" 2>&1 || rc=$?
printf 'actual-native-probe=%s\n' "$rc" >"$P/status.txt"
snapshot "$P/after.txt"
cmp crate/Cargo.lock "$LOCK/Cargo.lock"
# Results parser runs only after actual successful original-command probe;
# failures retain original partial data without a synthetic success summary.
if ((rc==0));then
 python3 "$E/independent-review-probe.py" "$P/actual-gate-field" "$RUNNER_TEMP/native-input/actual-native-reference.ndjson" "$RUNNER_TEMP/native-input/actual-wasm-daily.ndjson" "$RUNNER_TEMP/native-input/d1.json" >"$P/independent-actual-summary.json"
fi
exit "$rc"
