#!/usr/bin/env bash
set -euo pipefail
LAB=experiments/ordinary-root-provenance-r276
mkdir -p proof
(cd old-structure && sha256sum --strict --check evidence.sha256)
test "$(sed -n '1p' old-structure/source)" = 85c92bba3a6373ce297ad3c9f929e67a9bceb1c3
test "$(sed -n '2p' old-structure/source)" = b8aa15a7b5a40d67770dd7a12ae2c9c56e985974
node .prior274/experiments/map-fertile-hydration-r274/prepare.mjs materialize "$CASE" old-structure/openings.json "$RUNNER_TEMP/root-input" >proof/setup.log
python3 "$LAB/prepare.py"
rustc --version >proof/rustc.txt
test "$(cat proof/rustc.txt)" = 'rustc 1.100.1 (20ddd0171 2026-11-25)'
cargo generate-lockfile --manifest-path crate/Cargo.toml
cp crate/Cargo.lock proof/Cargo.lock
test "$(sha256sum proof/Cargo.lock | cut -d' ' -f1)" = d9da96469540b2ca4a8849c567ef226e497addfd6c091976cdddef195b525dff
local_target="$(mktemp -d "$RUNNER_TEMP/r276-XXXXXXXX")"
export CARGO_TARGET_DIR="$local_target/target"
cargo test --release --locked --manifest-path crate/Cargo.toml --lib --no-run --message-format=json >"$local_target/messages.json" 2>proof/build.log || { cat proof/build.log;exit 101; }
bin="$(python3 - "$local_target/messages.json" "$CARGO_TARGET_DIR" <<'PY'
from pathlib import Path
import json,sys
root=Path(sys.argv[2]).resolve();ls=[json.loads(l)for l in Path(sys.argv[1]).read_text().splitlines()];bins=[Path(x['executable']).resolve()for x in ls if x.get('reason')=='compiler-artifact' and x.get('executable') and x.get('target',{}).get('name')=='sandtable' and x.get('profile',{}).get('test') is True];assert len(bins)==1 and bins[0].is_file() and bins[0].is_relative_to(root);print(bins[0])
PY
)"
sha256sum "$bin" | cut -d' ' -f1 >proof/binary.sha256
if [ "$CASE" = '300-s1' ];then
 "$bin" lifetime::root_origin_r276::r276_actual_substrate_and_basal_tissue_loss_provenance --exact --nocapture --test-threads=1 >proof/guard.log 2>&1 || { cat proof/guard.log;exit 1; }
 grep -q 'test result: ok. 1 passed; 0 failed' proof/guard.log
fi
one(){
 local arm="$1";export MEADOW_NATIVE_INPUT="$RUNNER_TEMP/root-input/$arm"
 "$bin" lifetime::wet_bank_meadow_0123::wet_bank_meadow_0123_lineages --exact --ignored --nocapture --test-threads=1 >"proof/$arm.raw.log" 2>&1 || { tail -100 "proof/$arm.raw.log";return 1; }
 grep -q 'test result: ok. 1 passed; 0 failed' "proof/$arm.raw.log"
 sed -E 's/^test lifetime::wet_bank_meadow_0123::wet_bank_meadow_0123_lineages \.\.\. (WET_BANK_NATIVE_)/\1/' "proof/$arm.raw.log" >"proof/$arm.log"
 test "$(grep -c '^WET_BANK_NATIVE_DAY ' "proof/$arm.log")" -eq 13
 test "$(grep -c '^WET_BANK_SUPPORT_TRACE ' "proof/$arm.log")" -eq 1
 test "$(grep -c '^WET_BANK_NATIVE_CLOSED ' "proof/$arm.log")" -eq 1
}
(one near)& a=$!;(one nearwet)& b=$!;rc=0;wait "$a" || rc=1;wait "$b" || rc=1;test "$rc" = 0
test "$(sha256sum "$bin" | cut -d' ' -f1)" = "$(cat proof/binary.sha256)"
