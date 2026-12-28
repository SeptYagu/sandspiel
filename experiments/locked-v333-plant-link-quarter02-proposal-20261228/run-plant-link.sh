#!/usr/bin/env bash
# Research only. Existing formal source plus isolated fully hydrated paid-share ecology candidate; no publication.
set -euo pipefail
scene="${1:?fresh scene}"; case "$scene" in controls-off|controls-on|grass-300|wet-300):;;*) exit 2;; esac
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
test "$(git hash-object "$manifest")" = aae3b3bd0e2cf459e07495d5af18eb4742c805a1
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
    if ((rc==0));then grep -E 'ACTUAL_ROOTED_RESERVE_CONTROL .* paid=0 rooted_paid=0 ordinary=[1-9][0-9]* .*native_energy_paid=0 true_owner_and_material_closed=true' "$P/actual-reserve-branch-off.log";fi
   fi
   if ((rc==0)); then
    /usr/bin/time -v -o "$P/actual-prior-reserve-only.time" cargo test --release --locked --manifest-path crate/Cargo.toml --features "$feature,physical-quarter-paid-saturated-min-share,physical-quarter-reserve-branch-packet" --lib actual_reserve_branch_packets_preserve_native_seed_decision_and_maternal_tissue -- --nocapture --test-threads=1 >"$P/actual-prior-reserve-only.log" 2>&1 || rc=$?
    printf 'actual-prior-reserve-only-exit=%s\n' "$rc" >>"$P/status.txt"
    if ((rc==0));then grep -E 'ACTUAL_ROOTED_RESERVE_CONTROL .* paid=[1-9][0-9]* rooted_paid=0 ordinary=[1-9][0-9]* .*native_energy_paid=0 true_owner_and_material_closed=true' "$P/actual-prior-reserve-only.log";fi
   fi
   if ((rc==0)); then
    /usr/bin/time -v -o "$P/actual-prior-rooted-reserve.time" cargo test --release --locked --manifest-path crate/Cargo.toml --features "$feature,physical-quarter-paid-saturated-min-share,physical-quarter-reserve-branch-packet,physical-quarter-rooted-reserve-source" --lib actual_reserve_branch_packets_preserve_native_seed_decision_and_maternal_tissue -- --nocapture --test-threads=1 >"$P/actual-prior-rooted-reserve.log" 2>&1 || rc=$?
    printf 'actual-prior-rooted-reserve-exit=%s\n' "$rc" >>"$P/status.txt"
    if ((rc==0));then grep -E 'ACTUAL_ROOTED_RESERVE_CONTROL .* paid=[1-9][0-9]* rooted_paid=[1-9][0-9]* ordinary=[1-9][0-9]* .*native_energy_paid=0 true_owner_and_material_closed=true' "$P/actual-prior-rooted-reserve.log";fi
   fi
   if ((rc==0));then
    /usr/bin/time -v -o "$P/actual-ready-plant-appetite-off.time" cargo test --release --locked --manifest-path crate/Cargo.toml --features "$feature,physical-quarter-paid-saturated-min-share,physical-quarter-reserve-branch-packet,physical-quarter-rooted-reserve-source,physical-quarter-reserve-native-energy,physical-quarter-mite-paid-need" --lib actual_mite_ready_plant_appetite_preserves_native_other_food -- --nocapture --test-threads=1 >"$P/actual-ready-plant-appetite-off.log" 2>&1 || rc=$?
    printf 'actual-ready-plant-appetite-off-exit=%s\n' "$rc" >>"$P/status.txt"
    if ((rc==0));then grep -Fq 'ACTUAL_READY_PLANT_APPETITE pairs=320 preserved=0 original=320 true_resource_and_owner_closed=true' "$P/actual-ready-plant-appetite-off.log";grep -q '1 passed; 0 failed' "$P/actual-ready-plant-appetite-off.log";fi
   fi
  snap "$P/after-controls.txt"
elif [[ "$scene" == controls-on ]]; then
  feature="$feature,physical-quarter-paid-saturated-min-share,physical-quarter-reserve-branch-packet,physical-quarter-rooted-reserve-source,physical-quarter-reserve-native-energy,physical-quarter-mite-paid-need,physical-quarter-mite-ready-plant-appetite"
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
    if ((rc==0));then grep -E 'ACTUAL_ROOTED_RESERVE_CONTROL .* paid=[1-9][0-9]* rooted_paid=[1-9][0-9]* ordinary=[1-9][0-9]* .*native_energy_paid=[1-9][0-9]* true_owner_and_material_closed=true' "$P/actual-reserve-branch-on.log";fi
   fi
   if ((rc==0));then
    /usr/bin/time -v -o "$P/actual-quarter-mite-need-control.time" cargo test --release --locked --manifest-path crate/Cargo.toml --features "$feature" --lib actual_physical_quarter_mite_need_boundary_unchanged_payment -- --nocapture --test-threads=1 >"$P/actual-quarter-mite-need-control.log" 2>&1 || rc=$?
    printf 'actual-quarter-mite-need-control-exit=%s\n' "$rc" >>"$P/status.txt"
    if ((rc==0));then grep -Fq 'ACTUAL_QUARTER_PAID_NEED refused_already_e72_wet=128 actual_paid_other=256 unchanged_nutrient_and_material=true' "$P/actual-quarter-mite-need-control.log";grep -q '1 passed; 0 failed' "$P/actual-quarter-mite-need-control.log";fi
   fi
   if ((rc==0));then
    /usr/bin/time -v -o "$P/actual-ready-plant-appetite-on.time" cargo test --release --locked --manifest-path crate/Cargo.toml --features "$feature" --lib actual_mite_ready_plant_appetite_preserves_native_other_food -- --nocapture --test-threads=1 >"$P/actual-ready-plant-appetite-on.log" 2>&1 || rc=$?
    printf 'actual-ready-plant-appetite-on-exit=%s\n' "$rc" >>"$P/status.txt"
    if ((rc==0));then grep -Fq 'ACTUAL_READY_PLANT_APPETITE pairs=320 preserved=64 original=256 true_resource_and_owner_closed=true' "$P/actual-ready-plant-appetite-on.log";grep -q '1 passed; 0 failed' "$P/actual-ready-plant-appetite-on.log";fi
   fi
   if ((rc==0));then
    /usr/bin/time -v -o "$P/actual-new-non-test-check.time" cargo check --release --locked --manifest-path crate/Cargo.toml --features "$feature" --lib >"$P/actual-new-non-test-check.log" 2>&1 || rc=$?
    printf 'actual-new-non-test-check-exit=%s\n' "$rc" >>"$P/status.txt"
   fi
  snap "$P/after-controls.txt"
else
  feature="$feature,physical-quarter-paid-saturated-min-share,physical-quarter-reserve-branch-packet,physical-quarter-rooted-reserve-source,physical-quarter-reserve-native-energy,physical-quarter-mite-paid-need,physical-quarter-mite-ready-plant-appetite"
  export SAND_NATIVE_FIELD_OPENING="$RUNNER_TEMP/opening"
  SAND_RESEARCH_WASM="$wasm" EXPECT_WASM_SHA=87c818e03d87c709eb87b3eeb3b474c7579de770cd76b3e88d8b4858f950744d SAND_NATIVE_OPENING_OUT="$SAND_NATIVE_FIELD_OPENING" node "$Q/export-opening.cjs" stock "$scene" --native-opening >"$P/original-fresh-plan.json"
  expected="$(python3 -c 'import json,sys;print(json.load(open(sys.argv[1]))[sys.argv[2]]["documentSHA256"])' "$Q/actual-opening-fingerprints.json" "$scene")"
  test "$(sha256sum "$SAND_NATIVE_FIELD_OPENING/opening.json"|cut -d' ' -f1)" = "$expected"
  cp "$SAND_NATIVE_FIELD_OPENING/opening.json" "$P/actual-opening.json"
  export SAND_FRESH_ARM=second SAND_NATIVE_FIELD_OUT="$P/actual-field"
  snap "$P/before-actual-field.txt"
  /usr/bin/time -v -o "$P/actual-field.time" cargo test --release --locked --manifest-path crate/Cargo.toml --features "$feature" --lib actual_locked_02_independent_plant_links_paid_quarter_fields -- --ignored --nocapture --test-threads=1 >"$P/actual-field.log" 2>&1 || rc=$?
  printf 'actual-ready-producer-appetite-field-exit=%s\n' "$rc" >"$P/status.txt"
  snap "$P/after-actual-field.txt"
  if ((rc==0)); then
   grep -q '1 passed; 0 failed' "$P/actual-field.log"
   test "$(git hash-object "$CAND/review-rooted-reserve-current.py")" = 8b9e829cac7bd628b4446da4f4b208deb2ac378d
   python3 "$CAND/review-rooted-reserve-current.py" "$P/actual-field" >"$P/actual-ready-producer-appetite-review.json" || rc=$?
   printf 'actual-ready-producer-appetite-review-exit=%s\n' "$rc" >>"$P/status.txt"
  fi
fi
git diff HEAD --exit-code -- crate/Cargo.lock
exit "$rc"
