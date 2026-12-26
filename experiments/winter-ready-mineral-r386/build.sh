#!/usr/bin/env bash
set -euo pipefail
lab=.r386-proof/experiments/winter-ready-mineral-r386
src=5548cfa0c9e2468d8f2d7223b7e242eab40bb03d
tree=a406be65fa053baa8ffe9f685da7236da2fa176c
mkdir -p proof
test "$GITHUB_REPOSITORY" = SeptYagu/sandspiel;test "$GITHUB_REF" = refs/heads/dot/test-visible-seed-own-water-r292
test "$(git rev-parse HEAD)" = "$src";test "$(git rev-parse 'HEAD^{tree}')" = "$tree";test "$(git -C .r386-proof rev-parse HEAD)" = "$GITHUB_SHA"
test -z "$(git diff --name-only)"
printf '%s\n' "$GITHUB_SHA" "$src" "$tree" >proof/source
(cd prior && sha256sum --strict --check evidence.sha256)
test "$(sha256sum prior/evidence.sha256|cut -d' ' -f1)" = 7c46ca52cb86a4b770d2ea796c11c470932c3d0a3d80f931c95c893581da8e7e
test "$(head -1 prior/source)" = c2d006ec924a343523d65a486b6650b49e78e0ea
test "$(sed -n '2p' prior/source)" = "$src";test "$(sed -n '3p' prior/source)" = "$tree"
test "$(cat prior/binary.sha256)" = d27995a925209e98afc32f60d542323217c04dd529c9a5d5d2678c455f84f9f6
test "$(sha256sum prior/sandtable-native|cut -d' ' -f1)" = "$(cat prior/binary.sha256)"
grep -Fq 'R385_ACTUAL_READY_MITE_SEED_APPETITE visibleTrueSeedWait=16 trueParkedSeedWait=16 nonReadyOtherFoodOldProfileNeutral=160 genuineSeedMealPaymentAndIdentity=true' prior/native.log
test "$(git hash-object prior/fauna.rs)" = 56ac94cf6ba5423cfb5f576d6aa3d3329e085dad
test "$(git hash-object prior/quarter_bridge.rs)" = 3ebb4bc7fb0b669feef8a96387fb226581b4ce65
test "$(git hash-object prior/shared_bed.rs)" = 4f599cdc9e6c6dd1e4593f034ba243a4177bb6f6
test "$(git hash-object prior/checkpoint.rs)" = 5d11b6a563891f1aaf84a2ee76c896f53904b56a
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
 rows.extend(difflib.unified_diff(a.splitlines(keepends=True),b.splitlines(keepends=True),fromfile='sealed-r385/'+n,tofile='new-r386/'+n))
Path('proof/actual-spare-mineral-only-overlay.diff').write_text(''.join(rows))
PY
cmp prior/shared_bed.rs crate/src/shared_bed.rs;cmp prior/botany.rs crate/src/botany.rs
cp prior/evidence.sha256 proof/original-r385-evidence.sha256
cp crate/src/botany.rs crate/src/fauna.rs crate/src/shared_bed.rs crate/src/botany/quarter_bridge.rs crate/src/lifetime/checkpoint.rs proof/
export CARGO_TARGET_DIR="$(mktemp -d "$RUNNER_TEMP/r386-native-XXXXXXXX")/target"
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
proof/sandtable-native fauna::r386_actual_ready_mite_real_spare_mineral_seed_substitution --exact --nocapture --test-threads=1 >proof/native.log 2>&1 || { tail -120 proof/native.log;exit 1; }
grep -Fq 'test result: ok. 1 passed; 0 failed' proof/native.log
grep -Fq 'R386_ACTUAL_SPARE_MINERAL_SEED_PRIORITY visiblePaidOne=16 realParkedPaidOne=16 noSpareFrozenDeficitOtherFoodNeutral=144 twoConsumersOneSpareAndOriginalLastMineral=16 unchangedEnergyWaterDecayIdentity=true' proof/native.log
cmp crate/Cargo.lock proof/Cargo.lock
