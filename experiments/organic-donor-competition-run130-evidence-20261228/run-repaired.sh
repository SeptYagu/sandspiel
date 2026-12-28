#!/usr/bin/env bash
# Inactive locked formal-base test-only observer. No auto-activation.
set -euo pipefail
TASK="${1:?scene}";case "$TASK" in controls|grass-300|wet-300):;;*)exit 2;;esac
BASE=b3c50469510db35da72c80f4edbbe55bfe9caf03
R="$GITHUB_WORKSPACE/research";P="$GITHUB_WORKSPACE/proof"
Q="$R/experiments/organic-second-donor-competition-proposal-20261227"
F="$R/experiments/organic-root-mineral-proposal-20261227"
N126="$R/experiments/organic-v331-standalone-field-run126-evidence-20261227"
N112="$R/experiments/shared-bed-priority-run112-evidence-20261227"
STOCK="$R/experiments/seed-canopy-side-real-evidence-20261227"
mkdir -p "$P"
test "$GITHUB_REPOSITORY" = SeptYagu/sandspiel
test "$GITHUB_REF" = refs/heads/dot/test-visible-seed-own-water-r292
test "$(git -C "$R" rev-parse HEAD)" = "$GITHUB_SHA"
cd "$GITHUB_WORKSPACE/source"
test "$(git rev-parse HEAD)" = "$BASE"
test "$(git rev-parse HEAD^{tree})" = b2d64abc6c85461ecbc43b87c6914ae123d0b2d4
test -z "$(git status --porcelain)"
test "$(git hash-object .github/workflows/uz801-release.yml)" = 704b152de9867e802fc8023af51ced863cf7d114
test "$(git hash-object crate/src/root_organic_mineral_research.rs)" = a6fe157613120cdcd3fbdb5987e61f150c8f26d5
test "$(git hash-object crate/src/lifetime.rs)" = da3f318f7717edf11690fb30ae1b90594504962a
test ! -e crate/src/root_organic_mineral_field_research.rs
# Current formal source now tracks the exact qualified lock; no replacement
# or previous artifact access is necessary.
test "$(git hash-object crate/Cargo.lock)" = cabfbbdb1fc7a135f589bac0bb34b2a50a720b5c
test "$(sha256sum crate/Cargo.lock|cut -d' ' -f1)" = a70fee1f7582c1e1be6b099a11bc65d85bbaedac690da15b8034f067a23befdd
test "$(git hash-object "$F/native-field-test.patch")" = b09317e9e67b1d5121ba485493d4be2b973edc60
git apply --check "$F/native-field-test.patch";git apply "$F/native-field-test.patch"
test "$(git hash-object crate/src/lifetime.rs)" = da8ba0ab035fd9ac3b387cb6cba319670d34ae89
test "$(git hash-object crate/src/root_organic_mineral_field_research.rs)" = 2bb157ddf3b5c2cb20eeabdd5508eeaf81bf1599
test "$(git hash-object "$Q/test-only-competition-observer.patch")" = abb5028a77bcc56fb2aeb67f0df96702fff3bc04
git apply --check "$Q/test-only-competition-observer.patch";git apply "$Q/test-only-competition-observer.patch"
test "$(git hash-object crate/src/root_organic_mineral_research.rs)" = 2364e6b9cfafb86fa6ae3f5bc0297fc550e3cc84
test "$(git hash-object "$Q/test-only-competition-field.patch")" = c94ade2fb38c2402cc847431cf6d9d2ac67c3d87
git apply --check "$Q/test-only-competition-field.patch";git apply "$Q/test-only-competition-field.patch"
test "$(git hash-object crate/src/root_organic_mineral_field_research.rs)" = 868c61be534404afc5f0d8d6f47f4318695cecc4
git add -- crate/src/lifetime.rs crate/src/root_organic_mineral_research.rs crate/src/root_organic_mineral_field_research.rs
printf '%s\n' crate/src/lifetime.rs crate/src/root_organic_mineral_field_research.rs crate/src/root_organic_mineral_research.rs | diff - <(git diff --cached --name-only|LC_ALL=C sort)
test "$(git write-tree)" = aee2ce37888b81faf5a62d4b28eff1a0ec909aa3
# Exact #130 rustc missing log macro namespace only, not an ecology change.
FIX="$R/experiments/organic-donor-competition-run130-evidence-20261228/test-only-log-macro-scope.patch"
test "$(git hash-object "$FIX")" = b71073546f97648c04a39fb6617da9a906ddaab9
git apply --check --index "$FIX";git apply --index "$FIX"
test "$(git hash-object crate/src/root_organic_mineral_research.rs)" = 155e9d3688ea23f7fc01fa6aa868955be57944ec
test "$(git write-tree)" = 1eebcd03dcef219906473bc135a04bca2ec5163e
cp "$FIX" "$P/exact-test-log-repair.patch"
{
 printf 'researchHead=%s\nsource=%s\nactualObserverTree=%s\nscene=%s\n' "$GITHUB_SHA" "$BASE" "$(git write-tree)" "$TASK"
 printf 'priorActualOrdinaryRun=52155848055\nnoRuntimeChange=true\nnoFullD42Repeat=true\nnoPublication=true\nnoDeployment=true\nnotFormalQualification=true\n'
 rustc --version;cargo --version;git diff --cached --numstat
} >"$P/provenance.txt"
cp "$Q/test-only-competition-observer.patch" "$P/exact-observer.patch"
cp "$Q/test-only-competition-field.patch" "$P/exact-field.patch"
snapshot(){ { date -u --iso-8601=seconds;cat /proc/loadavg;head -n1 /proc/stat;grep -E '^(MemTotal|MemAvailable):' /proc/meminfo;for n in /sys/fs/cgroup/cpu.max /sys/fs/cgroup/cpu.stat /sys/fs/cgroup/memory.current /sys/fs/cgroup/memory.peak;do if test -r "$n";then printf '%s\n' "$n";cat "$n";fi;done; } >"$1"; }
snapshot "$P/before.txt";export GITHUB_SHA="$BASE"
rc=0
if [[ "$TASK" == controls ]];then
 /usr/bin/time -v -o "$P/native-controls.time" cargo test --release --locked --manifest-path crate/Cargo.toml --features grass-root-organic-second-reserve --lib actual_same_tick_competition_observer_controls -- --nocapture --test-threads=1 >"$P/native-controls.log" 2>&1 || rc=$?
 printf 'actual-native-controls=%s\n' "$rc" >"$P/status.txt"
 if ((rc==0));then
  python3 "$Q/review-controls.py" "$P/native-controls.log" >"$P/actual-controls-summary.json" || rc=$?
  printf 'actual-control-review=%s\n' "$rc" >>"$P/status.txt"
 fi
else
 test "$(git hash-object "$N112/native-field-decoder.py")" = f94365cae99ae2ea3c28a95475a47a38a3cc0cd8
 python3 "$N112/native-field-decoder.py" "$N112" "$STOCK" stock "$TASK" "$RUNNER_TEMP/native-input" >"$P/actual-original-opening.json"
 python3 "$Q/decode-reference126.py" "$N126" "$TASK" "$RUNNER_TEMP/prior-field" >"$P/actual-original-field-reference.json"
 export SAND_NATIVE_FIELD_OPENING="$RUNNER_TEMP/native-input/opening"
 export SAND_DONOR_COMPETITION_REFERENCE="$RUNNER_TEMP/prior-field"
 export SAND_NATIVE_FIELD_OUT="$P/actual-field"
 if [[ "$TASK" == grass-300 ]];then export SAND_DONOR_COMPETITION_TARGET_DAY=20;else export SAND_DONOR_COMPETITION_TARGET_DAY=29;fi
 /usr/bin/time -v -o "$P/native-prefix.time" cargo test --release --locked --manifest-path crate/Cargo.toml --features grass-root-organic-second-reserve --lib actual_organic_second_donor_competition_prefix -- --ignored --nocapture --test-threads=1 >"$P/native-prefix.log" 2>&1 || rc=$?
 printf 'actual-native-prefix=%s\n' "$rc" >"$P/status.txt"
 if ((rc==0));then
  python3 "$Q/review-competition.py" "$P/actual-field" "$RUNNER_TEMP/prior-field" "$SAND_DONOR_COMPETITION_TARGET_DAY" >"$P/actual-prefix-summary.json" || rc=$?
  printf 'actual-prefix-review=%s\n' "$rc" >>"$P/status.txt"
 fi
fi
git diff HEAD --exit-code -- crate/Cargo.lock
test "$(git hash-object crate/Cargo.lock)" = cabfbbdb1fc7a135f589bac0bb34b2a50a720b5c
snapshot "$P/after.txt";exit "$rc"
