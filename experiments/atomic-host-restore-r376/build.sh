#!/usr/bin/env bash
set -euo pipefail
lab=.next-proof/experiments/atomic-host-restore-r376
src=487829c2306577b865e9ca0add3657da7ddad113
tree=d2a11a3681add01af0df8e35a6458ed5f7cf8156
mkdir -p proof
test "$GITHUB_REPOSITORY" = SeptYagu/sandspiel;test "$GITHUB_REF" = refs/heads/dot/test-visible-seed-own-water-r292
test "$(git rev-parse HEAD)" = "$src";test "$(git rev-parse 'HEAD^{tree}')" = "$tree";test "$(git -C .next-proof rev-parse HEAD)" = "$GITHUB_SHA";test -z "$(git diff --name-only)"
printf '%s\n' "$GITHUB_SHA" "$src" "$tree" >proof/source
(cd prior && sha256sum --strict --check evidence.sha256)
test "$(head -1 prior/source)" = 74d4cece744225589babe5d3b1eca1f10e82229d
test "$(sed -n '2p' prior/source)" = "$src";test "$(sed -n '3p' prior/source)" = "$tree"
test "$(sha256sum prior/evidence.sha256|cut -d' ' -f1)" = 09e590f0a600affc6f071c9398ac60020a2c4cdb8154d5cfcc347a199651c18d
test "$(sha256sum prior/Cargo.lock|cut -d' ' -f1)" = a70fee1f7582c1e1be6b099a11bc65d85bbaedac690da15b8034f067a23befdd
test "$(cat prior/binary.sha256)" = a5543c59c734cfc86e6d4a3ad51bd41c9e65fe7921d94025c20f9bac5ba76f82
grep -Fxq 'proof=pass' prior/native-status.txt;grep -Fxq 'wet=pass' prior/native-status.txt
grep -Fq 'R374_ACTUAL_PROOF_GATE paidMarked=32 unmarkedTrueDenied=32 independentSameStampDenied=32 actualCoarseFallback=64 actualUnknownAgeYoungNoSeed=32' prior/proof-native.log
cp prior/Cargo.lock crate/Cargo.lock;cp crate/Cargo.lock proof/Cargo.lock;rustc --version >proof/rustc.txt;cmp prior/rustc.txt proof/rustc.txt
cp prior/evidence.sha256 proof/original-r374b-evidence.sha256;cp prior/source proof/original-r374b-source
for f in lib.rs botany.rs fauna.rs lifetime.rs shared_bed.rs;do cp "prior/$f" "crate/src/$f";done
cp prior/quarter_bridge.rs crate/src/botany/quarter_bridge.rs
cp prior/r364_appetite_field.rs crate/src/lifetime/r364_appetite_field.rs
cp prior/seed_packet_payment.rs crate/src/botany/seed_packet_payment.rs
test "$(sha256sum crate/src/lifetime.rs|cut -d' ' -f1)" = cfc9f1223ffcd426d7ce9ae107121a44e5656b8abf034e457bb95f74690ace2e
test "$(sha256sum crate/src/shared_bed.rs|cut -d' ' -f1)" = bb04bb4c4fa9affe6dc36dee70d926205bed8e665012c8029de1c2d71bbddb1a
test "$(sha256sum crate/src/botany/quarter_bridge.rs|cut -d' ' -f1)" = 2fa4c33d414f5d9b081d831d9823c08fbfac9f93290932df3e93dd1b745ce796
test "$(sha256sum crate/src/botany/seed_packet_payment.rs|cut -d' ' -f1)" = 8219fc89f2ee5c23b5333a40533be7fb5cb0546ae7296d4d03d291af7c08c16b
test "$(sha256sum crate/src/lifetime/r364_appetite_field.rs|cut -d' ' -f1)" = de563af536dac8db96b6f0ec45aba80c708f17145aa1f20ebfaee3370321b4ea
cp "$lab/lifetime.rs" crate/src/lifetime.rs
cp "$lab/shared_bed.rs" crate/src/shared_bed.rs
cp "$lab/quarter_bridge.rs" crate/src/botany/quarter_bridge.rs
cp "$lab/field.rs" crate/src/lifetime/r364_appetite_field.rs
python3 - <<'PY'
from pathlib import Path
import difflib
paths={'lifetime.rs':'lifetime.rs','shared_bed.rs':'shared_bed.rs','quarter_bridge.rs':'botany/quarter_bridge.rs','r364_appetite_field.rs':'lifetime/r364_appetite_field.rs'}
rows=[]
for n,p in paths.items():
 old=Path('prior',n).read_text();new=Path('crate/src',p).read_text();assert old!=new
 rows.extend(difflib.unified_diff(old.splitlines(keepends=True),new.splitlines(keepends=True),fromfile='sealed-r374b/'+n,tofile='new-r376/'+n))
Path('proof/actual-atomic-host-only-overlay.diff').write_text(''.join(rows))
PY
for f in lib.rs botany.rs fauna.rs;do cmp "crate/src/$f" "prior/$f";done
cmp crate/src/botany/seed_packet_payment.rs prior/seed_packet_payment.rs
cp crate/src/lib.rs crate/src/botany.rs crate/src/fauna.rs crate/src/lifetime.rs crate/src/botany/quarter_bridge.rs crate/src/lifetime/r364_appetite_field.rs crate/src/botany/seed_packet_payment.rs crate/src/shared_bed.rs proof/
export CARGO_TARGET_DIR="$(mktemp -d "$RUNNER_TEMP/r376-native-XXXXXXXX")/target"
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
proof/sandtable-native shared_bed::r376_actual_atomic_host_roundtrips_and_true_neighbor_replacement --exact --nocapture --test-threads=1 >proof/native.log 2>&1 || { tail -100 proof/native.log;exit 1; }
grep -Fq 'test result: ok. 1 passed; 0 failed' proof/native.log
grep -Fq 'R376_ACTUAL_ATOMIC_HOST parkedMiteConsumption=32 actualHazardProjection=32 actualDetachmentProjection=32 trueNeighborReplacementRejected=32 identicalPhysicalIdentityAndRng=true' proof/native.log
cmp crate/Cargo.lock proof/Cargo.lock
