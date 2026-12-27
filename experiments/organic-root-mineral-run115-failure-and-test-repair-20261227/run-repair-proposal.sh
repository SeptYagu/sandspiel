#!/usr/bin/env bash
# Inactive existing research workflow proposal. No publisher or release.
set -euo pipefail
TASK="${1:?controlled or map}";case "$TASK" in controls|grass-300|wet-300):;;*)exit 2;;esac
BASE=b72407973f07b6cbf9f27c7c98d2657ae0729b01
R="$GITHUB_WORKSPACE/research";E="$R/experiments/organic-root-mineral-proposal-20261227"
N112="$R/experiments/shared-bed-priority-run112-evidence-20261227"
N113="$R/experiments/shared-bed-native-lineage-run113-evidence-20261227"
STOCK="$R/experiments/seed-canopy-side-real-evidence-20261227"
LOCK="$GITHUB_WORKSPACE/prior-v330";P="$GITHUB_WORKSPACE/proof"
mkdir -p "$P"
test "$GITHUB_REPOSITORY" = SeptYagu/sandspiel
test "$GITHUB_REF" = refs/heads/dot/test-visible-seed-own-water-r292
test "$(git -C "$R" rev-parse HEAD)" = "$GITHUB_SHA"
cd "$GITHUB_WORKSPACE/source"
test "$(git rev-parse HEAD)" = "$BASE"
test "$(git rev-parse HEAD^{tree})" = 97eb4c1a6122f6d29b3f6d3ec4472ee50c5881e9
test -z "$(git status --porcelain)"
test "$(git hash-object .github/workflows/uz801-release.yml)" = 26267c49aa72e5fab9d9df69f7fe6de040e46ea1
(cd "$LOCK" && sha256sum --strict --check evidence.sha256)
test "$(sha256sum "$LOCK/Cargo.lock"|cut -d' ' -f1)" = a70fee1f7582c1e1be6b099a11bc65d85bbaedac690da15b8034f067a23befdd
test "$(sha256sum "$LOCK/candidate.wasm"|cut -d' ' -f1)" = 87c818e03d87c709eb87b3eeb3b474c7579de770cd76b3e88d8b4858f950744d
cp "$LOCK/Cargo.lock" crate/Cargo.lock
# Exact static patch/source receipt hardcoded at preparation.
test "$(git hash-object crate/Cargo.toml)" = a599530be8c133981bc3474c5673be41f62eb294
test "$(git hash-object crate/src/botany.rs)" = 31fb7542bd415be46864545720be5a4d1ce141e9
test ! -e crate/src/root_organic_mineral_research.rs
test "$(git hash-object "$E/candidate.patch")" = 6b05fac0b3146c76268225b9f91542c5b9d4f2c7
git apply --check "$E/candidate.patch";git apply "$E/candidate.patch"
git add -- crate/Cargo.toml crate/src/botany.rs crate/src/root_organic_mineral_research.rs
test "$(git hash-object crate/Cargo.toml)" = 755468dc8e9a019e46929c793208c5429ad94c72
test "$(git hash-object crate/src/botany.rs)" = 26bcf26368f4a3fec8572e53edb9956142ef4f42
test "$(git hash-object crate/src/root_organic_mineral_research.rs)" = c139b38ddb6cdc0568cf5a92cb4265e92a5f721d
test "$(git write-tree)" = 40f1f01ed75378429b3636952c43b9ddeece382c
printf '%s\n' crate/Cargo.toml crate/src/botany.rs crate/src/root_organic_mineral_research.rs | diff - <(git diff --cached --name-only | LC_ALL=C sort)
cp "$E/candidate.patch" "$P/exact-candidate.patch"
REPAIR="$R/experiments/organic-root-mineral-run115-failure-and-test-repair-20261227"
test "$(git hash-object "$REPAIR/test-only-identity-read.patch")" = 892cd3b5ea5bbbf0add83f902513c855440e5285
test "$(sha256sum "$REPAIR/test-only-identity-read.patch"|cut -d' ' -f1)" = bb4a368547187ccf5c7458df4f6215596056a73e0bce9891d5257aab7851a722
git apply --check "$REPAIR/test-only-identity-read.patch";git apply "$REPAIR/test-only-identity-read.patch"
git add -- crate/src/root_organic_mineral_research.rs
test "$(git hash-object crate/src/root_organic_mineral_research.rs)" = 623a4b63d8cfc2a3776d76f9c69cf9fe2feecc5d
test "$(git write-tree)" = d7331bd37038e0a42a6a8e5a9f0f3c655fcaaed7
cp "$REPAIR/test-only-identity-read.patch" "$P/exact-test-only-identity-read.patch"
snapshot(){
 { date -u --iso-8601=seconds;cat /proc/loadavg;head -n1 /proc/stat;grep -E '^(MemTotal|MemAvailable):' /proc/meminfo
 for n in /sys/fs/cgroup/cpu.max /sys/fs/cgroup/cpu.stat /sys/fs/cgroup/memory.current /sys/fs/cgroup/memory.peak;do if test -r "$n";then printf '%s\n' "$n";cat "$n";fi;done
 } >"$1"
}
PHY="$(git write-tree)"
{
 printf 'researchHead=%s\noriginalPhysics=%s\ncandidateTree=%s\ntask=%s\n' "$GITHUB_SHA" "$BASE" "$PHY" "$TASK"
 printf 'independentNativeOnly=true\nnoProduction=true\nnoPublication=true\nnoDeployment=true\nnotFormalQualification=true\n'
 rustc --version;cargo --version;git diff --cached --numstat
} >"$P/provenance.txt"
export GITHUB_SHA="$BASE"
if [[ "$TASK" == controls ]];then
  rc_off=0;rc_on=0
  for arm in off on;do
    f=();if [[ "$arm" == on ]];then f=(--features grass-root-organic-mineral);fi
    snapshot "$P/before-$arm.txt"
    rc=0
    /usr/bin/time -v -o "$P/native-$arm.time" cargo test --release --locked --manifest-path crate/Cargo.toml "${f[@]}" --lib actual_root_organic_mineral_payment_and_true_branch_controls -- --nocapture >"$P/native-$arm.log" 2>&1 || rc=$?
    printf 'actual-native-%s=%s\n' "$arm" "$rc" >>"$P/status.txt"
    snapshot "$P/after-$arm.txt"
    if [[ "$arm" == off ]];then rc_off=$rc;else rc_on=$rc;fi
    cmp crate/Cargo.lock "$LOCK/Cargo.lock"
  done
  if ((rc_off!=0||rc_on!=0));then exit 1;fi
  python3 "$E/independent-control-review.py" "$P/native-off.log" "$P/native-on.log" >"$P/actual-control-summary.json"
  exit 0
fi
# The stock long-run is not repeated: the prior actual native #113 and WASM
# rows are decoded and sealed; this is only the new candidate physics.
test "$(git hash-object crate/src/lifetime.rs)" = da3f318f7717edf11690fb30ae1b90594504962a
test ! -e crate/src/root_organic_mineral_field_research.rs
test "$(git hash-object "$E/native-field-test.patch")" = b09317e9e67b1d5121ba485493d4be2b973edc60
git apply --check "$E/native-field-test.patch";git apply "$E/native-field-test.patch"
git add -- crate/src/lifetime.rs crate/src/root_organic_mineral_field_research.rs
test "$(git hash-object crate/src/lifetime.rs)" = da8ba0ab035fd9ac3b387cb6cba319670d34ae89
test "$(git hash-object crate/src/root_organic_mineral_field_research.rs)" = 2bb157ddf3b5c2cb20eeabdd5508eeaf81bf1599
test "$(git write-tree)" = 24f50e46940037297ad11461071c2a18ed1a981d
printf '%s\n' crate/Cargo.toml crate/src/botany.rs crate/src/lifetime.rs crate/src/root_organic_mineral_field_research.rs crate/src/root_organic_mineral_research.rs | diff - <(git diff --cached --name-only | LC_ALL=C sort)
cp "$E/native-field-test.patch" "$P/exact-native-field-test.patch"
printf 'observerTestTree=%s\n' "$(git write-tree)" >>"$P/provenance.txt"
test "$(git hash-object "$N112/native-field-decoder.py")" = f94365cae99ae2ea3c28a95475a47a38a3cc0cd8
python3 "$N112/native-field-decoder.py" "$N112" "$STOCK" stock "$TASK" "$RUNNER_TEMP/native-input" >"$P/actual-wasm-reference.json"
python3 "$E/decode-stock-native.py" "$N113" "$TASK" "$RUNNER_TEMP/native-input/actual-native-reference.ndjson" >"$P/actual-native-reference.json"
export SAND_NATIVE_FIELD_OPENING="$RUNNER_TEMP/native-input/opening"
export SAND_NATIVE_FIELD_WASM_DAILY="$RUNNER_TEMP/native-input/actual-wasm-daily.ndjson"
export SAND_NATIVE_FIELD_OUT="$P/actual-field"
snapshot "$P/before.txt"
rc=0
/usr/bin/time -v -o "$P/native-field.time" cargo test --release --locked --manifest-path crate/Cargo.toml --features grass-root-organic-mineral --lib actual_wet_litter_mineral_independent_100_founder_field -- --ignored --nocapture >"$P/native-field.log" 2>&1 || rc=$?
printf 'actual-native-field=%s\n' "$rc" >"$P/status.txt"
snapshot "$P/after.txt"
cmp crate/Cargo.lock "$LOCK/Cargo.lock"
if ((rc==0));then
 python3 "$E/review-actual-field.py" "$P/actual-field" "$RUNNER_TEMP/native-input/actual-native-reference.ndjson" >"$P/actual-field-summary.json"
fi
exit "$rc"
