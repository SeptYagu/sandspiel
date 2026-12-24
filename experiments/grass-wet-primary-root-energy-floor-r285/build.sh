#!/usr/bin/env bash
set -euo pipefail
LAB=experiments/grass-wet-primary-root-energy-floor-r285
mkdir -p proof
python3 "$LAB/prepare.py"
rustc --version >proof/rustc.txt
test "$(cat proof/rustc.txt)" = 'rustc 1.100.1 (20ddd0171 2026-11-25)'
test "$(sha256sum "$LAB/Cargo.lock" | cut -d' ' -f1)" = d9da96469540b2ca4a8849c567ef226e497addfd6c091976cdddef195b525dff
cp "$LAB/Cargo.lock" crate/Cargo.lock
cp crate/Cargo.lock proof/Cargo.lock
test "$(sha256sum proof/Cargo.lock | cut -d' ' -f1)" = d9da96469540b2ca4a8849c567ef226e497addfd6c091976cdddef195b525dff
local_target="$(mktemp -d "$RUNNER_TEMP/r285-XXXXXXXX")"
export CARGO_TARGET_DIR="$local_target/target"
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
cp "$bin" proof/sandtable-native
sha256sum proof/sandtable-native | cut -d' ' -f1 >proof/binary.sha256
proof/sandtable-native lifetime::primary_root_r285::r285_genuine_primary_root_floor_and_blockers --exact --nocapture --test-threads=1 >proof/guard.log 2>&1 || { cat proof/guard.log;exit 1; }
grep -q 'test result: ok. 1 passed; 0 failed' proof/guard.log
test "$(sha256sum proof/sandtable-native | cut -d' ' -f1)" = "$(cat proof/binary.sha256)"

cmp "$LAB/Cargo.lock" crate/Cargo.lock
