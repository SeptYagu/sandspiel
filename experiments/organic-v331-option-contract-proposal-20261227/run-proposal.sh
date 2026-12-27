#!/usr/bin/env bash
# Existing independent read-only research native option qualification.
set -euo pipefail
ARM="${1:?mode}";case "$ARM" in off)F=();;root)F=(--features grass-root-organic-mineral);;second)F=(--features grass-root-organic-second-reserve);;soil-legacy)F=(--features soil-wet-upward-mineral);;*)exit 2;;esac
BASE=cf73d78a2c3fee45b278e8b75c3c3d4600ac9645
R="$GITHUB_WORKSPACE/research";P="$GITHUB_WORKSPACE/proof";LOCK="$GITHUB_WORKSPACE/prior-v330"
Q="$R/experiments/organic-v331-option-contract-proposal-20261227"
C="$R/experiments/organic-second-reserve-v331-qualification-20261227"
A="$R/experiments/organic-reserve-v331-run124-evidence-20261227"
B="$R/experiments/organic-v331-native-history-run125-evidence-20261227"
mkdir -p "$P"
test "$GITHUB_REPOSITORY" = SeptYagu/sandspiel
test "$GITHUB_REF" = refs/heads/dot/test-visible-seed-own-water-r292
test "$(git -C "$R" rev-parse HEAD)" = "$GITHUB_SHA"
cd "$GITHUB_WORKSPACE/source"
test "$(git rev-parse HEAD)" = "$BASE"
test "$(git rev-parse HEAD^{tree})" = e6386a067e9278e6003db3cae6fdd68275d360b6
test -z "$(git status --porcelain)"
test "$(git hash-object .github/workflows/uz801-release.yml)" = 26267c49aa72e5fab9d9df69f7fe6de040e46ea1
test "$(git hash-object crate/src/replay.rs)" = 3ba680cf4bb886159f7c2b0e31b883e7a76fcc74
test "$(git hash-object tests/engine-replay.cjs)" = ed825efeeb236c62a3f28b6da7b02abca0589347
test ! -e tests/organic-root-replay-pins.json
(cd "$LOCK" && sha256sum --strict --check evidence.sha256)
test "$(sha256sum "$LOCK/Cargo.lock"|cut -d' ' -f1)" = a70fee1f7582c1e1be6b099a11bc65d85bbaedac690da15b8034f067a23befdd
test "$(sha256sum "$LOCK/candidate.wasm"|cut -d' ' -f1)" = 87c818e03d87c709eb87b3eeb3b474c7579de770cd76b3e88d8b4858f950744d
cp "$LOCK/Cargo.lock" crate/Cargo.lock
test "$(git hash-object "$C/standalone-candidate.patch")" = 154360ca0cbf650c2c7db5f221adb5987a6cfa84
test "$(sha256sum "$C/standalone-candidate.patch"|cut -d' ' -f1)" = 16530a059fab83b9fe9150fa0f4370cb71fc239c6369849b7d4908c081919830
git apply --check "$C/standalone-candidate.patch";git apply "$C/standalone-candidate.patch"
git add -- crate/Cargo.toml crate/src/botany.rs crate/src/root_organic_mineral_research.rs
test "$(git write-tree)" = 4b880c6688b60e2bc7978a9e19c02879269ebaaa
test "$(git hash-object "$Q/option-contract.patch")" = da077fcc4d253d3b2fdb2c4ef438d73fc7a563d3
test "$(sha256sum "$Q/option-contract.patch"|cut -d' ' -f1)" = b215126869d8e26d0093228cce17ec952b0a924ab6a4a6ef92570da0902944f2
git apply --check "$Q/option-contract.patch";git apply "$Q/option-contract.patch"
git add -- crate/src/replay.rs tests/engine-replay.cjs tests/organic-root-replay-pins.json
test "$(git hash-object crate/src/replay.rs)" = 3c08736f588c6a0ca6ff4d7f16d94903ceedefa3
test "$(git hash-object tests/engine-replay.cjs)" = d8ef89036f902963cc870f2d8fea24e3e712a42f
test "$(git hash-object tests/organic-root-replay-pins.json)" = bdfab7e338392876dab1d7d02c6bb60d43a1c298
test "$(git write-tree)" = 9d7e4ef89431763f7522146fb5e951cd2976c887
printf '%s\n' crate/Cargo.toml crate/src/botany.rs crate/src/replay.rs crate/src/root_organic_mineral_research.rs tests/engine-replay.cjs tests/organic-root-replay-pins.json | diff - <(git diff --cached --name-only | LC_ALL=C sort)
python3 "$Q/generate-contract.py" pins "$B" >"$P/exact-measured-pins.json"
cmp "$P/exact-measured-pins.json" tests/organic-root-replay-pins.json
cp "$Q/option-contract.patch" "$P/exact-test-contract.patch"
{
 printf 'researchHead=%s\nsource=%s\nsourceTree=e6386a067e9278e6003db3cae6fdd68275d360b6\nphysicalCandidateTree=4b880c6688b60e2bc7978a9e19c02879269ebaaa\nqualifiedTestCandidateTree=9d7e4ef89431763f7522146fb5e951cd2976c887\narm=%s\n' "$GITHUB_SHA" "$BASE" "$ARM"
 printf 'priorOriginalHistoryFailureRun=52150728475\nactualIndependentRootSecondPinsRun=52153330582\noldDefaultAndSoilBodyExact=true\nnoPublication=true\nnoDeployment=true\nnotFullFormalGate=true\nnoNewWasmCompiled=true\n'
 rustc --version;cargo --version;node --version;git diff --cached --numstat
} >"$P/provenance.txt"
snapshot(){ { date -u --iso-8601=seconds;cat /proc/loadavg;head -n1 /proc/stat;grep -E '^(MemTotal|MemAvailable):' /proc/meminfo;for n in /sys/fs/cgroup/cpu.max /sys/fs/cgroup/cpu.stat /sys/fs/cgroup/memory.current /sys/fs/cgroup/memory.peak;do if test -r "$n";then printf '%s\n' "$n";cat "$n";fi;done; } >"$1"; }
snapshot "$P/before.txt";export GITHUB_SHA="$BASE"
FAIL=0
run(){ local label="$1";shift;local rc=0;/usr/bin/time -v -o "$P/$label.time" "$@" >"$P/$label.log" 2>&1 || rc=$?;printf '%s=%s\n' "$label" "$rc" >>"$P/status.txt";if ((rc!=0));then FAIL=1;fi;return "$rc"; }
if [[ "$ARM" == soil-legacy ]];then
 run actual-original-soil-native-history cargo test --release --locked --manifest-path crate/Cargo.toml "${F[@]}" --lib native_replay -- --nocapture || :
 # Preserve the previous committed soil-specific physical contract; no claim
 # of combined Soil+Organic or legacy Soil JS qualification.
else
 python3 "$Q/audit-prior-wasm.py" "$A" "$B" "$RUNNER_TEMP/prior-real" "$ARM" >"$P/prior-real-wasm.json"
 if [[ "$ARM" == off ]];then cmp "$RUNNER_TEMP/prior-real/actual-prior.wasm" "$LOCK/candidate.wasm";fi
 JSARGS=();[[ "$ARM" == off ]]||JSARGS=("$ARM")
 if run actual-native-suite cargo test --release --locked --manifest-path crate/Cargo.toml "${F[@]}" --lib -- --show-output;then
  grep '^ENGINE_PARITY ' "$P/actual-native-suite.log" >"$P/actual-new-native-lines.log"
  if run actual-104-native-history-identical cmp "$P/actual-new-native-lines.log" "$RUNNER_TEMP/prior-real/actual-native-original-lines.log";then
   run actual-native-history-selector node tests/engine-replay.cjs --native "$P/actual-new-native-lines.log" "${JSARGS[@]}" || :
   # Fresh actual native measurement, already proven identical compiled
   # runtime WASM replay from same source (test-only contract changed).
   run actual-full-wasm-new-native-contract node tests/engine-replay.cjs "$RUNNER_TEMP/prior-real/actual-prior.wasm" "$P/actual-new-native-lines.log" "${JSARGS[@]}" || :
   for other in off root second unknown;do
    [[ "$other" == "$ARM" ]]&&continue
    WRONG=();[[ "$other" == off ]]||WRONG=("$other")
    rc=0;node tests/engine-replay.cjs --native "$P/actual-new-native-lines.log" "${WRONG[@]}" >"$P/negative-$ARM-as-$other.log" 2>&1 || rc=$?
    printf 'negative-%s-as-%s=%s\n' "$ARM" "$other" "$rc" >>"$P/status.txt"
    if ((rc==0));then FAIL=1;fi
    if [[ "$other" == unknown ]];then grep -q 'unknown explicit Organic replay contract' "$P/negative-$ARM-as-$other.log" || FAIL=1;else grep -q 'review ecology change for' "$P/negative-$ARM-as-$other.log" || FAIL=1;fi
   done
  fi
 fi
fi
cmp crate/Cargo.lock "$LOCK/Cargo.lock"
snapshot "$P/after.txt";exit "$FAIL"
