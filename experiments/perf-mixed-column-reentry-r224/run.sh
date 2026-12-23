set -euo pipefail
lab=experiments/perf-mixed-column-reentry-r224
site="$1"
case "$site" in grass300|wet450|active300|active450|mixedcap300|mixedcap450|interrupted450|empty300|dense450) ;; *) exit 2;; esac
python3 "$lab/prepare.py"
cargo generate-lockfile --manifest-path crate/Cargo.toml
cp crate/Cargo.lock proof/Cargo.lock
rustc --version >proof/rustc.txt
test "$(sha256sum proof/Cargo.lock | cut -d' ' -f1)" = d9da96469540b2ca4a8849c567ef226e497addfd6c091976cdddef195b525dff
test "$(cat proof/rustc.txt)" = 'rustc 1.100.1 (20ddd0171 2026-11-25)'
local_target="$(mktemp -d "$RUNNER_TEMP/r224-XXXXXXXX")"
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
node experiments/perf-ground-groups-r151/layout.mjs "$local_target/layout" | tee proof/opening.log
cp "$local_target/layout/manifest.json" proof/layout.json
export R224_CASE="$site" R224_LAYOUT="$local_target/layout" R224_RESULT="$PWD/proof/native.json"
"$bin" r224_mixed_column_reentry::r224_resume_after_mixed_cap --exact --ignored --nocapture --test-threads=1 >proof/native.log 2>&1 || { cat proof/native.log; exit 1; }
grep -q 'test result: ok. 1 passed; 0 failed' proof/native.log
test -s proof/native.json
test "$(sha256sum "$bin" | cut -d' ' -f1)" = "$(cat proof/local-binary.sha256)"
(cd proof && find . -type f ! -name evidence.sha256 -print0 | LC_ALL=C sort -z | xargs -0r sha256sum >evidence.sha256)
