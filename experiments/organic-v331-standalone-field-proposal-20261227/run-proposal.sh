#!/usr/bin/env bash
# Existing research-only native field. Actual prefix required; never rerun old full D42.
set -euo pipefail
TASK="${1:?scene}";case "$TASK" in grass-300|wet-300):;;*)exit 2;;esac
BASE=cf73d78a2c3fee45b278e8b75c3c3d4600ac9645
R="$GITHUB_WORKSPACE/research";P="$GITHUB_WORKSPACE/proof";LOCK="$GITHUB_WORKSPACE/prior-v330"
Q="$R/experiments/organic-v331-standalone-field-proposal-20261227"
C="$R/experiments/organic-second-reserve-v331-qualification-20261227"
E="$R/experiments/organic-root-mineral-proposal-20261227"
N116="$R/experiments/organic-root-mineral-run116-evidence-20261227"
N112="$R/experiments/shared-bed-priority-run112-evidence-20261227"
STOCK="$R/experiments/seed-canopy-side-real-evidence-20261227"
N124="$R/experiments/organic-reserve-v331-run124-evidence-20261227"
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
test "$(git hash-object crate/src/species.rs)" = 580051e0590efd366a113cb4c273761015d9b777
test "$(git hash-object crate/src/scenarios.rs)" = 888e9c8bad806986260119b727f35506bf53cad0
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
test "$(git hash-object crate/src/lifetime.rs)" = da3f318f7717edf11690fb30ae1b90594504962a
test ! -e crate/src/root_organic_mineral_field_research.rs
test "$(git hash-object "$E/native-field-test.patch")" = b09317e9e67b1d5121ba485493d4be2b973edc60
test "$(sha256sum "$E/native-field-test.patch"|cut -d' ' -f1)" = d764b22cfc148eecfed4b0fd458cb53994e47d9acd77e2a095e1f9e6a6ddc1ce
git apply --check "$E/native-field-test.patch";git apply "$E/native-field-test.patch"
git add -- crate/src/lifetime.rs crate/src/root_organic_mineral_field_research.rs
test "$(git write-tree)" = 63761f41e14934643b27224033f989870aec9848
test "$(git hash-object crate/src/lifetime.rs)" = da8ba0ab035fd9ac3b387cb6cba319670d34ae89
test "$(git hash-object crate/src/root_organic_mineral_field_research.rs)" = 2bb157ddf3b5c2cb20eeabdd5508eeaf81bf1599
cp "$E/native-field-test.patch" "$P/exact-old-native-field-harness.patch"
test "$(git hash-object "$Q/test-only-standalone-field.patch")" = aa22e2a1e8d63675ce99e4f62ed81d8047fdd71b
test "$(sha256sum "$Q/test-only-standalone-field.patch"|cut -d' ' -f1)" = 7400ac3cbf7a0e103ca091ef94d1ea5ef0268949b75a780b489cb25d66333ee4
git apply --check "$Q/test-only-standalone-field.patch";git apply "$Q/test-only-standalone-field.patch"
git add -- crate/src/root_organic_mineral_field_research.rs
test "$(git hash-object crate/src/root_organic_mineral_field_research.rs)" = 9d00aea8a7170ab75f1c93433588dfbc185fa666
test "$(git write-tree)" = b19c7352d5525422c779243e4f06abbbd6181f1a
printf '%s\n' crate/Cargo.toml crate/src/botany.rs crate/src/lifetime.rs crate/src/root_organic_mineral_field_research.rs crate/src/root_organic_mineral_research.rs | diff - <(git diff --cached --name-only | LC_ALL=C sort)
cp "$Q/test-only-standalone-field.patch" "$P/exact-test-only-standalone-field.patch"
{
 printf 'researchHead=%s\nsource=%s\ncandidateTree=4b880c6688b60e2bc7978a9e19c02879269ebaaa\nobserverTestTree=b19c7352d5525422c779243e4f06abbbd6181f1a\nscene=%s\n' "$GITHUB_SHA" "$BASE" "$TASK"
 printf 'actualHistoricalRootReferenceRun=52121409053\nactualCurrentStandaloneControlsRun=52150728475\npriorOriginalQualificationFailed=true\ncurrentRootPrefixOnlyD0D3=true\noldFullRootD42NotRepeated=true\nresearchMechanicalFeaturesExcluded=true\noriginalFixedHistoryUntouched=true\nnoNewWasmCompiled=true\nnoPublication=true\nnoDeployment=true\nnotFormalQualification=true\n'
 rustc --version;cargo --version;git diff --cached --numstat
} >"$P/provenance.txt"
python3 "$Q/audit-baseline-controls.py" "$N116" "$N124" >"$P/actual-prior-baseline-controls.json"
cmp "$P/actual-prior-baseline-controls.json" "$Q/actual-prior-baseline-controls.json"
test "$(git hash-object "$N112/native-field-decoder.py")" = f94365cae99ae2ea3c28a95475a47a38a3cc0cd8
python3 "$N112/native-field-decoder.py" "$N112" "$STOCK" stock "$TASK" "$RUNNER_TEMP/native-input" >"$P/actual-original-opening.json"
python3 "$Q/decode-old-root-field.py" "$N116" "$TASK" "$RUNNER_TEMP/prior-root" >"$P/actual-prior-root-reference.json"
export SAND_NATIVE_FIELD_OPENING="$RUNNER_TEMP/native-input/opening"
export SAND_STANDALONE_PRIOR_REFERENCE="$RUNNER_TEMP/prior-root"
export GITHUB_SHA="$BASE"
snapshot(){ { date -u --iso-8601=seconds;cat /proc/loadavg;head -n1 /proc/stat;grep -E '^(MemTotal|MemAvailable):' /proc/meminfo;for n in /sys/fs/cgroup/cpu.max /sys/fs/cgroup/cpu.stat /sys/fs/cgroup/memory.current /sys/fs/cgroup/memory.peak;do if test -r "$n";then printf '%s\n' "$n";cat "$n";fi;done; } >"$1"; }
export SAND_NATIVE_FIELD_OUT="$P/actual-root-prefix"
snapshot "$P/before-root-prefix.txt"
rc=0
/usr/bin/time -v -o "$P/native-root-prefix.time" cargo test --release --locked --manifest-path crate/Cargo.toml --features grass-root-organic-mineral --lib actual_v331_root_only_cross_source_three_day_prefix -- --ignored --nocapture --test-threads=1 >"$P/native-root-prefix.log" 2>&1 || rc=$?
printf 'actual-native-root-prefix=%s\n' "$rc" >"$P/status.txt"
snapshot "$P/after-root-prefix.txt";cmp crate/Cargo.lock "$LOCK/Cargo.lock"
if ((rc!=0));then exit "$rc";fi
rr=0
python3 "$Q/review-root-prefix.py" "$P/actual-root-prefix" "$RUNNER_TEMP/prior-root" >"$P/actual-root-prefix-proof.json" || rr=$?
printf 'actual-prefix-compare=%s\n' "$rr" >>"$P/status.txt"
if ((rr!=0));then exit "$rr";fi
# Only now compare new ordinary D42 against the actual old, independently prefix-validated root-only historical reference.
export SAND_STANDALONE_PREFIX_PROOF="$P/actual-root-prefix-proof.json"
export SAND_NATIVE_FIELD_OUT="$P/actual-field"
snapshot "$P/before-second-field.txt"
rc=0
/usr/bin/time -v -o "$P/native-second-field.time" cargo test --release --locked --manifest-path crate/Cargo.toml --features grass-root-organic-second-reserve --lib actual_v331_standalone_second_100_founder_d42 -- --ignored --nocapture --test-threads=1 >"$P/native-second-field.log" 2>&1 || rc=$?
printf 'actual-native-second-field=%s\n' "$rc" >>"$P/status.txt"
snapshot "$P/after-second-field.txt";cmp crate/Cargo.lock "$LOCK/Cargo.lock"
if ((rc!=0));then exit "$rc";fi
rr=0
python3 "$Q/review-actual-standalone-field.py" "$P/actual-field" "$RUNNER_TEMP/prior-root" "$P/actual-root-prefix-proof.json" >"$P/actual-field-summary.json" || rr=$?
printf 'actual-field-comparison=%s\n' "$rr" >>"$P/status.txt"
exit "$rr"
