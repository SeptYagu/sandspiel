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
NEW="$R/experiments/single-grass-litter-follow-proposal-20261227"
test "$(git hash-object crate/src/species.rs)" = 84bdfd51f2ad7307cf785a3f632108f54eeaed4a
test "$(git hash-object "$NEW/candidate.patch")" = 89174e615caea35cb6e103a7c11856c74443f253
test "$(sha256sum "$NEW/candidate.patch"|cut -d' ' -f1)" = 5146dda4348effdad0f217c5b76f3fba6d05bb872cb45e701d988d23e04f1d70
git apply --check "$NEW/candidate.patch";git apply "$NEW/candidate.patch"
git add -- crate/Cargo.toml crate/src/species.rs
test "$(git hash-object crate/Cargo.toml)" = 24b3615a78e04d795a175bcead45c9121265fb26
test "$(git hash-object crate/src/species.rs)" = 95bccc50cd57feeff2e9138ac8573d5bb328ce1e
test "$(git write-tree)" = e5c4af844da933046610e6fe14f92fa79a76b585
printf '%s\n' crate/Cargo.toml crate/src/botany.rs crate/src/root_organic_mineral_research.rs crate/src/species.rs | diff - <(git diff --cached --name-only | LC_ALL=C sort)
cp "$NEW/candidate.patch" "$P/exact-mechanical-candidate.patch"
SOIL="$R/experiments/single-grass-soil-follow-proposal-20261227"
test "$(git hash-object "$SOIL/candidate.patch")" = 288a30fa7e596e2d908168c143d5cffa8275d9a6
test "$(sha256sum "$SOIL/candidate.patch"|cut -d' ' -f1)" = 0bd931f986b9e31a8531cb82922ad4299dcb080e07d2a38247da26cf929c2cce
git apply --check "$SOIL/candidate.patch";git apply "$SOIL/candidate.patch"
git add -- crate/Cargo.toml crate/src/species.rs
test "$(git hash-object crate/Cargo.toml)" = f0c8e8e45d7d3d475bd73a75f0e880b8a42bb336
test "$(git hash-object crate/src/species.rs)" = 517d45537586d9a15638830cef26a3e06a2b8a19
test "$(git write-tree)" = 53e6b728d8d95b87e5aae947bc00d8b7d1c8b25b
printf '%s\n' crate/Cargo.toml crate/src/botany.rs crate/src/root_organic_mineral_research.rs crate/src/species.rs | diff - <(git diff --cached --name-only | LC_ALL=C sort)
cp "$SOIL/candidate.patch" "$P/exact-soil-candidate.patch"
NEXT="$R/experiments/organic-second-reserve-proposal-20261227"
test "$(git hash-object "$NEXT/candidate.patch")" = 5704fe3205c8152f34f78dbf12717f714cb58721
test "$(sha256sum "$NEXT/candidate.patch"|cut -d' ' -f1)" = 922e217b6e6dabdea56f8a72be1bce4d01883c4622b0844dc6e91c9afd6800d8
git apply --check "$NEXT/candidate.patch";git apply "$NEXT/candidate.patch"
git add -- crate/Cargo.toml crate/src/root_organic_mineral_research.rs
test "$(git hash-object crate/Cargo.toml)" = 75740e787d26de9906007a2e866f42b949d4ff05
test "$(git hash-object crate/src/root_organic_mineral_research.rs)" = 6a14dd59c3fe29cbe205426167c9791fd21d7c41
test "$(git write-tree)" = 4c07768beaec6e1aefa0db65aede9a150909caa6
cp "$NEXT/candidate.patch" "$P/exact-second-reserve-candidate.patch"
PHY="$(git write-tree)"
{
 printf 'researchHead=%s\noriginalPhysics=%s\ncandidateTree=%s\ntask=%s\n' "$GITHUB_SHA" "$BASE" "$PHY" "$TASK"
 printf 'previousActualNativeCandidateTree=53e6b728d8d95b87e5aae947bc00d8b7d1c8b25b\n'
 printf 'independentNativeOnly=true\nnoProduction=true\nnoPublication=true\nnoDeployment=true\nnotFormalQualification=true\n'
 rustc --version;cargo --version;git diff --cached --numstat
} >"$P/provenance.txt"
export GITHUB_SHA="$BASE"
# Existing actual #116 field harness precedes new test-only overlay.
test "$(git hash-object crate/src/lifetime.rs)" = da3f318f7717edf11690fb30ae1b90594504962a
test ! -e crate/src/root_organic_mineral_field_research.rs
test "$(git hash-object "$E/native-field-test.patch")" = b09317e9e67b1d5121ba485493d4be2b973edc60
git apply --check "$E/native-field-test.patch";git apply "$E/native-field-test.patch"
git add -- crate/src/lifetime.rs crate/src/root_organic_mineral_field_research.rs
test "$(git hash-object crate/src/lifetime.rs)" = da8ba0ab035fd9ac3b387cb6cba319670d34ae89
test "$(git hash-object crate/src/root_organic_mineral_field_research.rs)" = 2bb157ddf3b5c2cb20eeabdd5508eeaf81bf1599
cp "$E/native-field-test.patch" "$P/exact-native-field-test.patch"
test ! -e crate/src/grass_litter_follow_research.rs
test "$(git hash-object "$NEW/test-only-native.patch")" = 757f90f0e45111d530990950b49b741ef8748ec7
test "$(sha256sum "$NEW/test-only-native.patch"|cut -d' ' -f1)" = 86edb5028bce45a635e215a17664d65303b3568998ca373c7f1df31f26af3dd1
git apply --check "$NEW/test-only-native.patch";git apply "$NEW/test-only-native.patch"
git add -- crate/src/species.rs crate/src/grass_litter_follow_research.rs crate/src/root_organic_mineral_field_research.rs
test "$(git hash-object crate/src/species.rs)" = 17babc4081c83c71a5848fbe7dac187c0380673c
test "$(git hash-object crate/src/grass_litter_follow_research.rs)" = 6de5a0ea5768b8a300daef544efbe1971382a999
test "$(git hash-object crate/src/root_organic_mineral_field_research.rs)" = 14ba16b8ce27cf62c7808acdc3c3d13d1a1a8f71
test "$(git write-tree)" = 36c8aced67bbddc7a5c0afe7ebd7b776cda91945
printf '%s\n' crate/Cargo.toml crate/src/botany.rs crate/src/grass_litter_follow_research.rs crate/src/lifetime.rs crate/src/root_organic_mineral_field_research.rs crate/src/root_organic_mineral_research.rs crate/src/species.rs | diff - <(git diff --cached --name-only | LC_ALL=C sort)
cp "$NEW/test-only-native.patch" "$P/exact-test-only-mechanical.patch"
FIX="$R/experiments/single-grass-litter-follow-run120-failure-repair-20261227"
test "$(git hash-object crate/src/grass_litter_follow_research.rs)" = 6de5a0ea5768b8a300daef544efbe1971382a999
test "$(git hash-object "$FIX/test-only-compiler-repair.patch")" = 811f825b0d7792e37de4f1b5411daeeac660d07c
test "$(sha256sum "$FIX/test-only-compiler-repair.patch"|cut -d' ' -f1)" = 861f4efccf8aaf60c4edca7caa74f77b56675ebd98448b1e8aeef29a4a553903
git apply --check "$FIX/test-only-compiler-repair.patch";git apply "$FIX/test-only-compiler-repair.patch"
git add -- crate/src/grass_litter_follow_research.rs
test "$(git hash-object crate/src/grass_litter_follow_research.rs)" = 0632370dee1252716fb91ea6c0701bdeeb758603
test "$(git write-tree)" = 908019fcd499f687aa59274a1f9ebcfac911c125
cp "$FIX/test-only-compiler-repair.patch" "$P/exact-test-only-compiler-repair.patch"
printf 'combinedPriorTestTree=908019fcd499f687aa59274a1f9ebcfac911c125\n' >>"$P/provenance.txt"
test "$(git hash-object "$SOIL/test-only-native.patch")" = 9fee7d75e4ca2e953d7bae51569729ca12318949
test "$(sha256sum "$SOIL/test-only-native.patch"|cut -d' ' -f1)" = e04ea88bfc998ef3af32f9b4a90d59a8ebc3d44ba28f25b7e30c43eec3791289
git apply --check "$SOIL/test-only-native.patch";git apply "$SOIL/test-only-native.patch"
git add -- crate/src/species.rs crate/src/grass_soil_follow_research.rs crate/src/root_organic_mineral_field_research.rs
test "$(git hash-object crate/src/species.rs)" = 0976b5f790c2ea38e0f6debba7f5dadfc593d809
test "$(git hash-object crate/src/grass_soil_follow_research.rs)" = b44752d00b622340441f3fac623dab68dabfd212
test "$(git hash-object crate/src/root_organic_mineral_field_research.rs)" = a3882e6eab9959367744489c3d443a203ac012c1
test "$(git write-tree)" = 268cf6ec87580d07817f33f2f1fab9f7edd5b9ba
printf '%s\n' crate/Cargo.toml crate/src/botany.rs crate/src/grass_litter_follow_research.rs crate/src/grass_soil_follow_research.rs crate/src/lifetime.rs crate/src/root_organic_mineral_field_research.rs crate/src/root_organic_mineral_research.rs crate/src/species.rs | diff - <(git diff --cached --name-only | LC_ALL=C sort)
cp "$SOIL/test-only-native.patch" "$P/exact-test-only-soil.patch"
test "$(git hash-object "$NEXT/test-only-native.patch")" = 4d3db61297b6e9e6800f0bcee5c263ab490f2778
test "$(sha256sum "$NEXT/test-only-native.patch"|cut -d' ' -f1)" = 1cb46a4f2986c45ff41c585d05d518659e17b772bedabdb6f020d65cb4df0f69
git apply --check "$NEXT/test-only-native.patch";git apply "$NEXT/test-only-native.patch"
git add -- crate/src/root_organic_mineral_research.rs crate/src/root_organic_mineral_field_research.rs
test "$(git hash-object crate/src/root_organic_mineral_research.rs)" = 021af00613e869e2efde4e7c3748e4cdd3a2c7cc
test "$(git hash-object crate/src/root_organic_mineral_field_research.rs)" = b5555fefa45f9226a5d72c66d1e2c6b4396c59cf
test "$(git write-tree)" = 96f56e18fc11c76123bb3ab4cfda5d8d6041b693
cp "$NEXT/test-only-native.patch" "$P/exact-test-only-second-reserve.patch"
printf 'observerTestTree=%s\n'  "$(git write-tree)" >>"$P/provenance.txt"
if [[ "$TASK" == controls ]];then
  rc_off=0;rc_on=0
  for arm in off on;do
    f=grass-root-organic-mineral,grass-follows-falling-litter,grass-follows-moving-soil;if [[ "$arm" == on ]];then f="$f,grass-root-organic-second-reserve";fi
    snapshot "$P/before-$arm.txt"
    rc=0
    /usr/bin/time -v -o "$P/native-$arm.time" cargo test --release --locked --manifest-path crate/Cargo.toml --features "$f" --lib actual_second_reserve_paid_stock_controls -- --nocapture --test-threads=1 >"$P/native-$arm.log" 2>&1 || rc=$?
    printf 'actual-native-%s=%s\n' "$arm" "$rc" >>"$P/status.txt"
    snapshot "$P/after-$arm.txt"
    if [[ "$arm" == off ]];then rc_off=$rc;else rc_on=$rc;fi
    cmp crate/Cargo.lock "$LOCK/Cargo.lock"
  done
  if ((rc_off!=0||rc_on!=0));then exit 1;fi
  python3 "$NEXT/review-reserve-controls.py" "$P/native-off.log" "$P/native-on.log" >"$P/actual-control-summary.json"
  exit 0
fi
# No old OFF D42 re-run: #122 actual mechanical baseline is sealed.
N122="$R/experiments/single-grass-soil-follow-run122-evidence-20261227"
test "$(git hash-object "$N112/native-field-decoder.py")" = f94365cae99ae2ea3c28a95475a47a38a3cc0cd8
python3 "$N112/native-field-decoder.py" "$N112" "$STOCK" stock "$TASK" "$RUNNER_TEMP/native-input" >"$P/actual-original-opening.json"
python3 "$NEXT/decode-reference.py" "$N122" "$TASK" "$RUNNER_TEMP/candidate-reference" >"$P/actual-prior-candidate-reference.json"
export SAND_NATIVE_FIELD_OPENING="$RUNNER_TEMP/native-input/opening"
export SAND_NATIVE_GATE_NATIVE_REFERENCE="$RUNNER_TEMP/candidate-reference/native-reference.ndjson"
export SAND_NATIVE_FIELD_OUT="$P/actual-field"
snapshot "$P/before.txt"
rc=0
/usr/bin/time -v -o "$P/native-field.time" cargo test --release --locked --manifest-path crate/Cargo.toml --features grass-root-organic-mineral,grass-follows-falling-litter,grass-follows-moving-soil,grass-root-organic-second-reserve --lib actual_organic_second_reserve_independent_100_founder_field -- --ignored --nocapture >"$P/native-field.log" 2>&1 || rc=$?
printf 'actual-native-field=%s\n' "$rc" >"$P/status.txt"
snapshot "$P/after.txt"
cmp crate/Cargo.lock "$LOCK/Cargo.lock"
if ((rc==0));then
 PYTHONPATH="$SOIL" python3 "$NEXT/review-field.py" "$P/actual-field" "$RUNNER_TEMP/candidate-reference" >"$P/actual-field-summary.json"
fi
exit "$rc"
