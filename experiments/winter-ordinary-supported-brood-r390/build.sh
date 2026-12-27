#!/usr/bin/env bash
set -euo pipefail
lab=.r390-proof/experiments/winter-ordinary-supported-brood-r390
src=5548cfa0c9e2468d8f2d7223b7e242eab40bb03d
tree=a406be65fa053baa8ffe9f685da7236da2fa176c
mkdir -p proof
test "$GITHUB_REPOSITORY" = SeptYagu/sandspiel;test "$GITHUB_REF" = refs/heads/dot/test-visible-seed-own-water-r292
test "$(git rev-parse HEAD)" = "$src";test "$(git rev-parse 'HEAD^{tree}')" = "$tree";test "$(git -C .r390-proof rev-parse HEAD)" = "$GITHUB_SHA"
test -z "$(git diff --name-only)"
printf '%s\n' "$GITHUB_SHA" "$src" "$tree" >proof/source
(cd prior && sha256sum --strict --check evidence.sha256)
test "$(sha256sum prior/evidence.sha256|cut -d' ' -f1)" = 2c7288923d03cc115fec2e17973faf2ef040c048689cfb43ce764a9bbf43c362
test "$(head -1 prior/source)" = 2afd34b652fba5cdd6a474a9c5e18b61174a5511
test "$(sed -n '2p' prior/source)" = "$src";test "$(sed -n '3p' prior/source)" = "$tree"
test "$(cat prior/binary.sha256)" = e86c89d23cc7dc3dab95d8abf5a75d6b8eaa2b74e06a5cb5dc795aad2775a52e
test "$(sha256sum prior/sandtable-native|cut -d' ' -f1)" = "$(cat prior/binary.sha256)"
grep -Fq 'R388_ACTUAL_MILD_MITE_PAID_BROOD restingActualPaid=19 activeActualPaid=16 actualNeutral384=384 unchangedOriginalCostAndBirthIdentity=true' prior/native.log
test "$(git hash-object prior/fauna.rs)" = d335b250b5898a849612deb0cdd43d998529e218
test "$(git hash-object prior/quarter_bridge.rs)" = 010ab885f66dac4380c8d14e4738fdb301dc34da
test "$(git hash-object prior/shared_bed.rs)" = 4f599cdc9e6c6dd1e4593f034ba243a4177bb6f6
test "$(git hash-object prior/checkpoint.rs)" = 80cbaca7019b380d3813cbff00ecd5152f8d819d
cmp prior/botany.rs crate/src/botany.rs
cp prior/Cargo.lock crate/Cargo.lock;cp crate/Cargo.lock proof/Cargo.lock;rustc --version >proof/rustc.txt;cmp proof/rustc.txt prior/rustc.txt
cp prior/shared_bed.rs crate/src/shared_bed.rs
cp "$lab/fauna.rs" crate/src/fauna.rs;cp "$lab/quarter_bridge.rs" crate/src/botany/quarter_bridge.rs;cp "$lab/checkpoint.rs" crate/src/lifetime/checkpoint.rs
printf '%s\n' crate/src/botany/quarter_bridge.rs crate/src/fauna.rs crate/src/lifetime/checkpoint.rs crate/src/shared_bed.rs|diff - <(git diff --name-only|LC_ALL=C sort)
python3 - <<'PY'
from pathlib import Path
import difflib
rows=[]
for n,d in [('fauna.rs','fauna.rs'),('quarter_bridge.rs','botany/quarter_bridge.rs'),('checkpoint.rs','lifetime/checkpoint.rs')]:
 a=Path('prior',n).read_text();b=Path('crate/src',d).read_text();assert a!=b
 rows.extend(difflib.unified_diff(a.splitlines(keepends=True),b.splitlines(keepends=True),fromfile='sealed-r388/'+n,tofile='new-r390/'+n))
Path('proof/actual-ordinary-supported-paid-brood-overlay.diff').write_text(''.join(rows))
PY
cmp prior/shared_bed.rs crate/src/shared_bed.rs;cmp prior/botany.rs crate/src/botany.rs
cp prior/evidence.sha256 proof/original-r388-evidence.sha256
cp crate/src/botany.rs crate/src/fauna.rs crate/src/shared_bed.rs crate/src/botany/quarter_bridge.rs crate/src/lifetime/checkpoint.rs proof/
export CARGO_TARGET_DIR="$(mktemp -d "$RUNNER_TEMP/r390-native-XXXXXXXX")/target"
if ! cargo test --release --locked --manifest-path crate/Cargo.toml --lib --no-run --message-format=json >proof/build.messages.jsonl 2>proof/build.log;then
 python3 - <<'PY'
import json
for l in open('proof/build.messages.jsonl'):
 try:x=json.loads(l)
 except json.JSONDecodeError:continue
 if x.get('reason')=='compiler-message':print(x['message'].get('rendered')or x['message'].get('message'))
PY
 cat proof/build.log;exit 101
fi
bin="$(python3 - proof/build.messages.jsonl "$CARGO_TARGET_DIR" <<'PY'
import json,sys
from pathlib import Path
root=Path(sys.argv[2]).resolve();rows=[Path(x['executable']).resolve()for x in map(json.loads,open(sys.argv[1]))if x.get('reason')=='compiler-artifact'and x.get('executable')and x.get('target',{}).get('name')=='sandtable'and x.get('profile',{}).get('test')is True];assert len(rows)==1 and rows[0].is_file()and rows[0].is_relative_to(root);print(rows[0])
PY
)"
cp "$bin" proof/sandtable-native;sha256sum proof/sandtable-native|cut -d' ' -f1 >proof/binary.sha256
proof/sandtable-native fauna::r390_actual_mild_paid_brood_only_ordinary_support_fallback --exact --nocapture --test-threads=1 >proof/native.log 2>&1 || { tail -120 proof/native.log;exit 1; }
grep -Fq 'test result: ok. 1 passed; 0 failed' proof/native.log
grep -Eq 'R390_ACTUAL_ORDINARY_SUPPORT_FALLBACK restingPaid=[1-9][0-9]* activePaid=[1-9][0-9]* actualNeutral416=416 naturalShelterFirstSameCostAndIdentity=true' proof/native.log
cmp crate/Cargo.lock proof/Cargo.lock
