#!/usr/bin/env bash
# Research only. Existing formal source plus isolated fully hydrated paid-share ecology candidate; no publication.
set -euo pipefail
scene="${1:?fresh scene}"; case "$scene" in controls-off|controls-on|grass-450|wet-450|grass-300-parity|wet-300-parity):;;*) exit 2;; esac
BASE=b3c50469510db35da72c80f4edbbe55bfe9caf03
W="$GITHUB_WORKSPACE";R="$W/research";P="$W/proof";Q="$R/experiments/locked-v333-fresh02-proposal-20261228";F="$R/experiments/organic-root-mineral-proposal-20261227"
NEW="$R/experiments/locked-v333-paid-graze02-proposal-20261228";EVID="$R/experiments/locked-v333-fresh02-run133-evidence-20261228"
D="$W/formal-dist";wasm="$D/867aef13b9199a2a132b.module.wasm"
mkdir -p "$P";cd "$W/source"
test "$GITHUB_REPOSITORY" = SeptYagu/sandspiel
test "$GITHUB_REF" = refs/heads/dot/test-visible-seed-own-water-r292
test "$(git -C "$R" rev-parse HEAD)" = "$GITHUB_SHA"
test "$(git rev-parse HEAD)" = "$BASE"
test "$(git rev-parse HEAD^{tree})" = b2d64abc6c85461ecbc43b87c6914ae123d0b2d4
test -z "$(git status --porcelain)"
test "$(git -C "$D" rev-parse HEAD)" = fadef47b0c03b9b46d7700dc1a710326a6f34d2a
test "$(wc -c <"$wasm")" -eq 208104
test "$(sha256sum "$wasm"|cut -d' ' -f1)" = 87c818e03d87c709eb87b3eeb3b474c7579de770cd76b3e88d8b4858f950744d
test "$(git hash-object .github/workflows/uz801-release.yml)" = 704b152de9867e802fc8023af51ced863cf7d114
test "$(git hash-object crate/Cargo.lock)" = cabfbbdb1fc7a135f589bac0bb34b2a50a720b5c
test "$(git hash-object "$F/native-field-test.patch")" = b09317e9e67b1d5121ba485493d4be2b973edc60
git apply --check "$F/native-field-test.patch";git apply "$F/native-field-test.patch"
test "$(git hash-object crate/src/lifetime.rs)" = da8ba0ab035fd9ac3b387cb6cba319670d34ae89
test "$(git hash-object crate/src/root_organic_mineral_field_research.rs)" = 2bb157ddf3b5c2cb20eeabdd5508eeaf81bf1599
test "$(git hash-object "$Q/fresh-field-test-only.patch")" = 5aa421d0ffd8e4b7e0700c3609d53132d561e5c5
git apply --check "$Q/fresh-field-test-only.patch";git apply "$Q/fresh-field-test-only.patch"
test "$(git hash-object crate/src/root_organic_mineral_field_research.rs)" = b2d8b04acbf5d72078f0d824fea589bcd270500d
git add -- crate/src/lifetime.rs crate/src/root_organic_mineral_field_research.rs
test "$(git write-tree)" = 83150f3c72195de850f4e361064cfda35a6ef5cb
test "$(git hash-object "$NEW/two-passive-hooks-only.patch")" = db49be2c9d6b46ca392be7e8dedcf9db9b10045f
git apply --check --index "$NEW/two-passive-hooks-only.patch";git apply --index "$NEW/two-passive-hooks-only.patch"
test "$(git hash-object crate/src/fauna.rs)" = a53a600cb54439b7ef9848669e15cf0042bffd56
test "$(git hash-object crate/src/root_organic_mineral_field_research.rs)" = 56599958b859aff8f61bc225c353fee781c4c082
test "$(git write-tree)" = fd266b9149d14a00ef1e264cc2a36a1c8c09efc0
Z="$R/experiments/locked-v333-paid-detritus02-proposal-20261228";PREV="$R/experiments/locked-v333-paid-graze02-run134-evidence-20261228"
test "$(git hash-object "$Z/e-only-receipt-controls.patch")" = ecbb4eb3858634e8fbd65ba559bfd087df2289e1
test "$(git hash-object "$Z/previous-graze-full-state-hashes.json")" = 6c4e39514203eabfee5b6ec6d286af7c98731070
git apply --check --index "$Z/e-only-receipt-controls.patch";git apply --index "$Z/e-only-receipt-controls.patch"
test "$(git hash-object crate/src/fauna.rs)" = c58375fb698edd3da45d8187c225c9765e6068a0
test "$(git hash-object crate/src/root_organic_mineral_field_research.rs)" = 512796f04987744728ac044008df317ff7af2795
test "$(git write-tree)" = 3a57dffdb9637c59bec665cdcc1615a623976af7
CROWN="$R/experiments/locked-v333-crown02-proposal-20261228"
test "$(git hash-object "$CROWN/passive-crown-witness.patch")" = 4505eb6199ca2882cb1d89f1ace33a399c270021
test "$(git hash-object crate/src/botany.rs)" = 26bcf26368f4a3fec8572e53edb9956142ef4f42
git apply --check --index "$CROWN/passive-crown-witness.patch";git apply --index "$CROWN/passive-crown-witness.patch"
test "$(git hash-object crate/src/botany.rs)" = f103ea4e89f886426bdf2d236998a9fb3741c542
test "$(git hash-object crate/src/root_organic_mineral_field_research.rs)" = 79893dd6ad99eaff0fa7ad7ac294af2086a0f100
test "$(git write-tree)" = d3ef000a64b12b88ecb58f1aff8347fdebc4c07a
SEC="$R/experiments/locked-v333-secondary-root02-proposal-20261228"
test "$(git hash-object "$SEC/secondary-soil-witness.patch")" = 5c10d84cddfd97205497603a275f68bb6ae26383
git apply --check --index "$SEC/secondary-soil-witness.patch";git apply --index "$SEC/secondary-soil-witness.patch"
test "$(git hash-object crate/src/botany.rs)" = aa85ec0b7c8c4428554dc818e690d50b7b4f381f
test "$(git hash-object crate/src/root_organic_mineral_field_research.rs)" = 7a2bd0563235cf6dd96d125948ad1ef7dcacebdf
test "$(git write-tree)" = 98731809c97a0bc2ce63f0b3a5402072cd781da2
OLDTERM="$R/experiments/locked-v333-old-terminal02-proposal-20261228"
test "$(git hash-object "$OLDTERM/old-stage-only.patch")" = c5247c786a0973c70b05bc96fd938d29d1d6f566
git apply --check --index "$OLDTERM/old-stage-only.patch";git apply --index "$OLDTERM/old-stage-only.patch"
test "$(git hash-object crate/Cargo.toml)" = f684b5dcc12cf11fe1e9c0400c19a0c483d43732
test "$(git hash-object crate/src/botany.rs)" = 66dc4e5383493e1d8b2fc44c0bc29c324d87d861
test "$(git hash-object crate/src/root_organic_mineral_field_research.rs)" = d4b162f0502d98126a733449490861cb99396ff2
test "$(git write-tree)" = 333d2f955a50c703d892c385851e63d73a107576
test "$(git hash-object "$EVID/game-only-metrics.json")" = 0dc5b1d5ddd02cbbf9d2d47f165c6413e0dd83a1
test "$(git hash-object "$EVID/game-only-second-reference-digests.json")" = 9f3f99383f454de6be8e7d1137d9c897f00d8506
test "$(git hash-object "$Q/export-opening.cjs")" = 6de5da5e592aa225756cf2a8e5a41b3be3028d24
test "$(git hash-object "$Q/actual-opening-fingerprints.json")" = 96bf2713a21c9e84e13912fb13d6710f5853d9f6
test "$(git hash-object js/worldgen.mjs)" = f8feedfafe529603e31d99b0ed96e5418f8b8136
python3 -c 'from pathlib import Path;import sys;s=Path(sys.argv[1]).read_text();k=s[s.index("// Pure WORLD-02"):s.index("const cases=")].rstrip();assert k==Path("js/worldgen.mjs").read_text().replace("export ","").rstrip()' "$Q/export-opening.cjs"

# Only this authorized full game source snapshot; no raw prior results or user files.
CAND="$R/experiments/locked-v333-plant-link-quarter02-proposal-20261228"
test -z "$(git diff --name-only)"
test -z "$(git ls-files --others --exclude-standard)"
manifest="$CAND/candidate-game-source.tsv"
test "$(git hash-object "$manifest")" = 94da0652855d115b685549a9cb393ebe456858b3
while IFS=$'\t' read -r file original candidate; do
  case "$file" in crate/Cargo.toml|crate/src/botany.rs|crate/src/botany/quarter_bridge.rs|crate/src/botany/seed_packet_payment.rs|crate/src/fauna.rs|crate/src/lib.rs|crate/src/lifecycle.rs|crate/src/lifetime.rs|crate/src/plant_links.rs|crate/src/root_organic_mineral_field_research.rs|crate/src/shared_bed.rs|crate/src/sprout.rs):;;*) exit 3;;esac
  if [[ "$original" == absent ]]; then test ! -e "$file"; else test "$(git hash-object "$file")" = "$original"; fi
  test "$(git hash-object "$CAND/source/$file")" = "$candidate"
  cp "$CAND/source/$file" "$file"
  test "$(git hash-object "$file")" = "$candidate"
done < "$manifest"
test "$(wc -l < "$manifest")" -eq 12
{ git diff --name-only; git ls-files --others --exclude-standard; } | LC_ALL=C sort -u > "$P/actual-candidate-changed-paths.txt"
cut -f1 "$manifest" | LC_ALL=C sort > "$P/predeclared-candidate-paths.txt"
cmp "$P/actual-candidate-changed-paths.txt" "$P/predeclared-candidate-paths.txt"
while IFS=$'\t' read -r file original candidate; do git add -- "$file"; done < "$manifest"
test -z "$(git diff --name-only)"
test -z "$(git ls-files --others --exclude-standard)"
{
 printf 'research=%s\nsource=%s\nbaseCompositeTree=%s\ncandidateTree=%s\noriginalWasmDist=%s\nscene=%s\n' "$GITHUB_SHA" "$BASE" 333d2f955a50c703d892c385851e63d73a107576 "$(git write-tree)" "$(git -C "$D" rev-parse HEAD)" "$scene"
 printf 'normalExpiry=preserved\nnotRelease=true\nnoDeployment=true\n'
 rustc --version; cargo --version; node --version
} > "$P/provenance.txt"
test "$(git hash-object crate/Cargo.lock)" = cabfbbdb1fc7a135f589bac0bb34b2a50a720b5c
cp "$manifest" "$P/actual-candidate-game-source.tsv"
snap(){ { date -u --iso-8601=seconds; cat /proc/loadavg;head -n1 /proc/stat;grep -E '^(MemTotal|MemAvailable):' /proc/meminfo;for f in /sys/fs/cgroup/cpu.max /sys/fs/cgroup/cpu.stat /sys/fs/cgroup/memory.current /sys/fs/cgroup/memory.peak;do if test -r "$f";then echo "$f";cat "$f";fi;done; } >"$1"; }
feature=grass-root-organic-second-reserve,mite-paid-low-plant-graze,mite-paid-detrital-energy,fertile-crown-seed,established-root-secondary-mineral,old-terminal-paid-seed
rc=0
if [[ "$scene" == controls-off ]]; then
  snap "$P/before-controls.txt"
  /usr/bin/time -v -o "$P/actual-default-native.time" cargo test --release --locked --manifest-path crate/Cargo.toml --lib -- --test-threads=1 >"$P/actual-default-native.log" 2>&1 || rc=$?
  printf 'actual-default-native-exit=%s\n' "$rc" >"$P/status.txt"
  if ((rc==0)); then
   grep -q 'test result: ok.' "$P/actual-default-native.log"
   /usr/bin/time -v -o "$P/actual-composite-old-controls.time" cargo test --release --locked --manifest-path crate/Cargo.toml --features "$feature" --lib actual_old_terminal02_paid_head_stage_boundaries -- --nocapture --test-threads=1 >"$P/actual-composite-old-controls.log" 2>&1 || rc=$?
   printf 'actual-composite-old-controls-exit=%s\n' "$rc" >>"$P/status.txt"
   if ((rc==0)); then grep -Fq 'ACTUAL_OLD_TERMINAL02 cases=288 original_mature=24 old_paid=72 refused=192 source_expiry_preserved=true' "$P/actual-composite-old-controls.log";grep -q '1 passed; 0 failed' "$P/actual-composite-old-controls.log"; fi
  fi
  if ((rc==0)); then
   /usr/bin/time -v -o "$P/actual-default-non-test-check.time" cargo check --release --locked --manifest-path crate/Cargo.toml --lib >"$P/actual-default-non-test-check.log" 2>&1 || rc=$?
   printf 'actual-default-non-test-check-exit=%s\n' "$rc" >>"$P/status.txt"
  fi
   if ((rc==0)); then
    /usr/bin/time -v -o "$P/actual-reserve-branch-off.time" cargo test --release --locked --manifest-path crate/Cargo.toml --features "$feature,physical-quarter-paid-saturated-min-share" --lib actual_reserve_branch_packets_preserve_native_seed_decision_and_maternal_tissue -- --nocapture --test-threads=1 >"$P/actual-reserve-branch-off.log" 2>&1 || rc=$?
    printf 'actual-reserve-branch-off-exit=%s\n' "$rc" >>"$P/status.txt"
    if ((rc==0));then grep -E 'ACTUAL_ROOTED_RESERVE_CONTROL .* paid=0 rooted_paid=0 ordinary=[1-9][0-9]* .*native_energy_paid=0 self_paid=0 true_owner_and_material_closed=true' "$P/actual-reserve-branch-off.log";fi
   fi
   if ((rc==0)); then
    /usr/bin/time -v -o "$P/actual-prior-reserve-only.time" cargo test --release --locked --manifest-path crate/Cargo.toml --features "$feature,physical-quarter-paid-saturated-min-share,physical-quarter-reserve-branch-packet" --lib actual_reserve_branch_packets_preserve_native_seed_decision_and_maternal_tissue -- --nocapture --test-threads=1 >"$P/actual-prior-reserve-only.log" 2>&1 || rc=$?
    printf 'actual-prior-reserve-only-exit=%s\n' "$rc" >>"$P/status.txt"
    if ((rc==0));then grep -E 'ACTUAL_ROOTED_RESERVE_CONTROL .* paid=[1-9][0-9]* rooted_paid=0 ordinary=[1-9][0-9]* .*native_energy_paid=0 self_paid=0 true_owner_and_material_closed=true' "$P/actual-prior-reserve-only.log";fi
   fi
   if ((rc==0)); then
    /usr/bin/time -v -o "$P/actual-prior-rooted-reserve.time" cargo test --release --locked --manifest-path crate/Cargo.toml --features "$feature,physical-quarter-paid-saturated-min-share,physical-quarter-reserve-branch-packet,physical-quarter-rooted-reserve-source" --lib actual_reserve_branch_packets_preserve_native_seed_decision_and_maternal_tissue -- --nocapture --test-threads=1 >"$P/actual-prior-rooted-reserve.log" 2>&1 || rc=$?
    printf 'actual-prior-rooted-reserve-exit=%s\n' "$rc" >>"$P/status.txt"
    if ((rc==0));then grep -E 'ACTUAL_ROOTED_RESERVE_CONTROL .* paid=[1-9][0-9]* rooted_paid=[1-9][0-9]* ordinary=[1-9][0-9]* .*native_energy_paid=0 self_paid=0 true_owner_and_material_closed=true' "$P/actual-prior-rooted-reserve.log";fi
   fi
   if ((rc==0));then
    /usr/bin/time -v -o "$P/actual-native-energy-without-self-funding.time" cargo test --release --locked --manifest-path crate/Cargo.toml --features "$feature,physical-quarter-paid-saturated-min-share,physical-quarter-reserve-branch-packet,physical-quarter-rooted-reserve-source,physical-quarter-reserve-native-energy" --lib actual_reserve_branch_packets_preserve_native_seed_decision_and_maternal_tissue -- --nocapture --test-threads=1 >"$P/actual-native-energy-without-self-funding.log" 2>&1 || rc=$?
    printf 'actual-native-energy-without-self-funding-exit=%s\n' "$rc" >>"$P/status.txt"
    if ((rc==0));then grep -E 'ACTUAL_ROOTED_RESERVE_CONTROL .* paid=[1-9][0-9]* rooted_paid=[1-9][0-9]* ordinary=[1-9][0-9]* .*native_energy_paid=[1-9][0-9]* self_paid=0 true_owner_and_material_closed=true' "$P/actual-native-energy-without-self-funding.log";fi
   fi
  snap "$P/after-controls.txt"
elif [[ "$scene" == controls-on ]]; then
  feature="$feature,physical-quarter-paid-saturated-min-share,physical-quarter-reserve-branch-packet,physical-quarter-rooted-reserve-source,physical-quarter-reserve-native-energy,physical-quarter-self-funded-native-branch"
  snap "$P/before-controls.txt"
  /usr/bin/time -v -o "$P/actual-new-physical-controls.time" cargo test --release --locked --manifest-path crate/Cargo.toml --features "$feature" --lib actual_plant_links02_growth_replacement_and_atomic_real_host -- --nocapture --test-threads=1 >"$P/actual-new-physical-controls.log" 2>&1 || rc=$?
  printf 'actual-new-physical-controls-exit=%s\n' "$rc" >"$P/status.txt"
  if ((rc==0)); then
   grep -Fq 'ACTUAL_PLANT_LINKS02 actual_paid_shoots=32 actual_atomic_restorations=32 independent_same_age_rejections=32 topology_negative=true' "$P/actual-new-physical-controls.log"
   grep -q '1 passed; 0 failed' "$P/actual-new-physical-controls.log"
   /usr/bin/time -v -o "$P/actual-composite-old-controls.time" cargo test --release --locked --manifest-path crate/Cargo.toml --features "$feature" --lib actual_old_terminal02_paid_head_stage_boundaries -- --nocapture --test-threads=1 >"$P/actual-composite-old-controls.log" 2>&1 || rc=$?
   printf 'actual-composite-old-controls-exit=%s\n' "$rc" >>"$P/status.txt"
   if ((rc==0)); then grep -Fq 'ACTUAL_OLD_TERMINAL02 cases=288 original_mature=24 old_paid=72 refused=192 source_expiry_preserved=true' "$P/actual-composite-old-controls.log";grep -q '1 passed; 0 failed' "$P/actual-composite-old-controls.log"; fi
  fi
  if ((rc==0)); then
   /usr/bin/time -v -o "$P/actual-observerless-no-link-controls.time" cargo test --release --locked --manifest-path crate/Cargo.toml --features "$feature" --lib actual_observerless_quarter_no_same_age_proximity_payment -- --nocapture --test-threads=1 >"$P/actual-observerless-no-link-controls.log" 2>&1 || rc=$?
   printf 'actual-observerless-no-link-controls-exit=%s\n' "$rc" >>"$P/status.txt"
   if ((rc==0)); then grep -Fq 'ACTUAL_OBSERVERLESS_QUARTER_NO_LINK cases=32 paid=0 same_age_independent=true witness_absent=true' "$P/actual-observerless-no-link-controls.log";grep -q '1 passed; 0 failed' "$P/actual-observerless-no-link-controls.log"; fi
  fi
  if ((rc==0)); then
   /usr/bin/time -v -o "$P/actual-layer-graph-checkpoint-controls.time" cargo test --release --locked --manifest-path crate/Cargo.toml --features "$feature" --lib actual_operation_link_checkpoint_real_growth_projection_and_old_empty -- --nocapture --test-threads=1 >"$P/actual-layer-graph-checkpoint-controls.log" 2>&1 || rc=$?
   printf 'actual-layer-graph-checkpoint-controls-exit=%s\n' "$rc" >>"$P/status.txt"
   if ((rc==0)); then grep -Fq 'ACTUAL_PLANT_LINK_SAVE_CODEC cases=32 paid_growth_atomic_roundtrip=true malformed_rejected=true old_missing_empty_no_inference=true' "$P/actual-layer-graph-checkpoint-controls.log";grep -q '1 passed; 0 failed' "$P/actual-layer-graph-checkpoint-controls.log"; fi
  fi
  if ((rc==0)); then
   /usr/bin/time -v -o "$P/actual-new-finite-share-controls.time" cargo test --release --locked --manifest-path crate/Cargo.toml --features "$feature" --lib actual_saturated_minimum_share_finite_original_policy_boundaries -- --nocapture --test-threads=1 >"$P/actual-new-finite-share-controls.log" 2>&1 || rc=$?
   printf 'actual-new-finite-share-controls-exit=%s\n' "$rc" >>"$P/status.txt"
   if ((rc==0)); then grep -Fq 'ACTUAL_SAT_MIN_FINITE_ALLOCATION old_exact=712 newly_fundamental_paid=336 refused=4608 no_added_material=true' "$P/actual-new-finite-share-controls.log";grep -q '1 passed; 0 failed' "$P/actual-new-finite-share-controls.log"; fi
  fi
  if ((rc==0)); then
   /usr/bin/time -v -o "$P/actual-new-real-share-controls.time" cargo test --release --locked --manifest-path crate/Cargo.toml --features "$feature" --lib actual_saturated_minimum_share_real_terminal_ownership_and_paid_bank -- --nocapture --test-threads=1 >"$P/actual-new-real-share-controls.log" 2>&1 || rc=$?
   printf 'actual-new-real-share-controls-exit=%s\n' "$rc" >>"$P/status.txt"
   if ((rc==0)); then grep -Fq 'ACTUAL_SAT_MIN_REAL_PAID newly_paid=64 previous_paid=64 refused=128 real_owner=true material_closed=true' "$P/actual-new-real-share-controls.log";grep -q '1 passed; 0 failed' "$P/actual-new-real-share-controls.log"; fi
  fi
   if ((rc==0)); then
    /usr/bin/time -v -o "$P/actual-reserve-branch-on.time" cargo test --release --locked --manifest-path crate/Cargo.toml --features "$feature" --lib actual_reserve_branch_packets_preserve_native_seed_decision_and_maternal_tissue -- --nocapture --test-threads=1 >"$P/actual-reserve-branch-on.log" 2>&1 || rc=$?
    printf 'actual-reserve-branch-on-exit=%s\n' "$rc" >>"$P/status.txt"
    if ((rc==0));then grep -E 'ACTUAL_ROOTED_RESERVE_CONTROL .* paid=[1-9][0-9]* rooted_paid=[1-9][0-9]* ordinary=[1-9][0-9]* .*native_energy_paid=[1-9][0-9]* self_paid=[1-9][0-9]* true_owner_and_material_closed=true' "$P/actual-reserve-branch-on.log";fi
   fi
   if ((rc==0));then
    /usr/bin/time -v -o "$P/actual-new-non-test-check.time" cargo check --release --locked --manifest-path crate/Cargo.toml --features "$feature" --lib >"$P/actual-new-non-test-check.log" 2>&1 || rc=$?
    printf 'actual-new-non-test-check-exit=%s\n' "$rc" >>"$P/status.txt"
   fi
  if ((rc==0));then
    /usr/bin/time -v -o "$P/actual-held-diagonal-root-controls.time" cargo test --release --locked --manifest-path crate/Cargo.toml --features "$feature,grass-real-diagonal-soil-root" --lib actual_diagonal_soil_root_ -- --nocapture --test-threads=1 >"$P/actual-held-diagonal-root-controls.log" 2>&1 || rc=$?
    printf 'actual-held-diagonal-root-controls-exit=%s\n' "$rc" >>"$P/status.txt"
    if ((rc==0));then grep -q 'ACTUAL_DIAGONAL_SOIL_ROOT enabled=true cases=672 actualNewRoot=336' "$P/actual-held-diagonal-root-controls.log";grep -q 'ACTUAL_DIAGONAL_REAL_QUARTER_BLOCK 48' "$P/actual-held-diagonal-root-controls.log";fi
  fi
  if ((rc==0));then
    export SAND_PAID_YOUNG_GRAZE_CONTROLS="$P/actual-young-graze-controls-off.json"
    /usr/bin/time -v -o "$P/actual-young-graze-controls-off.time" cargo test --release --locked --manifest-path crate/Cargo.toml --features "$feature,grass-real-diagonal-soil-root" --lib actual_paid_young_plant_minimum_graze_native_boundaries -- --nocapture --test-threads=1 >"$P/actual-young-graze-controls-off.log" 2>&1 || rc=$?
    printf 'actual-young-graze-off-controls-exit=%s\n' "$rc" >>"$P/status.txt"
    if ((rc==0));then grep -q 'ACTUAL_PAID_YOUNG_GRAZE enabled=false cases=864 paid=0' "$P/actual-young-graze-controls-off.log";fi
  fi
  if ((rc==0));then
    export SAND_PAID_YOUNG_GRAZE_CONTROLS="$P/actual-young-graze-controls-on.json"
    /usr/bin/time -v -o "$P/actual-young-graze-controls-on.time" cargo test --release --locked --manifest-path crate/Cargo.toml --features "$feature,grass-real-diagonal-soil-root,mite-paid-young-plant-minimum-graze" --lib actual_paid_young_plant_minimum_graze_native_boundaries -- --nocapture --test-threads=1 >"$P/actual-young-graze-controls-on.log" 2>&1 || rc=$?
    printf 'actual-young-graze-on-controls-exit=%s\n' "$rc" >>"$P/status.txt"
    if ((rc==0));then grep -q 'ACTUAL_PAID_YOUNG_GRAZE enabled=true cases=864 paid=240' "$P/actual-young-graze-controls-on.log";fi
  fi
  if ((rc==0));then
    python3 - "$P" >"$P/actual-young-graze-paired-review.json" <<'PY_YOUNG' || rc=$?
from pathlib import Path
import sys,json
p=Path(sys.argv[1]);off=json.loads((p/'actual-young-graze-controls-off.json').read_text());on=json.loads((p/'actual-young-graze-controls-on.json').read_text());assert len(off)==len(on)==864
paid=unchanged=0
for a,b in zip(off,on):
 assert (a['seed'],a['mode'],a['before'])==(b['seed'],b['mode'],b['before']) and not a['expectedNewYoungBite']
 if b['mode']<=4:
  assert b['expectedNewYoungBite'] and a['after']['cells'][49]['species']!='Plant' and b['after']['cells'][49]['species']=='Plant'
  assert a['after']['rng']==b['after']['rng'] and a['after']['stock']==b['after']['stock'];paid+=1
 else:assert a==b;unchanged+=1
assert paid==240 and unchanged==624
print(json.dumps({'actualPairedCases':len(off),'actualPaidYoungGrazesPreserveExistingRoot':paid,'otherActualCasesFullExact':unchanged,'sameActualRngAndStockInPaidCases':True}))
PY_YOUNG
    printf 'actual-young-graze-pair-review-exit=%s\n' "$rc" >>"$P/status.txt"
  fi
  if ((rc==0));then
    /usr/bin/time -v -o "$P/actual-young-graze-non-test-check.time" cargo check --release --locked --manifest-path crate/Cargo.toml --features "$feature,grass-real-diagonal-soil-root,mite-paid-young-plant-minimum-graze" --lib >"$P/actual-young-graze-non-test-check.log" 2>&1 || rc=$?
    printf 'actual-young-graze-non-test-check-exit=%s\n' "$rc" >>"$P/status.txt"
  fi
  if ((rc==0));then
    export SAND_SUPPORTED_ROLL_CONTROLS="$P/actual-supported-roll-controls-off.json"
    /usr/bin/time -v -o "$P/actual-supported-roll-off.time" cargo test --release --locked --manifest-path crate/Cargo.toml --features "$feature,grass-real-diagonal-soil-root,mite-paid-young-plant-minimum-graze" --lib actual_supported_density_roll_paid_native_boundaries -- --nocapture --test-threads=1 >"$P/actual-supported-roll-off.log" 2>&1 || rc=$?
    printf 'actual-supported-roll-off-exit=%s\n' "$rc" >>"$P/status.txt"
    if ((rc==0));then grep -Fq 'ACTUAL_SUPPORTED_DENSITY_ROLL enabled=false cases=640 paid=0 fully_conserved=true' "$P/actual-supported-roll-off.log";fi
  fi
  if ((rc==0));then
    export SAND_SUPPORTED_ROLL_CONTROLS="$P/actual-supported-roll-controls-on.json"
    /usr/bin/time -v -o "$P/actual-supported-roll-on.time" cargo test --release --locked --manifest-path crate/Cargo.toml --features "$feature,grass-real-diagonal-soil-root,mite-paid-young-plant-minimum-graze,physical-quarter-supported-density-roll" --lib actual_supported_density_roll_paid_native_boundaries -- --nocapture --test-threads=1 >"$P/actual-supported-roll-on.log" 2>&1 || rc=$?
    printf 'actual-supported-roll-on-exit=%s\n' "$rc" >>"$P/status.txt"
    if ((rc==0));then grep -Fq 'ACTUAL_SUPPORTED_DENSITY_ROLL enabled=true cases=640 paid=128 fully_conserved=true' "$P/actual-supported-roll-on.log";fi
  fi
  if ((rc==0));then
    python3 - "$P" >"$P/actual-supported-roll-paired-review.json" <<'PY_ROLL' || rc=$?
import json,sys
from pathlib import Path
p=Path(sys.argv[1]);a=json.loads((p/'actual-supported-roll-controls-off.json').read_text());b=json.loads((p/'actual-supported-roll-controls-on.json').read_text());assert len(a)==len(b)==640
changed=unchanged=0
for x,y in zip(a,b):
 assert (x['seed'],x['mode'],x['before'])==(y['seed'],y['mode'],y['before']) and not x['expectedNewRoll']
 if y['mode']<2 or y['mode']>=18:
  assert y['expectedNewRoll'] and x['before']==x['after']
  assert x['after']['physical']==y['after']['physical'] and x['after']['rng']==y['after']['rng'] and x['after']['stock']==y['after']['stock']
  a1,a2={i:pos for pos,i,parent in x['after']['owners']},{i:pos for pos,i,parent in y['after']['owners']}
  assert a1[y['movedId']]==y['from'] and a2[y['movedId']]==y['to'] and {i for i in a1 if a1[i]!=a2[i]}=={y['movedId']}
  changed+=1
 else:assert x==y;unchanged+=1
assert (changed,unchanged)==(128,512)
print(json.dumps(dict(actualPairedCases=640,actualOnePaidGrainLevelRoll=changed,actualOlderStillViableRollCases=64,actualExactAgeExpiryNegativeCases=64,actualOtherFullExact=unchanged,actualRngAndStocksExact=True)))
PY_ROLL
    printf 'actual-supported-roll-pair-review-exit=%s\n' "$rc" >>"$P/status.txt"
  fi
  if ((rc==0));then
    /usr/bin/time -v -o "$P/actual-supported-roll-non-test-check.time" cargo check --release --locked --manifest-path crate/Cargo.toml --features "$feature,grass-real-diagonal-soil-root,mite-paid-young-plant-minimum-graze,physical-quarter-supported-density-roll" --lib >"$P/actual-supported-roll-non-test-check.log" 2>&1 || rc=$?
    printf 'actual-supported-roll-non-test-check-exit=%s\n' "$rc" >>"$P/status.txt"
  fi
  if ((rc==0));then
    export SAND_EXPOSED_HUSK_CONTROLS="$P/actual-exposed-husk-mineral-controls-off.json"
    /usr/bin/time -v -o "$P/actual-exposed-husk-mineral-off.time" cargo test --release --locked --manifest-path crate/Cargo.toml --features "$feature,grass-real-diagonal-soil-root,mite-paid-young-plant-minimum-graze,physical-quarter-supported-density-roll" --lib actual_exposed_paid_husk_mineral_mite_boundaries -- --nocapture --test-threads=1 >"$P/actual-exposed-husk-mineral-off.log" 2>&1 || rc=$?
    printf 'actual-exposed-husk-mineral-off-exit=%s\n' "$rc" >>"$P/status.txt"
    if ((rc==0));then grep -Fq 'ACTUAL_EXPOSED_PAID_HUSK_MINERAL enabled=false cases=640 actualPaid=0 realMaterialIdentityRng=true' "$P/actual-exposed-husk-mineral-off.log";fi
  fi
  if ((rc==0));then
    export SAND_EXPOSED_HUSK_CONTROLS="$P/actual-exposed-husk-mineral-controls-on.json"
    /usr/bin/time -v -o "$P/actual-exposed-husk-mineral-on.time" cargo test --release --locked --manifest-path crate/Cargo.toml --features "$feature,grass-real-diagonal-soil-root,mite-paid-young-plant-minimum-graze,physical-quarter-supported-density-roll,physical-quarter-exposed-paid-husk-mineral" --lib actual_exposed_paid_husk_mineral_mite_boundaries -- --nocapture --test-threads=1 >"$P/actual-exposed-husk-mineral-on.log" 2>&1 || rc=$?
    printf 'actual-exposed-husk-mineral-on-exit=%s\n' "$rc" >>"$P/status.txt"
    if ((rc==0));then grep -Fq 'ACTUAL_EXPOSED_PAID_HUSK_MINERAL enabled=true cases=640 actualPaid=96 realMaterialIdentityRng=true' "$P/actual-exposed-husk-mineral-on.log";fi
  fi
  if ((rc==0));then
    python3 - "$P" >"$P/actual-exposed-husk-mineral-paired-review.json" <<'PY_HUSK' || rc=$?
import json,sys
from pathlib import Path
p=Path(sys.argv[1]);a=json.loads((p/'actual-exposed-husk-mineral-controls-off.json').read_text());b=json.loads((p/'actual-exposed-husk-mineral-controls-on.json').read_text());assert len(a)==len(b)==640
changed=unchanged=0
for x,y in zip(a,b):
 assert (x['seed'],x['mode'],x['before'])==(y['seed'],y['mode'],y['before']) and not x['expectedHuskMineral']
 if y['mode']<=2:
  assert y['expectedHuskMineral'] and x['after']['rng']==y['after']['rng'] and x['after']['stock']==y['after']['stock']
  m=y['actorSite'];a1=y['before']['cells'][m];b1=y['after']['cells'][m];assert b1['ra']==a1['ra'] and b1['rb']==a1['rb']+16 and x['after']['cells'][m]['rb']>>4==0
  assert x['after']['trial']['records'][y['selected']]['finish'][1]=='Eaten' and y['after']['trial']['records'][y['selected']]['finish'] is None
  assert y['before']['bankStock'][0]==y['after']['bankStock'][0] and y['before']['bankStock'][1]-y['after']['bankStock'][1]==4
  assert y['before']['owners']==y['after']['owners'] and y['before']['counters']==y['after']['counters']
  changed+=1
 else:assert x==y;unchanged+=1
assert (changed,unchanged)==(96,544)
print(json.dumps(dict(actualPaired=640,actualWholePaidHuskMineral=changed,actualLivingSelectedFineSeedPreservedAtAction=changed,actualOtherFullExact=unchanged)))
PY_HUSK
    printf 'actual-exposed-husk-mineral-pair-review-exit=%s\n' "$rc" >>"$P/status.txt"
  fi
  if ((rc==0));then
    /usr/bin/time -v -o "$P/actual-exposed-husk-mineral-non-test-check.time" cargo check --release --locked --manifest-path crate/Cargo.toml --features "$feature,grass-real-diagonal-soil-root,mite-paid-young-plant-minimum-graze,physical-quarter-supported-density-roll,physical-quarter-exposed-paid-husk-mineral" --lib >"$P/actual-exposed-husk-mineral-non-test-check.log" 2>&1 || rc=$?
    printf 'actual-exposed-husk-mineral-non-test-check-exit=%s\n' "$rc" >>"$P/status.txt"
  fi
  if ((rc==0));then
    export SAND_PAID_DIRECT_ROOT_GRAZE_CONTROLS="$P/actual-direct-root-graze-controls-off.json"
    /usr/bin/time -v -o "$P/actual-direct-root-graze-off.time" cargo test --release --locked --manifest-path crate/Cargo.toml --features "$feature,grass-real-diagonal-soil-root,mite-paid-young-plant-minimum-graze,physical-quarter-supported-density-roll" --lib actual_paid_direct_root_reserve_graze_native_boundaries -- --nocapture --test-threads=1 >"$P/actual-direct-root-graze-off.log" 2>&1 || rc=$?
    printf 'actual-direct-root-graze-off-exit=%s\n' "$rc" >>"$P/status.txt"
    if ((rc==0));then grep -Fq 'ACTUAL_PAID_DIRECT_ROOT_RESERVE_GRAZE enabled=false cases=960 actualPaid=0 ownStructureMaterialUnchanged=true' "$P/actual-direct-root-graze-off.log";fi
  fi
  if ((rc==0));then
    export SAND_PAID_DIRECT_ROOT_GRAZE_CONTROLS="$P/actual-direct-root-graze-controls-on.json"
    /usr/bin/time -v -o "$P/actual-direct-root-graze-on.time" cargo test --release --locked --manifest-path crate/Cargo.toml --features "$feature,grass-real-diagonal-soil-root,mite-paid-young-plant-minimum-graze,physical-quarter-supported-density-roll,mite-paid-direct-root-reserve-graze" --lib actual_paid_direct_root_reserve_graze_native_boundaries -- --nocapture --test-threads=1 >"$P/actual-direct-root-graze-on.log" 2>&1 || rc=$?
    printf 'actual-direct-root-graze-on-exit=%s\n' "$rc" >>"$P/status.txt"
    if ((rc==0));then grep -Fq 'ACTUAL_PAID_DIRECT_ROOT_RESERVE_GRAZE enabled=true cases=960 actualPaid=288 ownStructureMaterialUnchanged=true' "$P/actual-direct-root-graze-on.log";fi
  fi
  if ((rc==0));then
    python3 - "$P" >"$P/actual-direct-root-graze-paired-review.json" <<'PY_ROOT_GRAZE' || rc=$?
import json,sys
from pathlib import Path
p=Path(sys.argv[1]);a=json.loads((p/'actual-direct-root-graze-controls-off.json').read_text());b=json.loads((p/'actual-direct-root-graze-controls-on.json').read_text());assert len(a)==len(b)==960
changed=unchanged=0
for x,y in zip(a,b):
 assert (x['seed'],x['mode'],x['before'])==(y['seed'],y['mode'],y['before'])and not x['expectedRootGraze']
 if y['mode']<=5:
  assert y['expectedRootGraze'];i,j,k=y['miteSite'],y['plantSite'],y['bed']
  assert x['after']['cells'][j]['species']!='Plant'and y['after']['cells'][j]['species']=='Plant'and y['after']['cells'][j]['ra']==22
  assert y['after']['cells'][i]['ra']<72 and y['before']['cells'][k]==y['after']['cells'][k]
  assert y['before']['trial']==y['after']['trial'] and y['before']['birth']==y['after']['birth'] and y['before']['rng']==y['after']['rng']
  assert x['after']['stock']==y['after']['stock'];changed+=1
 else:assert x==y;unchanged+=1
assert (changed,unchanged)==(288,672)
print(json.dumps(dict(actualPaired=960,actualNewPaidPreservedRoot=changed,actualPaidInsufficientImmediateBroodEnergy=True,actualOtherFullExact=unchanged)))
PY_ROOT_GRAZE
    printf 'actual-direct-root-graze-pair-review-exit=%s\n' "$rc" >>"$P/status.txt"
  fi
  if ((rc==0));then
    /usr/bin/time -v -o "$P/actual-direct-root-graze-non-test-check.time" cargo check --release --locked --manifest-path crate/Cargo.toml --features "$feature,grass-real-diagonal-soil-root,mite-paid-young-plant-minimum-graze,physical-quarter-supported-density-roll,mite-paid-direct-root-reserve-graze" --lib >"$P/actual-direct-root-graze-non-test-check.log" 2>&1 || rc=$?
    printf 'actual-direct-root-graze-non-test-check-exit=%s\n' "$rc" >>"$P/status.txt"
  fi
  if ((rc==0));then
    export SAND_COMPLETE_PAID_GRAIN_CONTROLS="$P/actual-complete-grain-mineral-controls-off.json"
    /usr/bin/time -v -o "$P/actual-complete-grain-mineral-off.time" cargo test --release --locked --manifest-path crate/Cargo.toml --features "$feature,grass-real-diagonal-soil-root,mite-paid-young-plant-minimum-graze,physical-quarter-supported-density-roll,mite-paid-direct-root-reserve-graze" --lib actual_complete_paid_grain_mineral_mite_boundaries -- --nocapture --test-threads=1 >"$P/actual-complete-grain-mineral-off.log" 2>&1 || rc=$?
    printf 'actual-complete-grain-mineral-off-exit=%s\n' "$rc" >>"$P/status.txt"
    if ((rc==0));then grep -Fq 'ACTUAL_COMPLETE_PAID_GRAIN_MINERAL enabled=false cases=672 actualPaid=0 trueStructuralMineralConserved=true' "$P/actual-complete-grain-mineral-off.log";fi
  fi
  if ((rc==0));then
    export SAND_COMPLETE_PAID_GRAIN_CONTROLS="$P/actual-complete-grain-mineral-controls-on.json"
    /usr/bin/time -v -o "$P/actual-complete-grain-mineral-on.time" cargo test --release --locked --manifest-path crate/Cargo.toml --features "$feature,grass-real-diagonal-soil-root,mite-paid-young-plant-minimum-graze,physical-quarter-supported-density-roll,mite-paid-direct-root-reserve-graze,physical-quarter-complete-paid-grain-mineral" --lib actual_complete_paid_grain_mineral_mite_boundaries -- --nocapture --test-threads=1 >"$P/actual-complete-grain-mineral-on.log" 2>&1 || rc=$?
    printf 'actual-complete-grain-mineral-on-exit=%s\n' "$rc" >>"$P/status.txt"
    if ((rc==0));then grep -Fq 'ACTUAL_COMPLETE_PAID_GRAIN_MINERAL enabled=true cases=672 actualPaid=96 trueStructuralMineralConserved=true' "$P/actual-complete-grain-mineral-on.log";fi
  fi
  if ((rc==0));then
    python3 - "$P" >"$P/actual-complete-grain-mineral-paired-review.json" <<'PY_GROUP' || rc=$?
import json,sys
from pathlib import Path
p=Path(sys.argv[1]);a=json.loads((p/'actual-complete-grain-mineral-controls-off.json').read_text());b=json.loads((p/'actual-complete-grain-mineral-controls-on.json').read_text());assert len(a)==len(b)==672
changed=unchanged=0
for x,y in zip(a,b):
 assert (x['seed'],x['mode'],x['before'])==(y['seed'],y['mode'],y['before'])and not x['expectedCompleteMineralMeal']
 if y['mode']<=2:
  assert y['expectedCompleteMineralMeal'];i=y['miteSite'];ids=y['targetIDs'];assert len(ids)==4
  assert x['after']['trial']['records'][ids[0]]['finish'][1]=='Eaten' and all(x['after']['trial']['records'][k]['finish'] is None for k in ids[1:])
  assert all(y['after']['trial']['records'][k]['finish'][1]=='Eaten'for k in ids)
  m=y['before']['cells'][i];n=y['after']['cells'][i]
  assert n['ra']==m['ra']+28 and n['rb']>>4==1 and x['after']['cells'][i]['rb']>>4==0
  assert x['after']['rng']==y['after']['rng']and x['after']['stock']==y['after']['stock']and y['before']['bankStock'][1]-y['after']['bankStock'][1]==4
  preserved={idx for slot,idx,parent in y['after']['owners']}
  assert preserved=={idx for slot,idx,parent in y['before']['owners']}-set(ids)and len(preserved)==4
  changed+=1
 else:assert x==y;unchanged+=1
assert (changed,unchanged)==(96,576)
print(json.dumps(dict(actualPaired=672,actualFourPaidGrainMeals=changed,actualOneStructuralMineralPaid=changed,actualOtherFullExact=unchanged)))
PY_GROUP
    printf 'actual-complete-grain-mineral-pair-review-exit=%s\n' "$rc" >>"$P/status.txt"
  fi
  if ((rc==0));then
    /usr/bin/time -v -o "$P/actual-complete-grain-mineral-non-test-check.time" cargo check --release --locked --manifest-path crate/Cargo.toml --features "$feature,grass-real-diagonal-soil-root,mite-paid-young-plant-minimum-graze,physical-quarter-supported-density-roll,mite-paid-direct-root-reserve-graze,physical-quarter-complete-paid-grain-mineral" --lib >"$P/actual-complete-grain-mineral-non-test-check.log" 2>&1 || rc=$?
    printf 'actual-complete-grain-mineral-non-test-check-exit=%s\n' "$rc" >>"$P/status.txt"
  fi
  if ((rc==0));then
    export SAND_PAID_SOIL_DIRECT_BROOD_CONTROLS="$P/actual-soil-direct-brood-controls-off.json"
    /usr/bin/time -v -o "$P/actual-soil-direct-brood-off.time" cargo test --release --locked --manifest-path crate/Cargo.toml --features "$feature,grass-real-diagonal-soil-root,mite-paid-young-plant-minimum-graze,physical-quarter-supported-density-roll,mite-paid-direct-root-reserve-graze" --lib actual_paid_soil_direct_brood_native_boundaries -- --nocapture --test-threads=1 >"$P/actual-soil-direct-brood-off.log" 2>&1 || rc=$?
    printf 'actual-soil-direct-brood-off-exit=%s\n' "$rc" >>"$P/status.txt"
    if ((rc==0));then grep -Eq 'ACTUAL_PAID_SOIL_DIRECT_BROOD enabled=false cases=960 eligible=240 actualPaid=0 nativeExpected=[1-9][0-9]* trueSourceAndRoll=true' "$P/actual-soil-direct-brood-off.log";fi
  fi
  if ((rc==0));then
    export SAND_PAID_SOIL_DIRECT_BROOD_CONTROLS="$P/actual-soil-direct-brood-controls-on.json"
    /usr/bin/time -v -o "$P/actual-soil-direct-brood-on.time" cargo test --release --locked --manifest-path crate/Cargo.toml --features "$feature,grass-real-diagonal-soil-root,mite-paid-young-plant-minimum-graze,physical-quarter-supported-density-roll,mite-paid-direct-root-reserve-graze,mite-paid-soil-direct-brood" --lib actual_paid_soil_direct_brood_native_boundaries -- --nocapture --test-threads=1 >"$P/actual-soil-direct-brood-on.log" 2>&1 || rc=$?
    printf 'actual-soil-direct-brood-on-exit=%s\n' "$rc" >>"$P/status.txt"
    if ((rc==0));then grep -Eq 'ACTUAL_PAID_SOIL_DIRECT_BROOD enabled=true cases=960 eligible=240 actualPaid=[1-9][0-9]* nativeExpected=[1-9][0-9]* trueSourceAndRoll=true' "$P/actual-soil-direct-brood-on.log";fi
  fi
  if ((rc==0));then
    python3 - "$P" >"$P/actual-soil-direct-brood-paired-review.json" <<'PY_SOIL_BROOD' || rc=$?
import json,sys
from pathlib import Path
p=Path(sys.argv[1]);a=json.loads((p/'actual-soil-direct-brood-controls-off.json').read_text());b=json.loads((p/'actual-soil-direct-brood-controls-on.json').read_text());assert len(a)==len(b)==960
eligible=paid=failed=unchanged=0
for x,y in zip(a,b):
 assert (x['seed'],x['mode'],x['before'],x['oracleRoll'],x['oracleAfterRoll'])==(y['seed'],y['mode'],y['before'],y['oracleRoll'],y['oracleAfterRoll']) and not x['actualNewAttempt']
 if y['actualNewContextExpected']:
  assert y['actualNewAttempt'] and len(y['witness'])==1;eligible+=1;v=y['witness'][0]
  assert v['roll']==y['oracleRoll'] and v['rngAfterRoll']==y['oracleAfterRoll'] and v['actualPaidBirth']==y['actualPaidBirth']==(v['roll']==0)
  if v['actualPaidBirth']:
   assert v['donorBefore']['ra']-v['donorAfter']['ra']==1 and v['donorBefore']['rb']==v['donorAfter']['rb'] and v['actualMineralPaid']==1 and v['actualEnergyPaid']==36
   child=v['child'];assert y['after']['trial']['records'][child]['parent']==v['parent'];paid+=1
  else:
   assert v['child'] is None and v['donorBefore']==v['donorAfter']and v['parentBefore']==v['parentAfter']and v['targetBefore']==v['targetAfter']and v['actualMineralPaid']==0;failed+=1
  assert x['after']['stock']==y['after']['stock']
 else:assert x==y;unchanged+=1
assert eligible==240 and paid==sum(v['oracleRoll']==0 for v in b if v['actualNewContextExpected'])and failed==240-paid and unchanged==720
print(json.dumps(dict(actualPaired=960,actualEligibleNativeAttempts=eligible,actualSuccessfulRealSoilMineralAndBirths=paid,actualFailedRollsWithoutDebit=failed,actualOtherFullExact=unchanged)))
PY_SOIL_BROOD
    printf 'actual-soil-direct-brood-pair-review-exit=%s\n' "$rc" >>"$P/status.txt"
  fi
  if ((rc==0));then
    /usr/bin/time -v -o "$P/actual-soil-direct-brood-non-test-check.time" cargo check --release --locked --manifest-path crate/Cargo.toml --features "$feature,grass-real-diagonal-soil-root,mite-paid-young-plant-minimum-graze,physical-quarter-supported-density-roll,mite-paid-direct-root-reserve-graze,mite-paid-soil-direct-brood" --lib >"$P/actual-soil-direct-brood-non-test-check.log" 2>&1 || rc=$?
    printf 'actual-soil-direct-brood-non-test-check-exit=%s\n' "$rc" >>"$P/status.txt"
  fi
  if ((rc==0));then
    export SAND_GRAVITY_ROOT_SEAT_CONTROLS="$P/actual-gravity-root-seat-controls-off.json"
    export SAND_GRAVITY_ROOT_REAL_FINE_CONTROLS="$P/actual-gravity-root-real-fine-off.json"
    /usr/bin/time -v -o "$P/actual-gravity-root-seat-off.time" cargo test --release --locked --manifest-path crate/Cargo.toml --features "$feature,grass-real-diagonal-soil-root,mite-paid-young-plant-minimum-graze,physical-quarter-supported-density-roll,mite-paid-direct-root-reserve-graze" --lib actual_gravity_ -- --nocapture --test-threads=1 >"$P/actual-gravity-root-seat-off.log" 2>&1 || rc=$?
    printf 'actual-gravity-root-seat-off-exit=%s\n' "$rc" >>"$P/status.txt"
    if ((rc==0));then grep -Fq 'ACTUAL_GRAVITY_ISOLATED_ROOT_SEAT enabled=false cases=1104 actualMoved=0 actualNextDirectPayments=0 exactBodyAndSoil=true' "$P/actual-gravity-root-seat-off.log";grep -Fq 'ACTUAL_GRAVITY_ROOT_REAL_FINE_BLOCK 48' "$P/actual-gravity-root-seat-off.log";fi
  fi
  if ((rc==0));then
    export SAND_GRAVITY_ROOT_SEAT_CONTROLS="$P/actual-gravity-root-seat-controls-on.json"
    export SAND_GRAVITY_ROOT_REAL_FINE_CONTROLS="$P/actual-gravity-root-real-fine-on.json"
    /usr/bin/time -v -o "$P/actual-gravity-root-seat-on.time" cargo test --release --locked --manifest-path crate/Cargo.toml --features "$feature,grass-real-diagonal-soil-root,mite-paid-young-plant-minimum-graze,physical-quarter-supported-density-roll,mite-paid-direct-root-reserve-graze,grass-gravity-isolated-root-seat" --lib actual_gravity_ -- --nocapture --test-threads=1 >"$P/actual-gravity-root-seat-on.log" 2>&1 || rc=$?
    printf 'actual-gravity-root-seat-on-exit=%s\n' "$rc" >>"$P/status.txt"
    if ((rc==0));then grep -Fq 'ACTUAL_GRAVITY_ISOLATED_ROOT_SEAT enabled=true cases=1104 actualMoved=240 actualNextDirectPayments=192 exactBodyAndSoil=true' "$P/actual-gravity-root-seat-on.log";grep -Fq 'ACTUAL_GRAVITY_ROOT_REAL_FINE_BLOCK 48' "$P/actual-gravity-root-seat-on.log";fi
  fi
  if ((rc==0));then
    python3 - "$P" >"$P/actual-gravity-root-seat-paired-review.json" <<'PY_GRAVITY_ROOT' || rc=$?
import json,sys
from pathlib import Path
p=Path(sys.argv[1]);a=json.loads((p/'actual-gravity-root-seat-controls-off.json').read_text());b=json.loads((p/'actual-gravity-root-seat-controls-on.json').read_text());assert len(a)==len(b)==1104
moved=paid=neutral=0
for x,y in zip(a,b):
 assert (x['seed'],x['mode'],x['before'],x['source'],x['landing'],x['soil'],x['eligible'])==(y['seed'],y['mode'],y['before'],y['source'],y['landing'],y['soil'],y['eligible'])and not x['moved']
 if y['mode']<=4:
  assert y['moved'] and y['eligible'];i,j,k=y['source'],y['landing'],y['soil'];A,B,C=y['before'],y['after'],y['afterNext']
  assert x['after']['cells'][i]['species']=='Organic'and B['cells'][i]['species']=='Empty'and B['cells'][j]['species']=='Plant'
  assert (A['cells'][i]['ra'],A['cells'][i]['rb'])==(B['cells'][j]['ra'],B['cells'][j]['rb'])and A['cells'][k]==B['cells'][k]
  assert A['birth'][i]==B['birth'][j]==C['birth'][j]and A['heat'][i]==B['heat'][j]
  assert A['trial']['positions'][i]==B['trial']['positions'][j]==C['trial']['positions'][j]and B['trial']['positions'][i]is None
  assert A['stock']==B['stock']==C['stock']==x['after']['stock']and A['rng']==B['rng']==C['rng']==x['after']['rng']
  assert len(y['witness']['actualGravitySeats'])==1
  v=y['witness']['actualGravitySeats'][0];assert v['soilBefore']==v['soilAfter'] and v['sourceStamp']==v['landingStamp'] and v['rngBefore']==v['rngAfter']
  w=int(B['cells'][j]['rb']%16<6);n=int(B['cells'][j]['rb']//16<4 and B['cells'][j]['rb']%16+w>0)
  assert C['cells'][j]['rb']==B['cells'][j]['rb']+w+16*n and C['cells'][k]['ra']==B['cells'][k]['ra']-n and C['cells'][k]['rb']==B['cells'][k]['rb']-w
  z=y['witness']['actualNextNativeDirectPayments'];assert len(z)==int(w+n>0)
  if z:assert z[0]['tick']==v['tick']+8 and z[0]['owner']==v['owner']and (z[0]['waterPaid'],z[0]['mineralPaid'])==(w,n);paid+=1
  moved+=1
 else:assert x==y;neutral+=1
assert (moved,paid,neutral)==(240,192,864)
f=json.loads((p/'actual-gravity-root-real-fine-off.json').read_text());g=json.loads((p/'actual-gravity-root-real-fine-on.json').read_text());assert len(f)==48 and f==g
print(json.dumps(dict(actualPaired=1104,actualSameLivingGravitySeats=moved,actualNextNativeDirectSoilPayments=paid,actualOtherFullExact=neutral,actualRealPaidFineBlockedFullExact=len(f))))
PY_GRAVITY_ROOT
    printf 'actual-gravity-root-seat-pair-review-exit=%s\n' "$rc" >>"$P/status.txt"
  fi
  if ((rc==0));then
    /usr/bin/time -v -o "$P/actual-gravity-root-seat-non-test-check.time" cargo check --release --locked --manifest-path crate/Cargo.toml --features "$feature,grass-real-diagonal-soil-root,mite-paid-young-plant-minimum-graze,physical-quarter-supported-density-roll,mite-paid-direct-root-reserve-graze,grass-gravity-isolated-root-seat" --lib >"$P/actual-gravity-root-seat-non-test-check.log" 2>&1 || rc=$?
    printf 'actual-gravity-root-seat-non-test-check-exit=%s\n' "$rc" >>"$P/status.txt"
  fi
  if ((rc==0));then
    export SAND_NEEDED_CROWDED_FINE_PRODUCER_CONTROLS="$P/actual-needed-crowded-fine-producer-controls-off.json"
    /usr/bin/time -v -o "$P/actual-needed-crowded-fine-producer-off.time" cargo test --release --locked --manifest-path crate/Cargo.toml --features "$feature,grass-real-diagonal-soil-root,mite-paid-young-plant-minimum-graze,physical-quarter-supported-density-roll,mite-paid-direct-root-reserve-graze" --lib actual_needed_crowded_fine_seed_instead_plant_native -- --nocapture --test-threads=1 >"$P/actual-needed-crowded-fine-producer-off.log" 2>&1 || rc=$?
    printf 'actual-needed-crowded-fine-producer-off-exit=%s\n' "$rc" >>"$P/status.txt"
    if ((rc==0));then grep -Fq 'ACTUAL_NEEDED_CROWDED_FINE_PRODUCER enabled=false cases=1008 actualPaid=0 originalSingleGrainAndLivingProducer=true' "$P/actual-needed-crowded-fine-producer-off.log";fi
  fi
  if ((rc==0));then
    export SAND_NEEDED_CROWDED_FINE_PRODUCER_CONTROLS="$P/actual-needed-crowded-fine-producer-controls-on.json"
    /usr/bin/time -v -o "$P/actual-needed-crowded-fine-producer-on.time" cargo test --release --locked --manifest-path crate/Cargo.toml --features "$feature,grass-real-diagonal-soil-root,mite-paid-young-plant-minimum-graze,physical-quarter-supported-density-roll,mite-paid-direct-root-reserve-graze,physical-quarter-mite-needed-crowded-grain-instead-plant" --lib actual_needed_crowded_fine_seed_instead_plant_native -- --nocapture --test-threads=1 >"$P/actual-needed-crowded-fine-producer-on.log" 2>&1 || rc=$?
    printf 'actual-needed-crowded-fine-producer-on-exit=%s\n' "$rc" >>"$P/status.txt"
    if ((rc==0));then grep -Fq 'ACTUAL_NEEDED_CROWDED_FINE_PRODUCER enabled=true cases=1008 actualPaid=336 originalSingleGrainAndLivingProducer=true' "$P/actual-needed-crowded-fine-producer-on.log";fi
  fi
  if ((rc==0));then
    python3 - "$P" >"$P/actual-needed-crowded-fine-producer-paired-review.json" <<'PY_NEEDED_CROWDED' || rc=$?
import json,sys
from pathlib import Path
p=Path(sys.argv[1]);a=json.loads((p/'actual-needed-crowded-fine-producer-controls-off.json').read_text());b=json.loads((p/'actual-needed-crowded-fine-producer-controls-on.json').read_text());assert len(a)==len(b)==1008
paid=neutral=0
for x,y in zip(a,b):
 assert (x['seed'],x['mode'],x['before'],x['miteSite'],x['ordinaryPlant'],x['fineSite'],x['eligible'])==(y['seed'],y['mode'],y['before'],y['miteSite'],y['ordinaryPlant'],y['fineSite'],y['eligible']) and not x['applied']
 if y['mode']<=6:
  assert y['applied'] and y['eligible'] and len(y['witness'])==1;v=y['witness'][0];i,j,k=y['miteSite'],v['producerSite'],y['fineSite'];A,B,Z=y['before'],y['after'],x['after'];assert v['fineCell']==k
  assert A['cells'][j]==B['cells'][j] and A['cells'][j]!=Z['cells'][j] and A['birth'][j]==B['birth'][j]
  assert A['cells'][i]==v['miteBefore'] and B['cells'][i]==v['miteAfter']
  assert v['waterPaid'] in (0,1) and v['energyPaid']==7 and v['storedMineralPaid']==0 and B['cells'][i]['rb']//16==A['cells'][i]['rb']//16
  assert len(v['remainingGenuineGrains'])==3 and len(A['owners'])==len(B['owners'])+1 and len(A['owners'])==4
  assert v['seed'] in {int(q[1])for q in A['owners']} and v['seed'] not in {int(q[1])for q in B['owners']}
  assert B['trial']['records'][v['seed']]['finish']==[v['tick'],'Eaten']
  assert A['stock']==B['stock']==Z['stock'] and B['rng']==Z['rng']==v['rngBefore']==v['rngAfter']
  assert B['counters'][3]==A['counters'][3]+1 and A['bankStock'][1]==B['bankStock'][1] and A['bankStock'][0]-B['bankStock'][0]==v['waterPaid']
  paid+=1
 else:assert x==y;neutral+=1
assert (paid,neutral)==(336,672)
print(json.dumps(dict(actualPaired=1008,actualSelectedPlantPreservedAndSinglePaidGrain=paid,actualOtherFullExact=neutral)))
PY_NEEDED_CROWDED
    printf 'actual-needed-crowded-fine-producer-pair-review-exit=%s\n' "$rc" >>"$P/status.txt"
  fi
  if ((rc==0));then
    /usr/bin/time -v -o "$P/actual-needed-crowded-fine-producer-non-test-check.time" cargo check --release --locked --manifest-path crate/Cargo.toml --features "$feature,grass-real-diagonal-soil-root,mite-paid-young-plant-minimum-graze,physical-quarter-supported-density-roll,mite-paid-direct-root-reserve-graze,physical-quarter-mite-needed-crowded-grain-instead-plant" --lib >"$P/actual-needed-crowded-fine-producer-non-test-check.log" 2>&1 || rc=$?
    printf 'actual-needed-crowded-fine-producer-non-test-check-exit=%s\n' "$rc" >>"$P/status.txt"
  fi
  if ((rc==0));then
    export SAND_THIRD_CONTIGUOUS_ROOT_MINERAL_CONTROLS="$P/actual-third-contiguous-root-mineral-controls-off.json"
    export SAND_THIRD_CONTIGUOUS_ROOT_REAL_FINE_CONTROLS="$P/actual-third-root-real-fine-off.json"
    /usr/bin/time -v -o "$P/actual-third-contiguous-root-mineral-off.time" cargo test --release --locked --manifest-path crate/Cargo.toml --features "$feature,grass-real-diagonal-soil-root,mite-paid-young-plant-minimum-graze,physical-quarter-supported-density-roll,mite-paid-direct-root-reserve-graze" --lib actual_third_ -- --nocapture --test-threads=1 >"$P/actual-third-contiguous-root-mineral-off.log" 2>&1 || rc=$?
    printf 'actual-third-contiguous-root-mineral-off-exit=%s\n' "$rc" >>"$P/status.txt"
    if ((rc==0));then grep -Fq 'ACTUAL_THIRD_CONTIGUOUS_ROOT_MINERAL enabled=false cases=1200 actualPaid=0 exactContiguousSoilMineral=true' "$P/actual-third-contiguous-root-mineral-off.log";grep -Fq 'ACTUAL_THIRD_ROOT_REAL_FINE_BLOCK 48' "$P/actual-third-contiguous-root-mineral-off.log";fi
  fi
  if ((rc==0));then
    export SAND_THIRD_CONTIGUOUS_ROOT_MINERAL_CONTROLS="$P/actual-third-contiguous-root-mineral-controls-on.json"
    export SAND_THIRD_CONTIGUOUS_ROOT_REAL_FINE_CONTROLS="$P/actual-third-root-real-fine-on.json"
    /usr/bin/time -v -o "$P/actual-third-contiguous-root-mineral-on.time" cargo test --release --locked --manifest-path crate/Cargo.toml --features "$feature,grass-real-diagonal-soil-root,mite-paid-young-plant-minimum-graze,physical-quarter-supported-density-roll,mite-paid-direct-root-reserve-graze,grass-root-contiguous-third-mineral" --lib actual_third_ -- --nocapture --test-threads=1 >"$P/actual-third-contiguous-root-mineral-on.log" 2>&1 || rc=$?
    printf 'actual-third-contiguous-root-mineral-on-exit=%s\n' "$rc" >>"$P/status.txt"
    if ((rc==0));then grep -Fq 'ACTUAL_THIRD_CONTIGUOUS_ROOT_MINERAL enabled=true cases=1200 actualPaid=240 exactContiguousSoilMineral=true' "$P/actual-third-contiguous-root-mineral-on.log";grep -Fq 'ACTUAL_THIRD_ROOT_REAL_FINE_BLOCK 48' "$P/actual-third-contiguous-root-mineral-on.log";fi
  fi
  if ((rc==0));then
    python3 - "$P" >"$P/actual-third-contiguous-root-mineral-paired-review.json" <<'PY_THIRD_ROOT' || rc=$?
import json,sys
from pathlib import Path
p=Path(sys.argv[1]);a=json.loads((p/'actual-third-contiguous-root-mineral-controls-off.json').read_text());b=json.loads((p/'actual-third-contiguous-root-mineral-controls-on.json').read_text());assert len(a)==len(b)==1200
paid=neutral=contact=0
for x,y in zip(a,b):
 assert (x['seed'],x['mode'],x['before'],x['root'],x['first'],x['second'],x['donor'],x['eligible'])==(y['seed'],y['mode'],y['before'],y['root'],y['first'],y['second'],y['donor'],y['eligible']) and not x['applied']
 if y['mode']<=4:
  assert y['applied']and y['eligible']and len(y['witness'])==1;v=y['witness'][0];i,j,k,l=y['root'],y['first'],y['second'],y['donor'];A,B=x['after'],y['after']
  assert (v['root'],v['first'],v['second'],v['donor'])==(i,j,k,l)
  assert v['rootBefore']==A['cells'][i]and v['rootAfter']==B['cells'][i]and v['donorBefore']==A['cells'][l]and v['donorAfter']==B['cells'][l]
  assert v['rootBefore']['rb']//16==0 and v['rootBefore']['rb']%16>0 and B['cells'][i]['rb']==A['cells'][i]['rb']+16
  assert B['cells'][l]['ra']==A['cells'][l]['ra']-1 and B['cells'][l]['rb']==A['cells'][l]['rb'] and A['cells'][i]['ra']==B['cells'][i]['ra']
  assert all(u==w for q,(u,w)in enumerate(zip(A['cells'],B['cells']))if q not in (i,l))
  assert v['firstBefore']==v['firstAfter']==B['cells'][j]and v['secondBefore']==v['secondAfter']==B['cells'][k]
  assert all(A[q]==B[q]for q in A if q!='cells') and v['rngBefore']==v['rngAfter']==B['rng']
  assert v['actualMineralPaid']==1 and v['actualWaterPaid']==0 and v['rootStamp']==B['birth'][i]and v['owner']==B['trial']['positions'][i]
  contact+=v['donorContactsLivingProducer'];paid+=1
 else:assert x==y;neutral+=1
assert (paid,neutral,contact)==(240,960,48)
f=json.loads((p/'actual-third-root-real-fine-off.json').read_text());g=json.loads((p/'actual-third-root-real-fine-on.json').read_text());assert len(f)==48 and f==g
print(json.dumps(dict(actualPaired=1200,actualRealThirdRootMineralDebits=paid,actualProducerContactDonorRows=contact,actualOtherFullExact=neutral,actualRealPaidFineBlockedFullExact=len(f))))
PY_THIRD_ROOT
    printf 'actual-third-contiguous-root-mineral-pair-review-exit=%s\n' "$rc" >>"$P/status.txt"
  fi
  if ((rc==0));then
    /usr/bin/time -v -o "$P/actual-third-contiguous-root-mineral-non-test-check.time" cargo check --release --locked --manifest-path crate/Cargo.toml --features "$feature,grass-real-diagonal-soil-root,mite-paid-young-plant-minimum-graze,physical-quarter-supported-density-roll,mite-paid-direct-root-reserve-graze,grass-root-contiguous-third-mineral" --lib >"$P/actual-third-contiguous-root-mineral-non-test-check.log" 2>&1 || rc=$?
    printf 'actual-third-contiguous-root-mineral-non-test-check-exit=%s\n' "$rc" >>"$P/status.txt"
  fi
  if ((rc==0));then
    export SAND_UNLINKED_LAST_ROOT_CONTROLS="$P/actual-unlinked-last-root-off.json"
    export SAND_UNLINKED_LAST_ROOT_FINE_CONTROLS="$P/actual-unlinked-last-root-fine-off.json"
    /usr/bin/time -v -o "$P/actual-unlinked-last-root-off.time" cargo test --release --locked --manifest-path crate/Cargo.toml --features "$feature,grass-real-diagonal-soil-root,mite-paid-young-plant-minimum-graze,physical-quarter-supported-density-roll,mite-paid-direct-root-reserve-graze" --lib actual_unlinked_last_root_ -- --nocapture --test-threads=1 >"$P/actual-unlinked-last-root-off.log" 2>&1 || rc=$?
    printf 'actual-unlinked-last-root-off-exit=%s\n' "$rc" >>"$P/status.txt"
    if ((rc==0));then grep -Fq 'ACTUAL_UNLINKED_LAST_ROOT enabled=false cases=1008 retained=0 realGrowth=48 realAtomicRestored=48' "$P/actual-unlinked-last-root-off.log";grep -Fq 'ACTUAL_UNLINKED_LAST_ROOT_FINE 48' "$P/actual-unlinked-last-root-off.log";fi
  fi
  if ((rc==0));then
    export SAND_UNLINKED_LAST_ROOT_CONTROLS="$P/actual-unlinked-last-root-on.json"
    export SAND_UNLINKED_LAST_ROOT_FINE_CONTROLS="$P/actual-unlinked-last-root-fine-on.json"
    /usr/bin/time -v -o "$P/actual-unlinked-last-root-on.time" cargo test --release --locked --manifest-path crate/Cargo.toml --features "$feature,grass-real-diagonal-soil-root,mite-paid-young-plant-minimum-graze,physical-quarter-supported-density-roll,mite-paid-direct-root-reserve-graze,grass-unlinked-root-last-mineral" --lib actual_unlinked_last_root_ -- --nocapture --test-threads=1 >"$P/actual-unlinked-last-root-on.log" 2>&1 || rc=$?
    printf 'actual-unlinked-last-root-on-exit=%s\n' "$rc" >>"$P/status.txt"
    if ((rc==0));then grep -Fq 'ACTUAL_UNLINKED_LAST_ROOT enabled=true cases=1008 retained=240 realGrowth=48 realAtomicRestored=48' "$P/actual-unlinked-last-root-on.log";grep -Fq 'ACTUAL_UNLINKED_LAST_ROOT_FINE 48' "$P/actual-unlinked-last-root-on.log";fi
  fi
  if ((rc==0));then
    python3 - "$P" >"$P/actual-unlinked-last-root-paired-review.json" <<'PY_UNLINKED_LAST' || rc=$?
import json,sys
from pathlib import Path
p=Path(sys.argv[1]);a=json.loads((p/'actual-unlinked-last-root-off.json').read_text());b=json.loads((p/'actual-unlinked-last-root-on.json').read_text());assert len(a)==len(b)==1008
held=neutral=linked=restored=0
for x,y in zip(a,b):
 assert (x['seed'],x['mode'],x['before'],x['upper'],x['lower'],x['bed'],x['eligible'])==(y['seed'],y['mode'],y['before'],y['upper'],y['lower'],y['bed'],y['eligible']) and not x['retained']
 if y['mode']<=4:
  assert y['retained']and y['eligible']and len(y['witness'])==1;v=y['witness'][0];i,j=y['upper'],y['lower'];A,B=x['after'],y['after']
  assert v['actualDecisionCount']==1 and v['upper']==i and v['lower']==j and v['upperOwner']!=v['lowerOwner'] and v['actualNoProvenVerticalLink']and v['actualNoMineralTransfer']
  assert v['lowerBefore']['rb']//16==1 and v['lowerAfter']['rb']//16==1 and B['cells'][j]['rb']==A['cells'][j]['rb']+16 and B['cells'][i]['rb']==A['cells'][i]['rb']-16
  assert B['cells'][i]['ra']==A['cells'][i]['ra'] and B['cells'][j]['ra']==A['cells'][j]['ra']
  assert all(u==w for k,(u,w)in enumerate(zip(A['cells'],B['cells']))if k not in (i,j)) and all(A[k]==B[k]for k in A if k!='cells')
  assert A['rng']==B['rng']==x['before']['rng'] and A['stock']==B['stock']==x['before']['stock'];held+=1
 else:
  assert x==y;neutral+=1
  if y['mode']==16:assert y['before']['graph']['actualGraphEdges']==1;linked+=1
  if y['mode']==17:assert y['before']['graph']['actualGraphEdges']==0 and y['before']['graph']['actualDirectMarks']==1 and y['before']['graph']['actualDirectRestorations']>0;restored+=1
assert (held,neutral,linked,restored)==(240,768,48,48)
f=json.loads((p/'actual-unlinked-last-root-fine-off.json').read_text());g=json.loads((p/'actual-unlinked-last-root-fine-on.json').read_text());assert len(f)==48 and f==g
print(json.dumps(dict(actualPaired=1008,actualOriginalProvenLastMineralRetentions=held,actualOtherFullExact=neutral,actualRealGrowthControls=linked,actualRealAtomicallyRestoredControls=restored,actualRealFineBlockedFullExact=len(f))))
PY_UNLINKED_LAST
    printf 'actual-unlinked-last-root-pair-review-exit=%s\n' "$rc" >>"$P/status.txt"
  fi
  if ((rc==0));then
    /usr/bin/time -v -o "$P/actual-unlinked-last-root-non-test-check.time" cargo check --release --locked --manifest-path crate/Cargo.toml --features "$feature,grass-real-diagonal-soil-root,mite-paid-young-plant-minimum-graze,physical-quarter-supported-density-roll,mite-paid-direct-root-reserve-graze,grass-unlinked-root-last-mineral" --lib >"$P/actual-unlinked-last-root-non-test-check.log" 2>&1 || rc=$?
    printf 'actual-unlinked-last-root-non-test-check-exit=%s\n' "$rc" >>"$P/status.txt"
  fi
  if ((rc==0));then
    export SAND_DORMANT_DRY_HEAD_CONTROLS="$P/actual-dormant-dry-head-off.json"
    /usr/bin/time -v -o "$P/actual-dormant-dry-head-off.time" cargo test --release --locked --manifest-path crate/Cargo.toml --features "$feature,grass-real-diagonal-soil-root,mite-paid-young-plant-minimum-graze,physical-quarter-supported-density-roll,mite-paid-direct-root-reserve-graze" --lib actual_dormant_dry_head_original_native_terminal_pairs -- --nocapture --test-threads=1 >"$P/actual-dormant-dry-head-off.log" 2>&1 || rc=$?
    printf 'actual-dormant-dry-head-off-exit=%s\n' "$rc" >>"$P/status.txt"
    if ((rc==0));then grep -Fq 'ACTUAL_DORMANT_DRY_HEAD enabled=false cases=544 newPaid=0 priorPaid=64 nativeTerminal=true' "$P/actual-dormant-dry-head-off.log";fi
  fi
  if ((rc==0));then
    export SAND_DORMANT_DRY_HEAD_CONTROLS="$P/actual-dormant-dry-head-on.json"
    /usr/bin/time -v -o "$P/actual-dormant-dry-head-on.time" cargo test --release --locked --manifest-path crate/Cargo.toml --features "$feature,grass-real-diagonal-soil-root,mite-paid-young-plant-minimum-graze,physical-quarter-supported-density-roll,mite-paid-direct-root-reserve-graze,physical-quarter-paid-dormant-dry-head" --lib actual_dormant_dry_head_original_native_terminal_pairs -- --nocapture --test-threads=1 >"$P/actual-dormant-dry-head-on.log" 2>&1 || rc=$?
    printf 'actual-dormant-dry-head-on-exit=%s\n' "$rc" >>"$P/status.txt"
    if ((rc==0));then grep -Fq 'ACTUAL_DORMANT_DRY_HEAD enabled=true cases=544 newPaid=192 priorPaid=64 nativeTerminal=true' "$P/actual-dormant-dry-head-on.log";fi
  fi
  if ((rc==0));then
    python3 - "$P" >"$P/actual-dormant-dry-head-paired-review.json" <<'PY_DORMANT_DRY' || rc=$?
import json,sys,copy
from pathlib import Path
p=Path(sys.argv[1]);a=json.loads((p/'actual-dormant-dry-head-off.json').read_text());b=json.loads((p/'actual-dormant-dry-head-on.json').read_text());assert len(a)==len(b)==544
paid=neutral=old=proof_counter_only=0
for x,y in zip(a,b):
 assert (x['seed'],x['mode'],x['head'],x['host'],x['targetEnergy'],x['eligible'],x['before'])==(y['seed'],y['mode'],y['head'],y['host'],y['targetEnergy'],y['eligible'],y['before']) and not x['dryPaid'] and not x['proof']
 if y['mode']<=5:
  assert y['dryPaid'] and len(y['proof'])==1;v=y['proof'][0];A,B=y['before'],y['after'];C=x['after'];i,j=y['head'],y['host'];assert j==i+1
  parent=A['trial']['positions'][i];assert parent==A['trial']['positions'][j]==v['parent'] and v['actualParentSurvivedSameTrueLower']
  assert v['actualPaidWater']==v['actualPaidReserveMineral']==0 and v['actualPaidEnergy']==y['targetEnergy'] and sum(v['actualEnergy'])==y['targetEnergy'] and min(v['actualEnergy'])>=12 and v['actualWater']==[0]*4
  assert v['actualStructuralMineralQuarters']==4 and v['actualDirectMark']and v['actualGraphPath']is None and v['lowerBefore']==v['lowerAfter']==A['cells'][j]==B['cells'][j]==C['cells'][j]
  assert C['cells'][i]['species']=='Seed' and C['cells'][i]['rb']==0 and B['cells'][i]['species']=='Empty' and all(u==w for k,(u,w)in enumerate(zip(B['cells'],C['cells']))if k!=i)
  assert B['stock']==C['stock']==A['stock'] and B['rng']==C['rng']==A['rng']==v['rngBefore']==v['rngAfter']
  assert len(B['owners'])==4 and {o[1]for o in B['owners']}==set(v['children']) and all(o[2]==parent for o in B['owners'])
  rr=A['trial']['records'];n=len(rr);assert len(C['trial']['records'])==n+1 and len(B['trial']['records'])==n+4
  assert all(r['species']=='Seed'and r['parent']==parent and r['birth']==v['tick'] and not r['arrival']for r in B['trial']['records'][n:]+C['trial']['records'][n:])
  paid+=1
 else:
  old+=int(y['priorPaid'])
  if x==y:neutral+=1;continue
  # Actual #182 native pair evidence: only the two unproved-link cases
  # run one additional operation-graph proof check. Preserve that
  # real diagnostic difference while requiring all physical, identity,
  # RNG and stock fields byte-for-byte identical after that one check.
  assert y['mode'] in (10,11) and not y['dryPaid'] and not y['proof']
  z=copy.deepcopy(y);A=x['after']['bank']['actualPhysicalCounters'];B=z['after']['bank']['actualPhysicalCounters']
  assert len(A)==len(B)==7 and B[:6]==A[:6] and B[6]==A[6]+1
  z['after']['bank']['actualPhysicalCounters'][6]=A[6]
  assert x==z;proof_counter_only+=1
assert (paid,neutral,proof_counter_only,old)==(192,288,64,64)
print(json.dumps(dict(actualPaired=544,actualNewDryPaidNativeTerminals=paid,actualOtherFullExact=neutral,actualOtherOnlyAdditionalProofCheckCounter=proof_counter_only,actualExistingWetPaid=old,actualNewWater=0)))
PY_DORMANT_DRY
    printf 'actual-dormant-dry-head-pair-review-exit=%s\n' "$rc" >>"$P/status.txt"
  fi
  if ((rc==0));then
    /usr/bin/time -v -o "$P/actual-dormant-dry-head-non-test-check.time" cargo check --release --locked --manifest-path crate/Cargo.toml --features "$feature,grass-real-diagonal-soil-root,mite-paid-young-plant-minimum-graze,physical-quarter-supported-density-roll,mite-paid-direct-root-reserve-graze,physical-quarter-paid-dormant-dry-head" --lib >"$P/actual-dormant-dry-head-non-test-check.log" 2>&1 || rc=$?
    printf 'actual-dormant-dry-head-non-test-check-exit=%s\n' "$rc" >>"$P/status.txt"
  fi
  snap "$P/after-controls.txt"
elif [[ "$scene" == *-450 ]]; then
  feature="$feature,physical-quarter-paid-saturated-min-share,physical-quarter-reserve-branch-packet,physical-quarter-rooted-reserve-source,physical-quarter-reserve-native-energy,physical-quarter-self-funded-native-branch,grass-real-diagonal-soil-root,mite-paid-young-plant-minimum-graze,physical-quarter-supported-density-roll,mite-paid-direct-root-reserve-graze,physical-quarter-paid-dormant-dry-head"
  terrain="$RUNNER_TEMP/original-terrain"
  case "$scene" in
   grass-450) old_seal=5a03d69334ebf96546e73f9af1ca4dbcad51f3a272fba4c3ed9d618d606e0fd0; terrain_sha=7abe1d3fb4799186012e0f4421f0b21a755d38584c6bcd3fabdfc2ece1bc2beb; old_id=17944390656;;
   wet-450) old_seal=feac9302db8c74deea39349d1e93db592b5d1e2f5e3e1f0fa515cdb474beb2ae; terrain_sha=67985d759e4f5137ebb16dea4ebdaf50769faf98e5a93c9f1c4d3c0227f6871a; old_id=17943289727;;
  esac
  test "$(sha256sum "$terrain/evidence.sha256"|cut -d' ' -f1)" = "$old_seal"
  (cd "$terrain" && sha256sum --strict -c evidence.sha256 >/dev/null)
  test "$(head -1 "$terrain/source")" = b2445406234e30c2e17b32be9238159689a229fe
  test "$(sha256sum "$terrain/opening.json"|cut -d' ' -f1)" = "$terrain_sha"
  printf 'priorGameTerrainRun=52029639011\npriorGameTerrainArtifact=%s\npriorSameJobSealSHA256=%s\nactualInputTerrainSHA256=%s\noldRawNotCopied=true\n' "$old_id" "$old_seal" "$terrain_sha" >"$P/actual-input-terrain-provenance.txt"
  export SAND_NATIVE_450_TERRAIN="$terrain/opening.json" SAND_NATIVE_450_SCENE="$scene" SAND_NATIVE_FIELD_OUT="$P/actual-field"
  snap "$P/before-actual-field.txt"
  /usr/bin/time -v -o "$P/actual-field.time" cargo test --release --locked --manifest-path crate/Cargo.toml --features "$feature" --lib actual_locked_450_paid100_grass_and_mite_original_lineage -- --ignored --nocapture --test-threads=1 >"$P/actual-field.log" 2>&1 || rc=$?
  printf 'actual-native-450-original-family-field-exit=%s\n' "$rc" >"$P/status.txt"
  snap "$P/after-actual-field.txt"
  if ((rc==0));then
   grep -q '1 passed; 0 failed' "$P/actual-field.log"
   test "$(git hash-object "$CAND/review-real100-family-current.py")" = 4288da7f1d6657164fb7174456f7ea106b2869e5
   test "$(git hash-object "$CAND/audit_self_funded_quarter_payments.py")" = 66c3501697699e0c515a71d30b5860840a03349c
   python3 "$CAND/review-real100-family-current.py" "$P/actual-field" >"$P/actual-450-self-funded-family-review.json" || rc=$?
   printf 'actual-450-original-family-review-exit=%s\n' "$rc" >>"$P/status.txt"
  fi
else
  feature="$feature,physical-quarter-paid-saturated-min-share,physical-quarter-reserve-branch-packet,physical-quarter-rooted-reserve-source,physical-quarter-reserve-native-energy,physical-quarter-self-funded-native-branch"
  ordinary_scene="${scene%-parity}"
  export SAND_NATIVE_FIELD_OPENING="$RUNNER_TEMP/opening"
  SAND_RESEARCH_WASM="$wasm" EXPECT_WASM_SHA=87c818e03d87c709eb87b3eeb3b474c7579de770cd76b3e88d8b4858f950744d SAND_NATIVE_OPENING_OUT="$SAND_NATIVE_FIELD_OPENING" node "$Q/export-opening.cjs" stock "$ordinary_scene" --native-opening >"$P/original-fresh-plan.json"
  expected="$(python3 -c 'import json,sys;print(json.load(open(sys.argv[1]))[sys.argv[2]]["documentSHA256"])' "$Q/actual-opening-fingerprints.json" "$ordinary_scene")"
  test "$(sha256sum "$SAND_NATIVE_FIELD_OPENING/opening.json"|cut -d' ' -f1)" = "$expected"
  cp "$SAND_NATIVE_FIELD_OPENING/opening.json" "$P/actual-opening.json"
  export SAND_FRESH_ARM=second SAND_NATIVE_FIELD_OUT="$P/actual-field"
  snap "$P/before-actual-field.txt"
  /usr/bin/time -v -o "$P/actual-field.time" cargo test --release --locked --manifest-path crate/Cargo.toml --features "$feature" --lib actual_locked_02_paid_quarter_observerless_physical_fields -- --ignored --nocapture --test-threads=1 >"$P/actual-field.log" 2>&1 || rc=$?
  printf 'actual-native-observerless-self-funded-field-exit=%s\n' "$rc" >"$P/status.txt"
  snap "$P/after-actual-field.txt"
  if ((rc==0));then
   grep -q '1 passed; 0 failed' "$P/actual-field.log"
   test "$(git hash-object "$CAND/review-observerless-current.py")" = d130890faa9b43881ee84b04096bd4948cfb88d9
   test "$(git hash-object "$CAND/audit_self_funded_quarter_payments.py")" = 66c3501697699e0c515a71d30b5860840a03349c
   python3 "$CAND/review-observerless-current.py" "$P/actual-field" >"$P/actual-self-funded-observerless-review.json" || rc=$?
   printf 'actual-native-observerless-self-funded-review-exit=%s\n' "$rc" >>"$P/status.txt"
  fi
fi
git diff HEAD --exit-code -- crate/Cargo.lock
exit "$rc"
