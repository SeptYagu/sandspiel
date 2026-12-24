#!/usr/bin/env bash
set -euo pipefail
lab=experiments/grass-stuck-finite-crowd-water-r286b
parent=e691d9b8286973b7db7fabbdb0cdee76afe473a6
parent_tree=b99919368ef6c76b32862a53a4a6de8b0a165594
mkdir -p proof
test "$GITHUB_REPOSITORY" = SeptYagu/sandspiel
test "$GITHUB_REF" = refs/heads/dot/test-grass-stuck-finite-crowd-water-r286b
test "$(git rev-parse HEAD)" = "$GITHUB_SHA"
test "$(git rev-parse HEAD^)" = "$parent"
test "$(git rev-parse 'HEAD^^{tree}')" = "$parent_tree"
printf '%s
' .github/workflows/grass-stuck-finite-crowd-water-r286b.yml "$lab"/{PREREG.md,prepare-r286b.py,patch.py,guard.rs,audit.py,compare.py,build.sh,field.sh,Cargo.lock,historical-lock.json} | LC_ALL=C sort >proof/allow.txt
git diff --name-only HEAD^ HEAD | LC_ALL=C sort | diff - proof/allow.txt
printf '%s
' "$GITHUB_SHA" "$parent" >proof/source
printf '%s
' 61683be02216b2d00d6deaad335c28002828450e d33af0a7e50dec606d1493e4ac26137416930a62 73391e40d5e81cc8d340e2e8972d61aaa39b0ec1 >proof/historical-engine
mkdir -p ".engine/$lab"
cp "$lab/prepare-r286b.py" "$lab/patch.py" "$lab/guard.rs" ".engine/$lab/"
(cd .engine && python3 "$lab/prepare-r286b.py")
rustc --version >proof/rustc.txt
grep -Fx 'rustc 1.100.1 (20ddd0171 2026-11-25)' proof/rustc.txt
test "$(sha256sum "$lab/Cargo.lock" | cut -d' ' -f1)" = d9da96469540b2ca4a8849c567ef226e497addfd6c091976cdddef195b525dff
cp "$lab/Cargo.lock" .engine/crate/Cargo.lock
cp "$lab/Cargo.lock" proof/Cargo.lock
git -C .engine diff -- crate/src >proof/observed.diff
export CARGO_TARGET_DIR="$(mktemp -d "$RUNNER_TEMP/r286-XXXXXXXX")/target"
if ! cargo test --release --locked --manifest-path .engine/crate/Cargo.toml --lib --no-run --message-format=json >proof/build.messages.jsonl 2>proof/build.log;then
 python3 - <<'PY'
import json
for l in open('proof/build.messages.jsonl'):
 try:x=json.loads(l)
 except json.JSONDecodeError:continue
 if x.get('reason')=='compiler-message':print(x['message'].get('rendered')or x['message'].get('message'))
PY
 cat proof/build.log;exit 101
fi
bin="$(python3 - proof/build.messages.jsonl "$CARGO_TARGET_DIR" <<'PY'
import sys,json
from pathlib import Path
root=Path(sys.argv[2]).resolve();j=[json.loads(l)for l in open(sys.argv[1])];rows=[Path(x['executable']).resolve()for x in j if x.get('reason')=='compiler-artifact' and x.get('executable') and x.get('target',{}).get('name')=='sandtable' and x.get('profile',{}).get('test')is True];assert len(rows)==1 and rows[0].is_file()and rows[0].is_relative_to(root);print(rows[0])
PY
)"
cp "$bin" proof/sandtable-native
sha256sum proof/sandtable-native | cut -d' ' -f1 >proof/binary.sha256
g=lifetime::seed_grains_r70::guards
for t in r78_real_native_same_pass_compact_head r84_existing_physical_grain_only_preserves_live_lower_crown r92_rooted_small_then_whole_real_owner r94_real_rooted_side_extension_does_not_replace_siblings r243_real_dry_body_settlement_and_maternal_gates r251_only_a_real_singleton_uses_its_own_actual_water r252_shared_shadow_and_local_draw_have_exactly_different_physical_effects r86_one_paid_root_without_removing_other_native_grains r256_forced_crowd_has_no_free_transport_or_duplicate_germination r286_actual_soil_last_water_remains_with_real_paid_crowded_grain r286b_protect_sole_water_if_last_mineral_or_two_real_grains;do
 proof/sandtable-native "$g::$t" --exact --nocapture --test-threads=1 >"proof/$t.log" 2>&1 || { cat "proof/$t.log";exit 1; }
 grep -q 'test result: ok. 1 passed; 0 failed' "proof/$t.log"
done
for t in r106_true_root_grazing_recovery_guard r244_root_responds_to_real_appetite;do
 proof/sandtable-native "lifetime::rooted_graze_r106::$t" --exact --nocapture --test-threads=1 >"proof/$t.log" 2>&1 || { cat "proof/$t.log";exit 1; }
 grep -q 'test result: ok. 1 passed; 0 failed' "proof/$t.log"
done
test "$(sha256sum proof/sandtable-native | cut -d' ' -f1)" = "$(cat proof/binary.sha256)"
