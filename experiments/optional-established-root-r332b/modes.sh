#!/usr/bin/env bash
set -euo pipefail
lab=.r332b-proof/experiments/optional-established-root-r332
bash .r332b-proof/experiments/optional-established-root-r332b/source-check.sh
# Same exact source, both explicit feature modes independently compiled before test-only append.
for mode in control candidate;do
 features=();if [[ "$mode" = candidate ]];then features=(--features established-root-secondary-mineral);fi
 if [[ "$mode" = candidate ]];then wasm-pack build ./crate --target bundler --release --out-dir "$RUNNER_TEMP/actual-r332-$mode" -- "${features[@]}" >"proof/$mode-wasm-build.log" 2>&1;else wasm-pack build ./crate --target bundler --release --out-dir "$RUNNER_TEMP/actual-r332-$mode" >"proof/$mode-wasm-build.log" 2>&1;fi
 shopt -s nullglob;w=("$RUNNER_TEMP"/actual-r332-"$mode"/*_bg.wasm);test "${#w[@]}" = 1;cp "${w[0]}" "proof/$mode.wasm"
 cmp crate/Cargo.lock proof/Cargo.lock;test -z "$(git diff --name-only)"
 set +e
 cargo test --release --locked --manifest-path crate/Cargo.toml --lib "${features[@]}" -- --show-output --test-threads=1 >"proof/$mode-native-full.log" 2>&1
 code=$?
 set -e
 printf '%s\n' "$code" >"proof/$mode-native-full-exit.txt"
done
# Retain actual old mode tests; explicitly fill only truly missing native
# parity dimensions, as fixed historical default hash can be intentional ON.
for mode in control candidate;do
 features=();if [[ "$mode" = candidate ]];then features=(--features established-root-secondary-mineral);fi
 grep '^ENGINE_PARITY ' "proof/$mode-native-full.log" >"proof/$mode-original-parity.txt" || :
 MODE="$mode" python3 - <<'PYINNER'
import os,collections,json
from pathlib import Path
m=os.environ['MODE'];p=Path('proof');rows=(p/(m+'-original-parity.txt')).read_text().splitlines();c=collections.Counter(int(x.split()[1])for x in rows)
cases=[(93,79,0,512),(300,300,30,160),(450,450,12,160)];missing=[]
for w,h,day,steps in cases:
 assert c[w]in(0,steps//8),(m,w,c[w])
 if c[w]==0:missing.append((w,h,day,steps))
assert set(c)<=set(x[0]for x in cases)
(p/(m+'-actual-parity-missing.json')).write_text(json.dumps({'oldCounts':dict(c),'unrunSizes':missing},indent=2)+'\n')
if missing:
 rust='\n#[test]\nfn r332_exact_root_missing_parity(){\n'
 for w,h,d,n in missing:rust+=f'    assert_eq!(replay({w},{h},{d},{n},false,true,true).len(),{n//8});\n'
 rust+='}\n';Path('crate/src/replay.rs').open('a').write(rust)
PYINNER
 if ! git diff --quiet -- crate/src/replay.rs;then
  git diff -- crate/src/replay.rs >"proof/$mode-parity-test-only-append.diff"
  cargo test --release --locked --manifest-path crate/Cargo.toml --lib "${features[@]}" replay::r332_exact_root_missing_parity -- --exact --nocapture >"proof/$mode-native-missing.log" 2>&1 || { tail -100 "proof/$mode-native-missing.log";exit 1; }
  grep -Fq 'test result: ok. 1 passed; 0 failed' "proof/$mode-native-missing.log"
  grep '^ENGINE_PARITY ' "proof/$mode-native-missing.log" >"proof/$mode-supplemental-parity.txt";git restore crate/src/replay.rs
 else : >"proof/$mode-supplemental-parity.txt";fi
 MODE="$mode" python3 - <<'PYINNER'
from pathlib import Path
import os
m=os.environ['MODE'];p=Path('proof');a=(p/(m+'-original-parity.txt')).read_text().splitlines()+(p/(m+'-supplemental-parity.txt')).read_text().splitlines();r=[]
for w,n in [(93,64),(300,20),(450,20)]:
 b=[x for x in a if x.startswith(f'ENGINE_PARITY {w} ')];assert len(b)==n and [int(x.split()[2])for x in b]==list(range(8,n*8+1,8));r+=b
assert len(r)==len(a)==104;(p/(m+'-native-parity.txt')).write_text('\n'.join(r)+'\n')
PYINNER
 node .r332b-proof/experiments/optional-paid-fungal-r325/on-parity.cjs "proof/$mode.wasm" "proof/$mode-native-parity.txt" >"proof/$mode-actual-wasm-parity.json"
done
cat "$lab/native-engine-witness.rs" >>crate/src/botany.rs
git diff -- crate/src/botany.rs >proof/native-test-only-append.diff
for mode in control candidate;do
 features=();if [[ "$mode" = candidate ]];then features=(--features established-root-secondary-mineral);fi
 cargo test --release --locked --manifest-path crate/Cargo.toml --lib "${features[@]}" botany::r332_actual_established_secondary_mineral_direct_and_full_tick -- --exact --nocapture >"proof/$mode-native-engine.log" 2>&1 || { tail -100 "proof/$mode-native-engine.log";exit 1; }
 grep -Fq 'test result: ok. 1 passed; 0 failed' "proof/$mode-native-engine.log"
done
git restore crate/src/botany.rs
node "$lab/actual-wasm-boundaries.cjs" proof/control.wasm proof/candidate.wasm proof/control-native-engine.log proof/candidate-native-engine.log >proof/actual-wasm-boundaries.json
# Full mode native results stay exact, including any failures in the enabled
# control. No claim that a failed native gate succeeded. Compare actual names.
python3 - <<'PY'
import re,json
from pathlib import Path
p=Path('proof');d={}
for mode in ('control','candidate'):
 s=(p/(mode+'-native-full.log')).read_text();d[mode]={'actualExit':int((p/(mode+'-native-full-exit.txt')).read_text()),'actualPassing':sorted(re.findall(r'^test (\S+) \.\.\. ok$',s,re.M)),'actualFailing':sorted(re.findall(r'^test (\S+) \.\.\. FAILED$',s,re.M))}
(p/'mode-outcomes.json').write_text(json.dumps(d,indent=2,sort_keys=True)+'\n')
prior=set(x for x in re.findall(r'^test (\S+) \.\.\. ok$',Path('prior-source/native-ecology.log').read_text(),re.M));assert len(prior)==200
expected=prior
for mode,q in d.items():
 fails=q['actualFailing'];assert fails == [],q
 assert set(q['actualPassing'])==expected-set(fails),q
 assert (q['actualExit']==0)==(not fails)
 v=json.loads((p/(mode+'-actual-wasm-parity.json')).read_text());assert v['actualNativeWasmParity']==104 and v['actualRows']==(p/(mode+'-native-parity.txt')).read_text().splitlines()
 q['actualRealNativeWasmParity104']=True;q['actualOnlyLegacyFixedDefaultReplayFailureIfAny']=False
(p/'mode-outcomes.json').write_text(json.dumps(d,indent=2,sort_keys=True)+'\n')
PY
test -z "$(git diff --name-only)";cmp crate/Cargo.lock proof/Cargo.lock
# New control build of old exact source, same actual .108 lock and runner.
(
 cd .r332-old
 wasm-pack build ./crate --target bundler --release --out-dir "$RUNNER_TEMP/r332b-old-same-lock" >../proof/old-same-lock-wasm-build.log 2>&1
 cargo test --release --locked --manifest-path crate/Cargo.toml --lib -- --show-output --test-threads=1 >../proof/old-same-lock-native-full.log 2>&1
 cmp crate/Cargo.lock ../proof/Cargo.lock
 test -z "$(git diff --name-only)"
)
shopt -s nullglob
w=("$RUNNER_TEMP"/r332b-old-same-lock/*_bg.wasm);test "${#w[@]}" = 1;cp "${w[0]}" proof/old-same-lock.wasm
grep '^ENGINE_PARITY ' proof/old-same-lock-native-full.log >proof/old-same-lock-native-parity.txt
node .r332b-proof/experiments/optional-paid-fungal-r325/on-parity.cjs proof/old-same-lock.wasm proof/old-same-lock-native-parity.txt >proof/old-same-lock-actual-wasm-parity.json
python3 .r332b-proof/experiments/optional-established-root-r332b/lock-proof.py
