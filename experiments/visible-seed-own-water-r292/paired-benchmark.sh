#!/usr/bin/env bash
# Read-only baseline/detached-candidate performance diagnosis; never modifies exact source under test.
set -euo pipefail
candidate=01f8c764a9173f761471e63532b999fafbbb6e50
baseline=e691d9b8286973b7db7fabbdb0cdee76afe473a6
proof="$PWD/proof-formal/paired"
mkdir -p "$proof"
test "$(git rev-parse HEAD)" = "$candidate"
test "$(git -C .baseline rev-parse HEAD)" = "$baseline"
test "$(git -C .baseline rev-parse 'HEAD^{tree}')" = b99919368ef6c76b32862a53a4a6de8b0a165594
test "$(git rev-parse 'HEAD^{tree}')" = faca855b665f7d79cede2525c017ca23e4cf1025
test "$(git hash-object crate/src/bench.rs)" = 512e51c1566ef548cffd278ab639324fe56af45f
cmp crate/src/bench.rs .baseline/crate/src/bench.rs
rustc --version | tee "$proof/rustc.txt"
lscpu > "$proof/runner-cpu.txt"
printf '%s\n' "$GITHUB_SHA" "$candidate" "$baseline" > "$proof/actual-source-checkouts"
cargo generate-lockfile --manifest-path crate/Cargo.toml 2>&1 | tee "$proof/lock.log"
cp crate/Cargo.lock .baseline/crate/Cargo.lock
cp crate/Cargo.lock "$proof/Cargo.lock"
# One exact temporary test-only log insertion after original measurement, before
# unchanged strict assertion. It is not used for the final unmodified candidate gate.
for mode in baseline candidate; do
 if [ "$mode" = baseline ]; then source=".baseline/crate"; else source=crate; fi
 tmp="$RUNNER_TEMP/r292e3-$mode"
 mkdir -p "$tmp"
 (cd "$source" && tar --exclude=./target -cf - .) | (cd "$tmp" && tar -xf -)
 test ! -d "$tmp/target"
 python3 - "$tmp/src/bench.rs" <<'PY'
from pathlib import Path
import sys
p=Path(sys.argv[1]);s=p.read_text()
a='        assert!(per_tick < 0.02, "an empty 300x300 tick took {:.1} ms", per_tick * 1000.0);'
assert s.count(a)==1
s=s.replace(a,'        println!("R292E3_EMPTY_TICK_NS {:.0}",per_tick*1e9);\n'+a)
p.write_text(s)
PY
 diff -u "$source/src/bench.rs" "$tmp/src/bench.rs" >"$proof/$mode-test-only.diff" || test "$?" = 1
 export CARGO_TARGET_DIR="$RUNNER_TEMP/r292e3-diag-$mode-target"
 cargo test --locked --manifest-path "$tmp/Cargo.toml" --lib --no-run --message-format=json >"$proof/$mode-build.jsonl" 2>"$proof/$mode-build.log"
 python3 - "$proof/$mode-build.jsonl" "$CARGO_TARGET_DIR" >"$proof/$mode-executable" <<'PY'
from pathlib import Path
import json,sys
root=Path(sys.argv[2]).resolve()
xs=[Path(x['executable']).resolve()for l in open(sys.argv[1]) if (x:=json.loads(l)).get('reason')=='compiler-artifact' and x.get('executable') and x.get('target',{}).get('name')=='sandtable' and x.get('profile',{}).get('test') is True]
assert len(xs)==1 and xs[0].is_relative_to(root) and xs[0].is_file()
print(xs[0])
PY
 sha256sum "$(cat "$proof/$mode-executable")"|cut -d' ' -f1 >"$proof/$mode-binary.sha256"
done
unset CARGO_TARGET_DIR
diff -u <(tail -n +3 "$proof/baseline-test-only.diff") <(tail -n +3 "$proof/candidate-test-only.diff")
# Counterbalanced sequential actual same runners. Every sample preserves the
# original assertion and its actual status, including misses; no best-of selection.
for m in baseline candidate candidate baseline baseline candidate candidate baseline; do
 i="$(find "$proof" -maxdepth 1 -name 'pair-*.log' |wc -l)"
 test "$(sha256sum "$(cat "$proof/$m-executable")"|cut -d' ' -f1)" = "$(cat "$proof/$m-binary.sha256")"
 if "$(cat "$proof/$m-executable")" bench::tests::perf_empty_world_tick_stays_cheap --exact --nocapture --test-threads=1 >"$proof/pair-$i-$m.log" 2>&1;then code=0;else code=$?;fi
 printf '%s %s %s\n' "$i" "$m" "$code" >>"$proof/pair-status.txt"
 grep -F 'R292E3_EMPTY_TICK_NS ' "$proof/pair-$i-$m.log"
done
# Baseline complete original debug suite, same runner and dependency lock, unchanged
# source, normal test concurrency. Record its real outcome, don't use it as a
# new unrelated hard gate for the candidate; exact candidate original formal
# debug suite remains independently mandatory in the following original step.
test "$(git hash-object .baseline/crate/src/bench.rs)" = 512e51c1566ef548cffd278ab639324fe56af45f
test "$(git hash-object crate/src/bench.rs)" = 512e51c1566ef548cffd278ab639324fe56af45f
if cargo test --manifest-path .baseline/crate/Cargo.toml --lib -- --show-output 2>&1 | tee "$proof/baseline-original-native-full.log";then code=0;else code=$?;fi
printf '%s\n' "$code" >"$proof/baseline-original-native-full.exit"
python3 - "$proof" <<'PY'
import json,re,statistics,sys
from pathlib import Path
P=Path(sys.argv[1]);rows=[]
for l in (P/'pair-status.txt').read_text().splitlines():
 i,m,c=l.split();s=(P/f'pair-{i}-{m}.log').read_text();x=re.findall(r'R292E3_EMPTY_TICK_NS (\d+)',s);assert len(x)==1;ns=int(x[0]);assert (int(c)==0)==(ns<20000000) or abs(ns-20000000)<=1
 rows.append({'order':int(i),'mode':m,'nsPerTick':ns,'original20msGuardPassed':int(c)==0})
assert [r['mode']for r in rows]==['baseline','candidate','candidate','baseline','baseline','candidate','candidate','baseline']
out={'scope':'actual diagnostic-only same original benchmark with timestamp print, no gate changes','samples':rows,'mediansNs':{m:statistics.median(r['nsPerTick']for r in rows if r['mode']==m)for m in ['baseline','candidate']},'baselineOriginalFullExit':int((P/'baseline-original-native-full.exit').read_text()),'candidateOriginalFullStillRequired':True}
(P/'paired-results.json').write_text(json.dumps(out,indent=2,sort_keys=True)+'\n')
print(json.dumps(out))
PY
