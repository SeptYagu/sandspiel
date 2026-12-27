#!/usr/bin/env bash
set -euo pipefail
lab=.next-proof/experiments/direct-organic-root-water-preserve-last-r391
src=487829c2306577b865e9ca0add3657da7ddad113
tree=d2a11a3681add01af0df8e35a6458ed5f7cf8156
mkdir -p proof
test "$GITHUB_REPOSITORY" = SeptYagu/sandspiel;test "$GITHUB_REF" = refs/heads/dot/test-visible-seed-own-water-r292
test "$(git rev-parse HEAD)" = "$src";test "$(git rev-parse 'HEAD^{tree}')" = "$tree";test "$(git -C .next-proof rev-parse HEAD)" = "$GITHUB_SHA";test -z "$(git diff --name-only)"
printf '%s\n' "$GITHUB_SHA" "$src" "$tree" >proof/source
(cd prior && sha256sum --strict --check evidence.sha256)
test "$(head -1 prior/source)" = 2afd34b652fba5cdd6a474a9c5e18b61174a5511
test "$(sed -n '2p' prior/source)" = "$src";test "$(sed -n '3p' prior/source)" = "$tree"
test "$(sha256sum prior/evidence.sha256|cut -d' ' -f1)" = c677cb25357446155f7fd35b7620858f66eb8706966ec31db45098a881d01286
test "$(sha256sum prior/Cargo.lock|cut -d' ' -f1)" = a70fee1f7582c1e1be6b099a11bc65d85bbaedac690da15b8034f067a23befdd
test "$(cat prior/binary.sha256)" = a1a9c59a76e3e6b15874feade694deaaaf4258ecb8351f2b467f90a2d8372b5c
test "$(sha256sum prior/sandtable-native|cut -d' ' -f1)" = "$(cat prior/binary.sha256)"
grep -Fq 'R383_REAL_PAID_ORGANIC_ROOT_WATER actualBelowSideAfterSoilAndLastUnit=64 frozenDryFullAboveSoilOnlyAndNoBedNeutral=96 noExtraMineralEnergyDecayIdentityRngChange=true' prior/native.log
cp prior/Cargo.lock crate/Cargo.lock;cp crate/Cargo.lock proof/Cargo.lock;rustc --version >proof/rustc.txt;cmp prior/rustc.txt proof/rustc.txt
cp prior/evidence.sha256 proof/original-r383b-evidence.sha256;cp prior/source proof/original-r383b-source
for f in lib.rs botany.rs fauna.rs lifetime.rs shared_bed.rs;do cp "prior/$f" "crate/src/$f";done
cp prior/quarter_bridge.rs crate/src/botany/quarter_bridge.rs
cp prior/r364_appetite_field.rs crate/src/lifetime/r364_appetite_field.rs
cp prior/seed_packet_payment.rs crate/src/botany/seed_packet_payment.rs
test "$(sha256sum crate/src/lifetime.rs|cut -d' ' -f1)" = e11c31c07ca2ce97bdf17b70dbec524b8c77c16a944a38e8e857adffbd59d477
test "$(sha256sum crate/src/shared_bed.rs|cut -d' ' -f1)" = 16f8b18c2e5c5065598ff9a06eb78e53de3a586bf3c38874f025c3eacbc25247
test "$(sha256sum crate/src/botany/quarter_bridge.rs|cut -d' ' -f1)" = cf640083b2129e97f8b5a032a8b825a5bbc2d5dc61a801081e80147a2ce9f837
test "$(sha256sum crate/src/botany/seed_packet_payment.rs|cut -d' ' -f1)" = 8219fc89f2ee5c23b5333a40533be7fb5cb0546ae7296d4d03d291af7c08c16b
test "$(sha256sum crate/src/lifetime/r364_appetite_field.rs|cut -d' ' -f1)" = 382a4485a36398f8c5d91b08bdd6bb2565b0b7fbf4bfe260a70d0899af4bb783
cp "$lab/botany.rs" crate/src/botany.rs
cp "$lab/quarter_bridge.rs" crate/src/botany/quarter_bridge.rs
cp "$lab/field.rs" crate/src/lifetime/r364_appetite_field.rs
python3 - <<'PY'
from pathlib import Path
import difflib
paths={'botany.rs':'botany.rs','quarter_bridge.rs':'botany/quarter_bridge.rs','r364_appetite_field.rs':'lifetime/r364_appetite_field.rs'}
rows=[]
for n,p in paths.items():
 old=Path('prior',n).read_text();new=Path('crate/src',p).read_text();assert old!=new
 rows.extend(difflib.unified_diff(old.splitlines(keepends=True),new.splitlines(keepends=True),fromfile='sealed-r383b/'+n,tofile='new-r391/'+n))
Path('proof/actual-preserve-last-wet-resource-only.diff').write_text(''.join(rows))
PY
for f in lib.rs lifetime.rs fauna.rs shared_bed.rs;do cmp "crate/src/$f" "prior/$f";done
cmp crate/src/botany/seed_packet_payment.rs prior/seed_packet_payment.rs
cp crate/src/lib.rs crate/src/botany.rs crate/src/fauna.rs crate/src/lifetime.rs crate/src/botany/quarter_bridge.rs crate/src/lifetime/r364_appetite_field.rs crate/src/botany/seed_packet_payment.rs crate/src/shared_bed.rs proof/
export CARGO_TARGET_DIR="$(mktemp -d "$RUNNER_TEMP/r391-native-XXXXXXXX")/target"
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
proof/sandtable-native botany::r391_actual_last_decay_water_and_original_paid_spare_only --exact --nocapture --test-threads=1 >proof/native.log 2>&1 || { tail -100 proof/native.log;exit 1; }
grep -Fq 'test result: ok. 1 passed; 0 failed' proof/native.log
grep -Fq 'R391_ACTUAL_LAST_DECAY_WATER protectedLast=32 exactOriginalOther=288 genuineSpareOrWetOrOutsideDecay=160 unchangedMineralEnergyOwnerRng=true' proof/native.log
cmp crate/Cargo.lock proof/Cargo.lock
