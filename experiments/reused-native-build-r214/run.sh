set -euo pipefail
lab=experiments/reused-native-build-r214
mode="${1:?scope}"
test "$mode" = reference || test "$mode" = batch
now(){ python3 -c 'import time; print(time.monotonic_ns())'; }
start="$(now)"
bash "$lab/setup.sh" native
base="$(mktemp -d "$RUNNER_TEMP/r214-$mode-XXXXXXXX")"
export CARGO_TARGET_DIR="$base/target"
test ! -e "$CARGO_TARGET_DIR"
test_filter=r211_stock_pond_first_two_days
guard_filter=water_flow_observation_counts_only_actual_commits
exact_test=lifetime::stock_pond_first_day_r211::r211_stock_pond_first_two_days
exact_guard=water_flow_observation::tests::water_flow_observation_counts_only_actual_commits
mkdir -p proof/cases
proc="$(nproc)"
mkdir -p "$base/cases"
prep(){
  local testcase="$1" arm="$2" id="$1-$2"
  local where="$base/cases/$id"
  local output="$PWD/proof/cases/$id"
  mkdir -p "$output"
  node "$lab/open.mjs" "$testcase" "$arm" "$where"
  cp "$where/open.json" "$output/opening.json"
}
run_case(){
  local id="$1-$2"
  export R211_CASE="$1" R211_ARM="$2" R211_OPEN="$base/cases/$id"
  export R211_RESULT="$PWD/proof/cases/$id/native.json"
  local output="$PWD/proof/cases/$id"
  if [ "$mode" = reference ];then
    cargo test --release --locked --manifest-path crate/Cargo.toml --lib "$test_filter" -- --ignored --nocapture --test-threads=1 2>&1 | tee "$output/native.log"
  else
    "$bin" "$exact_test" --exact --ignored --nocapture --test-threads=1 2>&1 | tee "$output/native.log"
  fi
  test -s "$R211_RESULT"
  grep -q "test result: ok. 1 passed; 0 failed" "$output/native.log"
}
if [ "$mode" = reference ];then
  case="${2:?reference case}"; arm="${3:?reference arm}"
  [[ "$case" == grass-a || "$case" == grass-b ]]
  [[ "$arm" == seeded || "$arm" == bare ]]
  prep "$case" "$arm"
  run_case "$case" "$arm"
  cargo test --release --locked --manifest-path crate/Cargo.toml --lib "$guard_filter" -- --nocapture --test-threads=1 2>&1 | tee proof/guard.log
  # Cargo prints the cold optimized build time in native.log; separate wall duration includes input/guard.
  compile_mode=cargo-matrix
else
  [[ "$proc" -ge 4 ]]
  for case in grass-a grass-b;do for arm in seeded bare;do prep "$case" "$arm"; done;done
  cargo test --release --locked --manifest-path crate/Cargo.toml --lib --no-run --message-format=json >"$base/messages.json" 2>proof/build.log
  bin="$(python3 - "$base/messages.json" "$CARGO_TARGET_DIR" <<'PY'
from pathlib import Path
import json,sys
path=Path(sys.argv[1]); target=Path(sys.argv[2]).resolve()
xs=[json.loads(line) for line in path.read_text().splitlines()]
executables=[Path(x['executable']).resolve() for x in xs if x.get('reason')=='compiler-artifact' and
     x.get('executable') and x.get('target',{}).get('name')=='sandtable' and x.get('profile',{}).get('test') is True]
assert len(executables)==1 and executables[0].is_file() and executables[0].is_relative_to(target)
print(executables[0])
PY
)"
  sha256sum "$bin" | cut -d' ' -f1 >proof/local-binary.sha256
  pids=()
  for case in grass-a grass-b;do
    for arm in seeded bare;do
      run_case "$case" "$arm" & pids+=("$!")
    done
  done
  bad=0
  for p in "${pids[@]}";do wait "$p" || bad=1; done
  test "$bad" = 0
  "$bin" "$exact_guard" --exact --nocapture --test-threads=1 2>&1 | tee proof/guard.log
  test "$(sha256sum "$bin" | cut -d' ' -f1)" = "$(cat proof/local-binary.sha256)"
  compile_mode=one-local-same-source-test-binary
fi
grep -q "test result: ok. 1 passed; 0 failed" proof/guard.log
end="$(now)"
python3 - "$start" "$end" "$mode" "$proc" "$compile_mode" <<'PY'
from pathlib import Path
import json,sys
start,end=map(int,sys.argv[1:3]); mode,proc,compiler=sys.argv[3:]
r=dict(elapsedNanoseconds=end-start,mode=mode,availableLogicalCPUs=int(proc),compileMode=compiler)
Path('proof/elapsed.json').write_text(json.dumps(r,sort_keys=True)+'\n')
PY
