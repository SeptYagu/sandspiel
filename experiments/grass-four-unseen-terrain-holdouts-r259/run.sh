set -euo pipefail
lab=experiments/grass-four-unseen-terrain-holdouts-r259
site="$1";arm="$2"
case "$site:$arm" in lake-s:default|lake-s:holdout|grass-u:default|grass-u:holdout) ;; *) exit 2;; esac
python3 "$lab/prepare.py"
cargo generate-lockfile --manifest-path crate/Cargo.toml
cp crate/Cargo.lock proof/Cargo.lock
rustc --version >proof/rustc.txt
test "$(sha256sum proof/Cargo.lock | cut -d' ' -f1)" = d9da96469540b2ca4a8849c567ef226e497addfd6c091976cdddef195b525dff
test "$(cat proof/rustc.txt)" = 'rustc 1.100.1 (20ddd0171 2026-11-25)'
local_target="$(mktemp -d "$RUNNER_TEMP/r259-XXXXXXXX")"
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
for test in r78_real_native_same_pass_compact_head r84_existing_physical_grain_only_preserves_live_lower_crown r92_rooted_small_then_whole_real_owner r94_real_rooted_side_extension_does_not_replace_siblings r243_real_dry_body_settlement_and_maternal_gates r251_only_a_real_singleton_uses_its_own_actual_water r252_shared_shadow_and_local_draw_have_exactly_different_physical_effects r86_one_paid_root_without_removing_other_native_grains r256_forced_crowd_has_no_free_transport_or_duplicate_germination r258_seed_stream_advances_once_per_qualified_opportunity; do
  "$bin" "$g::$test" --exact --nocapture --test-threads=1 >"proof/$test.log" 2>&1 || { cat "proof/$test.log"; exit 1; }
  grep -q 'test result: ok. 1 passed; 0 failed' "proof/$test.log"
done
for test in r106_true_root_grazing_recovery_guard r244_root_responds_to_real_appetite;do
 "$bin" "lifetime::rooted_graze_r106::$test" --exact --nocapture --test-threads=1 >"proof/$test.log" 2>&1 || { cat "proof/$test.log";exit 1; }
 grep -q 'test result: ok. 1 passed; 0 failed' "proof/$test.log"
done
one(){
 local name="$1" op="$2" result="$3"
 case "$name" in
  stock) export R239_MODE=base R251_MODE=two R252_MODE=two R256_MODE=normal R258_MODE=global;;
  established) export R239_MODE=two R251_MODE=own R252_MODE=local R256_MODE=normal R258_MODE=global;;
  crowd) export R239_MODE=two R251_MODE=own R252_MODE=local R256_MODE=stuck R258_MODE=global;;
  private) export R239_MODE=two R251_MODE=own R252_MODE=local R256_MODE=stuck R258_MODE=local;;
  *) exit 2;;
 esac
 export R244_MODE=two R210_CASE="$site" R210_ARM="$arm" R210_OPEN="$op" R210_RESULT="$PWD/proof/$result.json"
 "$bin" lifetime::stock_hundred_planted_r210::r210_stock_hundred_painted_seeds --exact --ignored --nocapture --test-threads=1 >"proof/$result.log" 2>&1 || { cat "proof/$result.log"; exit 1; }
 grep -q 'test result: ok. 1 passed; 0 failed' "proof/$result.log";test -s "$R210_RESULT"
}
if [[ "$site:$arm" == grass-u:default ]];then
 node experiments/stock-hundred-planted-field-r210/open.mjs "$site" "$arm" "$local_target/anchor"
 (one stock "$local_target/anchor" anchored-stock)
fi
if ! node "$lab/open.mjs" "$site" "$arm" "$local_target/open";then [[ ! -f "$local_target/open/geometry-screen.json" ]] || cp "$local_target/open/geometry-screen.json" proof/geometry-screen.json;exit 2;fi
cp "$local_target/open/geometry-screen.json" proof/geometry-screen.json
cp "$local_target/open/open.json" proof/opening.json
pids=();for mode in stock established crowd private;do (one "$mode" "$local_target/open" "$mode") & pids+=("$!");done
rc=0;for pid in "${pids[@]}";do wait "$pid" || rc=1;done;test "$rc" = 0
test "$(sha256sum "$bin" | cut -d' ' -f1)" = "$(cat proof/local-binary.sha256)"
python3 "$lab/compare.py" "$site-$arm" .proof239 proof
(cd proof && find . -type f ! -name evidence.sha256 -print0 | LC_ALL=C sort -z | xargs -0r sha256sum >evidence.sha256)
