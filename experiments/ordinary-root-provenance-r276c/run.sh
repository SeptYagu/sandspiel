#!/usr/bin/env bash
set -euo pipefail
LAB=experiments/ordinary-root-provenance-r276c
export CASE=all
mkdir -p proof/cases
(cd old-structure && sha256sum --strict --check evidence.sha256)
test "$(sed -n '1p' old-structure/source)" = 85c92bba3a6373ce297ad3c9f929e67a9bceb1c3
test "$(sed -n '2p' old-structure/source)" = b8aa15a7b5a40d67770dd7a12ae2c9c56e985974
python3 "$LAB/prepare.py"
rustc --version >proof/rustc.txt
test "$(cat proof/rustc.txt)" = 'rustc 1.100.1 (20ddd0171 2026-11-25)'
cargo generate-lockfile --manifest-path crate/Cargo.toml
cp crate/Cargo.lock proof/Cargo.lock
test "$(sha256sum proof/Cargo.lock | cut -d' ' -f1)" = d9da96469540b2ca4a8849c567ef226e497addfd6c091976cdddef195b525dff
local_target="$(mktemp -d "$RUNNER_TEMP/r276c-XXXXXXXX")"
export CARGO_TARGET_DIR="$local_target/target"
# Source unchanged; capture complete machine and human diagnostics on both success/failure.
if ! cargo test --release --locked --manifest-path crate/Cargo.toml --lib --no-run --message-format=json >proof/build.messages.jsonl 2>proof/build.log;then
 python3 - <<'PY' | tee proof/compiler-diagnostics.txt
from pathlib import Path
import json
for l in Path('proof/build.messages.jsonl').read_text().splitlines():
 try:r=json.loads(l)
 except json.JSONDecodeError:continue
 if r.get('reason')=='compiler-message':
  m=r['message'];print(m.get('rendered')or m.get('message'))
PY
 cat proof/build.log
 exit 101
fi
bin="$(python3 - proof/build.messages.jsonl "$CARGO_TARGET_DIR" <<'PY'
from pathlib import Path
import json,sys
root=Path(sys.argv[2]).resolve();ls=[json.loads(l)for l in Path(sys.argv[1]).read_text().splitlines()];bins=[Path(x['executable']).resolve()for x in ls if x.get('reason')=='compiler-artifact' and x.get('executable') and x.get('target',{}).get('name')=='sandtable' and x.get('profile',{}).get('test') is True];assert len(bins)==1 and bins[0].is_file() and bins[0].is_relative_to(root);print(bins[0])
PY
)"
sha256sum "$bin" | cut -d' ' -f1 >proof/binary.sha256
"$bin" lifetime::root_origin_r276::r276_actual_substrate_and_basal_tissue_loss_provenance --exact --nocapture --test-threads=1 >proof/guard.log 2>&1 || { cat proof/guard.log;exit 1; }
grep -q 'test result: ok. 1 passed; 0 failed' proof/guard.log
for c in 300-s1 300-s2 450-s1 450-s2;do
 mkdir -p "proof/cases/$c";node .prior274/experiments/map-fertile-hydration-r274/prepare.mjs materialize "$c" old-structure/openings.json "$RUNNER_TEMP/root-input/$c" >"proof/cases/$c/setup.log"
done
one(){
 local c="$1" arm="$2" d="proof/cases/$1";export MEADOW_NATIVE_INPUT="$RUNNER_TEMP/root-input/$c/$arm"
 "$bin" lifetime::wet_bank_meadow_0123::wet_bank_meadow_0123_lineages --exact --ignored --nocapture --test-threads=1 >"$d/$arm.raw.log" 2>&1 || { tail -100 "$d/$arm.raw.log";return 1; }
 grep -q 'test result: ok. 1 passed; 0 failed' "$d/$arm.raw.log"
 sed -E 's/^test lifetime::wet_bank_meadow_0123::wet_bank_meadow_0123_lineages \.\.\. (WET_BANK_NATIVE_)/\1/' "$d/$arm.raw.log" >"$d/$arm.log"
 test "$(grep -c '^WET_BANK_NATIVE_DAY ' "$d/$arm.log")" -eq 13
 test "$(grep -c '^WET_BANK_SUPPORT_TRACE ' "$d/$arm.log")" -eq 1
 test "$(grep -c '^WET_BANK_NATIVE_CLOSED ' "$d/$arm.log")" -eq 1
}
for q in 300 450;do
 pids=();for c in "$q-s1" "$q-s2";do for a in near nearwet;do (one "$c" "$a")& pids+=("$!");done;done
 rc=0;for pid in "${pids[@]}";do wait "$pid" || rc=1;done;test "$rc" = 0
done
test "$(sha256sum "$bin" | cut -d' ' -f1)" = "$(cat proof/binary.sha256)"
