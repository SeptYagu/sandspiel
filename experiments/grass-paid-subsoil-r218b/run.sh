set -euo pipefail
lab=experiments/grass-paid-subsoil-r218b
site="$1"
case "$site" in spring-a|spring-b|spring-c) ;; *) exit 2;; esac
python3 "$lab/prepare.py"
cargo generate-lockfile --manifest-path crate/Cargo.toml
cp crate/Cargo.lock proof/Cargo.lock
rustc --version >proof/rustc.txt
test "$(sha256sum proof/Cargo.lock | cut -d' ' -f1)" = d9da96469540b2ca4a8849c567ef226e497addfd6c091976cdddef195b525dff
test "$(cat proof/rustc.txt)" = 'rustc 1.100.1 (20ddd0171 2026-11-25)'
local_target="$(mktemp -d "$RUNNER_TEMP/r219-XXXXXXXX")"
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
export R218_RESULT="$PWD/proof/physical.json"
"$bin" lifetime::grass_paid_subsoil_root_r218::r218_real_subsoil_tip_existing_shoot --exact --ignored --nocapture --test-threads=1 >proof/physical.log 2>&1
grep -q 'test result: ok. 1 passed; 0 failed' proof/physical.log
test -s proof/physical.json
for item in colonization::tests::five_arrivals_require_free_sites_and_conserve_material colonization::tests::arrivals_use_seeded_opportunities_and_do_not_replace_founders; do
  "$bin" "$item" --exact --nocapture --test-threads=1 2>&1 | tee "proof/guard-${item##*::}.log"
  grep -q 'test result: ok. 1 passed; 0 failed' "proof/guard-${item##*::}.log"
done
node experiments/map-fixed-seedless-spring-r219/open.mjs "$site" "$local_target/open"
pids=()
for mode in base paid;do
  (
    export R218B_MODE="$mode" R219_CASE="$site" R219_ARM=litter R219_OPEN="$local_target/open/litter"
    export R219_RESULT="$PWD/proof/$mode.json"
    "$bin" lifetime::map_fixed_seedless_spring_r219::r219_fixed_seedless_spring_heldout --exact --ignored --nocapture --test-threads=1 >"proof/$mode.log" 2>&1
    grep -q 'test result: ok. 1 passed; 0 failed' "proof/$mode.log"
    test -s "$R219_RESULT"
  ) & pids+=("$!")
done
rc=0;for pid in "${pids[@]}";do wait "$pid" || rc=1;done;test "$rc" = 0
test "$(sha256sum "$bin" | cut -d' ' -f1)" = "$(cat proof/local-binary.sha256)"
python3 "$lab/compare.py" "$site" .prior-proof proof
(cd proof && find . -type f ! -name evidence.sha256 -print0 | LC_ALL=C sort -z | xargs -0r sha256sum >evidence.sha256)
