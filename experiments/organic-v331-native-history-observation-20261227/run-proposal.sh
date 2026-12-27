#!/usr/bin/env bash
# Independent read-only research observation. No actual publication or rerun of old history.
set -euo pipefail
ARM="${1:?arm}";case "$ARM" in root) F=grass-root-organic-mineral;;second) F=grass-root-organic-second-reserve;;*)exit 2;;esac
BASE=cf73d78a2c3fee45b278e8b75c3c3d4600ac9645
R="$GITHUB_WORKSPACE/research";E="$R/experiments/organic-v331-native-history-observation-20261227";C="$R/experiments/organic-second-reserve-v331-qualification-20261227"
OLD="$R/experiments/organic-reserve-v331-run124-evidence-20261227";LOCK="$GITHUB_WORKSPACE/prior-v330";P="$GITHUB_WORKSPACE/proof"
mkdir -p "$P"
test "$GITHUB_REPOSITORY" = SeptYagu/sandspiel
test "$GITHUB_REF" = refs/heads/dot/test-visible-seed-own-water-r292
test "$(git -C "$R" rev-parse HEAD)" = "$GITHUB_SHA"
cd "$GITHUB_WORKSPACE/source"
test "$(git rev-parse HEAD)" = "$BASE"
test "$(git rev-parse HEAD^{tree})" = e6386a067e9278e6003db3cae6fdd68275d360b6
test -z "$(git status --porcelain)"
test "$(git hash-object .github/workflows/uz801-release.yml)" = 26267c49aa72e5fab9d9df69f7fe6de040e46ea1
test "$(git hash-object crate/Cargo.toml)" = 4813e7196b77c39287848f8b58cde6cc42187a5c
test "$(git hash-object crate/src/botany.rs)" = 31fb7542bd415be46864545720be5a4d1ce141e9
test "$(git hash-object crate/src/replay.rs)" = 3ba680cf4bb886159f7c2b0e31b883e7a76fcc74
test ! -e crate/src/root_organic_mineral_research.rs
(cd "$LOCK" && sha256sum --strict --check evidence.sha256)
test "$(sha256sum "$LOCK/Cargo.lock"|cut -d' ' -f1)" = a70fee1f7582c1e1be6b099a11bc65d85bbaedac690da15b8034f067a23befdd
test "$(sha256sum "$LOCK/candidate.wasm"|cut -d' ' -f1)" = 87c818e03d87c709eb87b3eeb3b474c7579de770cd76b3e88d8b4858f950744d
cp "$LOCK/Cargo.lock" crate/Cargo.lock
test "$(git hash-object "$C/standalone-candidate.patch")" = 154360ca0cbf650c2c7db5f221adb5987a6cfa84
test "$(sha256sum "$C/standalone-candidate.patch"|cut -d' ' -f1)" = 16530a059fab83b9fe9150fa0f4370cb71fc239c6369849b7d4908c081919830
git apply --check "$C/standalone-candidate.patch";git apply "$C/standalone-candidate.patch"
git add -- crate/Cargo.toml crate/src/botany.rs crate/src/root_organic_mineral_research.rs
test "$(git write-tree)" = 4b880c6688b60e2bc7978a9e19c02879269ebaaa
cp "$C/standalone-candidate.patch" "$P/exact-standalone-candidate.patch"
test "$(git hash-object "$E/test-only-observer.patch")" = d5ecf4ac22c08afdb1739a6ce6b17fea8221240a
test "$(sha256sum "$E/test-only-observer.patch"|cut -d' ' -f1)" = 9af1cb88b545acacc055dfa28fc82141e808e20674af78177b9c3c791b47d42a
git apply --check "$E/test-only-observer.patch";git apply "$E/test-only-observer.patch"
git add -- crate/src/replay.rs
test "$(git hash-object crate/src/replay.rs)" = 43092a6cf619bd5bed091e680788796636fb267e
test "$(git write-tree)" = dede7bb3b86017d8a0b52e3fb4563d43827fdde9
python3 - <<'PY'
from pathlib import Path
import subprocess
a=subprocess.check_output(['git','show','HEAD:crate/src/replay.rs']);b=Path('crate/src/replay.rs').read_bytes()
assert len(a)==8864 and len(b)==11396 and b.startswith(a)
PY
printf '%s\n' crate/Cargo.toml crate/src/botany.rs crate/src/replay.rs crate/src/root_organic_mineral_research.rs | diff - <(git diff --cached --name-only | LC_ALL=C sort)
cp "$E/test-only-observer.patch" "$P/exact-test-only-observer.patch"
{
 printf 'researchHead=%s\nsource=%s\ncandidateTree=4b880c6688b60e2bc7978a9e19c02879269ebaaa\nobserverTestTree=dede7bb3b86017d8a0b52e3fb4563d43827fdde9\narm=%s\n' "$GITHUB_SHA" "$BASE" "$ARM"
 printf 'priorOriginalQualificationFailed=true\noriginalFixedHistoryTestUntouched=true\npriorNative93OpenNotRepeated=true\nnoNewWasmCompiled=true\nnoPublication=true\nnoDeployment=true\nnotQualification=true\n'
 rustc --version;cargo --version;git diff --cached --numstat
} >"$P/provenance.txt"
python3 "$E/decode-prior.py" "$OLD" "$ARM" "$RUNNER_TEMP/prior-actual" >"$P/actual-prior-reference.json"
snapshot(){ { date -u --iso-8601=seconds;cat /proc/loadavg;head -n1 /proc/stat;grep -E '^(MemTotal|MemAvailable):' /proc/meminfo;for n in /sys/fs/cgroup/cpu.max /sys/fs/cgroup/cpu.stat /sys/fs/cgroup/memory.current /sys/fs/cgroup/memory.peak;do if test -r "$n";then printf '%s\n' "$n";cat "$n";fi;done; } >"$1"; }
snapshot "$P/before.txt"
export GITHUB_SHA="$BASE"
rc=0
/usr/bin/time -v -o "$P/native-observer.time" cargo test --release --locked --manifest-path crate/Cargo.toml --features "$F" --lib actual_paid_organic_historical_missing_modes_observe -- --nocapture --test-threads=1 >"$P/native-observer.log" 2>&1 || rc=$?
printf 'actual-native-observer=%s\n' "$rc" >"$P/status.txt"
snapshot "$P/after.txt";cmp crate/Cargo.lock "$LOCK/Cargo.lock"
if ((rc!=0));then exit "$rc";fi
rr=0
python3 "$E/compare-observation.py" "$RUNNER_TEMP/prior-actual" "$P/native-observer.log" "$ARM" >"$P/actual-history-observation.json" || rr=$?
printf 'actual-observation-comparison=%s\n' "$rr" >>"$P/status.txt"
exit "$rr"
