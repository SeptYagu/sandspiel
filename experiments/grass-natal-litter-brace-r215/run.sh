set -euo pipefail
lab=experiments/grass-natal-litter-brace-r215
bash "$lab/setup.sh" native
cargo generate-lockfile --manifest-path crate/Cargo.toml
cp crate/Cargo.lock proof/Cargo.lock
rustc --version >proof/rustc.txt
test "$(sha256sum proof/Cargo.lock | cut -d' ' -f1)" = d9da96469540b2ca4a8849c567ef226e497addfd6c091976cdddef195b525dff
test "$(cat proof/rustc.txt)" = 'rustc 1.100.1 (20ddd0171 2026-11-25)'
local_target="$(mktemp -d "$RUNNER_TEMP/r215-XXXXXXXX")"
export CARGO_TARGET_DIR="$local_target/target"
test ! -e "$CARGO_TARGET_DIR"
test "$(nproc)" -ge 4
cargo test --release --locked --manifest-path crate/Cargo.toml --lib --no-run --message-format=json >"$local_target/messages.json" 2>proof/build.log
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
export R162_RESULT="$PWD/proof/old-guard.json"
"$bin" lifetime::new_root_anchor_r162::r162_native_anchor_guard --exact --ignored --nocapture --test-threads=1 2>&1 | tee proof/old-guard.log
test -s "$R162_RESULT"
grep -q "test result: ok. 1 passed; 0 failed" proof/old-guard.log
export R162_RESULT="$PWD/proof/brace-guard.json"
"$bin" lifetime::new_root_anchor_r162::r215_actual_natal_brace_guard --exact --ignored --nocapture --test-threads=1 2>&1 | tee proof/brace-guard.log
test -s "$R162_RESULT"
grep -q "test result: ok. 1 passed; 0 failed" proof/brace-guard.log
prep(){
    local site="$1"
    node "$lab/open.mjs" "$site" "$local_target/$site"
}
run_one(){
    local site="$1" arm="$2"
    local output="$PWD/proof/worlds/$site/$arm"
    mkdir -p "$output"
    export R162_CASE="$site" R162_ARM="$arm" R162_OPEN="$local_target/$site" R162_RESULT="$output/native.json"
    cp "$R162_OPEN/open.json" "$output/opening.json"
    "$bin" lifetime::new_root_anchor_r162::r162_ordinary_anchor_fates --exact --ignored --nocapture --test-threads=1 2>&1 | tee "$output/native.log"
    test -s "$R162_RESULT"
    grep -q "test result: ok. 1 passed; 0 failed" "$output/native.log"
}
run_pair_of_sites(){
    local site arm z bad=0
    local pids=()
    for site in "$@"; do
        prep "$site"
        for arm in on off;do run_one "$site" "$arm" & pids+=("$!");done
    done
    for z in "${pids[@]}";do wait "$z" || bad=1;done
    test "$bad" = 0
}
run_pair_of_sites g300-s w300-u
run_pair_of_sites g450-a w450-w
test "$(sha256sum "$bin" | cut -d' ' -f1)" = "$(cat proof/local-binary.sha256)"
