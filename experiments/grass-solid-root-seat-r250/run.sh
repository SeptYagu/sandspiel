set -euo pipefail
lab=experiments/grass-solid-root-seat-r250
site="$1";arm="$2"
case "$site:$arm" in lake-s:default|lake-s:holdout|grass-u:default|grass-u:holdout) ;; *) exit 2;; esac
python3 "$lab/prepare.py"
cargo generate-lockfile --manifest-path crate/Cargo.toml
cp crate/Cargo.lock proof/Cargo.lock
rustc --version >proof/rustc.txt
test "$(sha256sum proof/Cargo.lock | cut -d' ' -f1)" = d9da96469540b2ca4a8849c567ef226e497addfd6c091976cdddef195b525dff
test "$(cat proof/rustc.txt)" = 'rustc 1.100.1 (20ddd0171 2026-11-25)'
local_target="$(mktemp -d "$RUNNER_TEMP/r250-XXXXXXXX")"
export CARGO_TARGET_DIR="$local_target/target"
test ! -e "$CARGO_TARGET_DIR"
test "$(nproc)" -ge 4
cargo test --release --locked --manifest-path crate/Cargo.toml --lib --no-run --message-format=json >"$local_target/messages.json" 2>proof/build.log || {
  python3 - "$local_target/messages.json" <<'PYDIAG' | tee proof/compile-diagnostics.txt
import json,sys
for line in open(sys.argv[1]):
    r=json.loads(line)
    if r.get("reason")=="compiler-message" and r["message"]["level"]=="error":print(r["message"].get("rendered") or r["message"]["message"])
PYDIAG
  cat proof/build.log; exit 101
}
bin="$(python3 - "$local_target/messages.json" "$CARGO_TARGET_DIR" <<'PYBIN'
from pathlib import Path
import json,sys
path=Path(sys.argv[1]);target=Path(sys.argv[2]).resolve()
xs=[json.loads(line) for line in path.read_text().splitlines()]
bins=[Path(x['executable']).resolve() for x in xs if x.get('reason')=='compiler-artifact'
      and x.get('executable') and x.get('target',{}).get('name')=='sandtable'
      and x.get('profile',{}).get('test') is True]
assert len(bins)==1 and bins[0].is_file() and bins[0].is_relative_to(target)
print(bins[0])
PYBIN
)"
sha256sum "$bin" | cut -d' ' -f1 > proof/local-binary.sha256
g=lifetime::seed_grains_r70::guards
for test in r78_real_native_same_pass_compact_head r84_existing_physical_grain_only_preserves_live_lower_crown r92_rooted_small_then_whole_real_owner r94_real_rooted_side_extension_does_not_replace_siblings r243_real_dry_body_settlement_and_maternal_gates r246_wet_organic_requires_payment_and_preserves_decay r247_defer_only_on_live_settling_vacancy r248_actual_litter_motion_precedes_same_root_loss r249_only_spent_paid_singleton_seats_on_next_actual_substrate r250_real_spent_litter_moves_only_onto_solid_root_contact; do
  "$bin" "$g::$test" --exact --nocapture --test-threads=1 >"proof/$test.log" 2>&1 || { cat "proof/$test.log"; exit 1; }
  grep -q 'test result: ok. 1 passed; 0 failed' "proof/$test.log"
done
for test in r106_true_root_grazing_recovery_guard r244_root_responds_to_real_appetite;do
 "$bin" "lifetime::rooted_graze_r106::$test" --exact --nocapture --test-threads=1 >"proof/$test.log" 2>&1 || { cat "proof/$test.log";exit 1; }
 grep -q 'test result: ok. 1 passed; 0 failed' "proof/$test.log"
done
node experiments/stock-hundred-planted-field-r210/open.mjs "$site" "$arm" "$local_target/open"
cp "$local_target/open/open.json" proof/opening.json
pids=()
for mode in broad firm;do
  (
    export R239_MODE=two R244_MODE=two R246_MODE=litter R247_MODE=resting R249_MODE=seated R250_MODE="$mode"
    export R210_CASE="$site" R210_ARM="$arm" R210_OPEN="$local_target/open"
    export R210_RESULT="$PWD/proof/$mode.json"
    "$bin" lifetime::stock_hundred_planted_r210::r210_stock_hundred_painted_seeds --exact --ignored --nocapture --test-threads=1 >"proof/$mode.log" 2>&1 || { cat "proof/$mode.log"; exit 1; }
    grep -q 'test result: ok. 1 passed; 0 failed' "proof/$mode.log"
    test -s "$R210_RESULT"
  ) & pids+=("$!")
done
rc=0;for pid in "${pids[@]}";do wait "$pid" || rc=1;done;test "$rc" = 0
test "$(sha256sum "$bin" | cut -d' ' -f1)" = "$(cat proof/local-binary.sha256)"
python3 "$lab/compare.py" "$site-$arm" .proof249 proof
(cd proof && find . -type f ! -name evidence.sha256 -print0 | LC_ALL=C sort -z | xargs -0r sha256sum >evidence.sha256)
