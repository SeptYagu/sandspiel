#!/usr/bin/env bash
# INACTIVE diagnostic proposal. Not the full qualification, not a publish.
# Exact official debug test command and threshold, matched same-runner ABBA.
set -euo pipefail
B="$GITHUB_WORKSPACE/baseline"
C="$GITHUB_WORKSPACE/candidate"
L="$GITHUB_WORKSPACE/prior-v330"
P="$GITHUB_WORKSPACE/proof"
mkdir -p "$P"
test "$GITHUB_REPOSITORY" = SeptYagu/sandspiel
test "$GITHUB_REF" = refs/heads/dot/test-visible-seed-own-water-r292
test "$(git -C "$B" rev-parse HEAD)" = b72407973f07b6cbf9f27c7c98d2657ae0729b01
test "$(git -C "$B" rev-parse HEAD^{tree})" = 97eb4c1a6122f6d29b3f6d3ec4472ee50c5881e9
test "$(git -C "$C" rev-parse HEAD)" = cf73d78a2c3fee45b278e8b75c3c3d4600ac9645
test "$(git -C "$C" rev-parse HEAD^{tree})" = e6386a067e9278e6003db3cae6fdd68275d360b6
for d in "$B" "$C"; do
 test -z "$(git -C "$d" status --porcelain)"
 test "$(git -C "$d" hash-object crate/src/bench.rs)" = 512e51c1566ef548cffd278ab639324fe56af45f
 test "$(git -C "$d" hash-object .github/workflows/uz801-release.yml)" = 26267c49aa72e5fab9d9df69f7fe6de040e46ea1
done
(cd "$L" && sha256sum --strict --check evidence.sha256)
test "$(sha256sum "$L/Cargo.lock"|cut -d' ' -f1)" = a70fee1f7582c1e1be6b099a11bc65d85bbaedac690da15b8034f067a23befdd
cp "$L/Cargo.lock" "$B/crate/Cargo.lock";cp "$L/Cargo.lock" "$C/crate/Cargo.lock"
cmp "$B/crate/src/bench.rs" "$C/crate/src/bench.rs"
{
 printf 'scope=read-only-paired-cause-diagnostic-not-release\noriginalNativeCommand=cargo test --manifest-path crate/Cargo.toml --lib -- --show-output\n'
 printf 'baseline=b72407973f07b6cbf9f27c7c98d2657ae0729b01\ncandidate=cf73d78a2c3fee45b278e8b75c3c3d4600ac9645\n'
 printf 'benchmarkBlob=512e51c1566ef548cffd278ab639324fe56af45f\nthresholdUnchanged=0.02s\norder=baseline,candidate,candidate,baseline\n'
 rustc --version;cargo --version;nproc
} >"$P/provenance.txt"
snapshot(){
 local f="$1"
 {
   date -u --iso-8601=seconds
   cat /proc/loadavg;head -n1 /proc/stat
   grep -E '^(MemTotal|MemAvailable):' /proc/meminfo
   for n in /sys/fs/cgroup/cpu.max /sys/fs/cgroup/cpu.stat /sys/fs/cgroup/memory.current /sys/fs/cgroup/memory.peak;do
     if test -r "$n";then printf '%s\n' "$n";cat "$n";fi
   done
 } >"$f"
}
# Same toolchain, same runner, isolated target dirs, no parallel jobs here.
# The original suite still uses its original default test-thread scheduling.
# Warm both complete test binaries first so we compare execution not compilation.
for arm in baseline candidate;do
 if [[ "$arm" == baseline ]];then d="$B";else d="$C";fi
 (cd "$d";export GITHUB_SHA="$(git rev-parse HEAD)" CARGO_TARGET_DIR="$RUNNER_TEMP/target-$arm"
  cargo test --manifest-path crate/Cargo.toml --lib --no-run) >"$P/$arm-precompile.log" 2>&1
done
for spec in 1-baseline 2-candidate 3-candidate 4-baseline;do
 arm="${spec#*-}";if [[ "$arm" == baseline ]];then d="$B";else d="$C";fi
 snapshot "$P/$spec-before.txt"
 rc=0
 # Exact official command, no --release, no --test-threads, no filtering.
 (cd "$d";export GITHUB_SHA="$(git rev-parse HEAD)" CARGO_TARGET_DIR="$RUNNER_TEMP/target-$arm"
  /usr/bin/time -v -o "$P/$spec-time.txt" cargo test --manifest-path crate/Cargo.toml --lib -- --show-output) >"$P/$spec-native.log" 2>&1 || rc=$?
 printf '%s=%s\n' "$spec" "$rc" >>"$P/diagnostic-status.txt"
 snapshot "$P/$spec-after.txt"
 grep -E 'test bench::tests::perf_empty_world_tick_stays_cheap|an empty 300x300 tick took|^test result:' "$P/$spec-native.log" >"$P/$spec-guard.txt" || :
 cmp "$d/crate/Cargo.lock" "$L/Cargo.lock"
done
printf 'diagnosisOnly=true\npriorFullGateStillFailed=true\nnoPublish=true\nnoDeployment=true\n' >>"$P/provenance.txt"
# All pass/fail receipts retained. The diagnostic does not convert any
# failure to a successful formal qualification or waive any original gate.
