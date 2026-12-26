#!/usr/bin/env bash
set -euo pipefail
lab=.next-proof/experiments/paid-proof-wet-one-r374
src=487829c2306577b865e9ca0add3657da7ddad113
tree=d2a11a3681add01af0df8e35a6458ed5f7cf8156
mkdir -p proof
test "$GITHUB_REPOSITORY" = SeptYagu/sandspiel;test "$GITHUB_REF" = refs/heads/dot/test-visible-seed-own-water-r292
test "$(git rev-parse HEAD)" = "$src";test "$(git rev-parse 'HEAD^{tree}')" = "$tree";test "$(git -C .next-proof rev-parse HEAD)" = "$GITHUB_SHA";test -z "$(git diff --name-only)"
printf '%s\n' "$GITHUB_SHA" "$src" "$tree" >proof/source
(cd prior && sha256sum --strict --check evidence.sha256)
test "$(head -1 prior/source)" = 4f4312a8cb0594fb2555ca1cac79525e1932c69f;test "$(sed -n '2p' prior/source)" = "$src";test "$(sed -n '3p' prior/source)" = "$tree"
test "$(sha256sum prior/evidence.sha256|cut -d' ' -f1)" = e16e21c7cca48bf389d5bdcfa071e87e26a16949aa5165043e96a9080c399b90
test "$(sha256sum prior/Cargo.lock|cut -d' ' -f1)" = a70fee1f7582c1e1be6b099a11bc65d85bbaedac690da15b8034f067a23befdd
test "$(cat prior/binary.sha256)" = 82543ec5048cfd2f867dc29da676f7f12192cb65c61e9632d0b9fef5f8a6cfa6
grep -Fq 'R373_BLOCKED_BRUSH actualNoopPreserved=32' prior/appetite-native.log
grep -Fq 'R373_ACTUAL_OPERATION_EDGE parityContexts=96 trueVertical=32 sameStampIndependentBrushCleared=32 sameSpeciesSameStampSwapCleared=32 noPhysicalOrRngChange=true' prior/appetite-native.log
grep -Fq 'R373_SHARED_PROJECTION actualProjectionPrimitivePairs=32 sameOwnerPreservedButProofConservativelyCleared=32' prior/appetite-native.log
test "$(grep -Fc 'test result: ok. 1 passed; 0 failed' prior/appetite-native.log)" = 2
cp prior/Cargo.lock crate/Cargo.lock;cp crate/Cargo.lock proof/Cargo.lock;rustc --version >proof/rustc.txt;cmp prior/rustc.txt proof/rustc.txt
cp prior/evidence.sha256 proof/original-r373c-evidence.sha256;cp prior/source proof/original-r373c-source
for f in lib.rs botany.rs fauna.rs lifetime.rs shared_bed.rs;do cp "prior/$f" "crate/src/$f";done
cp prior/quarter_bridge.rs crate/src/botany/quarter_bridge.rs
cp prior/r364_appetite_field.rs crate/src/lifetime/r364_appetite_field.rs
cp prior/seed_packet_payment.rs crate/src/botany/seed_packet_payment.rs
test "$(sha256sum crate/src/lifetime.rs|cut -d' ' -f1)" = cfc9f1223ffcd426d7ce9ae107121a44e5656b8abf034e457bb95f74690ace2e
test "$(sha256sum crate/src/shared_bed.rs|cut -d' ' -f1)" = bb04bb4c4fa9affe6dc36dee70d926205bed8e665012c8029de1c2d71bbddb1a
test "$(sha256sum crate/src/fauna.rs|cut -d' ' -f1)" = 4735dcf8ae86b1a9317059c18e8e9a5abcc98ec005ca999e4fb5daa50400b584
test "$(sha256sum crate/src/botany/seed_packet_payment.rs|cut -d' ' -f1)" = 1d2dfae4de5b5664832a8e9aaca2f196da7f97d0d402f768957703c1a1fb0615
test "$(sha256sum crate/src/botany/quarter_bridge.rs|cut -d' ' -f1)" = 11e4e45ceee3e2297f92409c8f67bf1525c5f60d0b0d34d32ec973fd68561d6d
test "$(sha256sum crate/src/lifetime/r364_appetite_field.rs|cut -d' ' -f1)" = d08731a1ac35cf16456b5ac7ad17b330b6a1a4b054fdadf4b969770b06e3fa59
cp "$lab/seed_packet_payment.rs" crate/src/botany/seed_packet_payment.rs
cp "$lab/quarter_bridge.rs" crate/src/botany/quarter_bridge.rs
cp "$lab/field.rs" crate/src/lifetime/r364_appetite_field.rs
python3 - <<'PY'
from pathlib import Path
import difflib
paths={'seed_packet_payment.rs':'botany/seed_packet_payment.rs','quarter_bridge.rs':'botany/quarter_bridge.rs','r364_appetite_field.rs':'lifetime/r364_appetite_field.rs'}
rows=[]
for n,p in paths.items():
 old=Path('prior',n).read_text();new=Path('crate/src',p).read_text();assert old!=new
 rows.extend(difflib.unified_diff(old.splitlines(keepends=True),new.splitlines(keepends=True),fromfile='sealed-r373c/'+n,tofile='new-r374/'+n))
Path('proof/actual-independent-factor-overlay.diff').write_text(''.join(rows))
PY
for f in lib.rs botany.rs fauna.rs lifetime.rs shared_bed.rs;do cmp "crate/src/$f" "prior/$f";done
cp crate/src/lib.rs crate/src/botany.rs crate/src/fauna.rs crate/src/lifetime.rs crate/src/botany/quarter_bridge.rs crate/src/lifetime/r364_appetite_field.rs crate/src/botany/seed_packet_payment.rs crate/src/shared_bed.rs proof/
export CARGO_TARGET_DIR="$(mktemp -d "$RUNNER_TEMP/r374-native-XXXXXXXX")/target"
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
proof/sandtable-native botany::seed_packet_payment::tests::r374_real_paid_upper_wet_one_allocation --exact --nocapture --test-threads=1 >proof/native.log 2>&1 || { tail -100 proof/native.log;exit 1; }
proof/sandtable-native botany::quarter_bridge::tests::r374_operation_proof_admits_real_paid_packet_or_true_coarse_fallback --exact --nocapture --test-threads=1 >>proof/native.log 2>&1 || { tail -100 proof/native.log;exit 1; }
proof/sandtable-native botany::quarter_bridge::tests::r374_actual_wet_upper_one_paid_root_and_meal --exact --nocapture --test-threads=1 >>proof/native.log 2>&1 || { tail -100 proof/native.log;exit 1; }
test "$(grep -Fc 'test result: ok. 1 passed; 0 failed' proof/native.log)" = 3
grep -Fq 'R374_WET_ONE neutral=620 paidMixedOne=92 denied=4944 total=5656' proof/native.log
grep -Fq 'R374_ACTUAL_PROOF_GATE paidMarked=32 unmarkedTrueDenied=32 independentSameStampDenied=32 actualCoarseFallback=64' proof/native.log
grep -Fq 'R374_ACTUAL_WET_ONE actualMixedPackets=32 paidRootEplus1=32 identicalActualMiteMeals=32 totalPairs=96' proof/native.log
cmp crate/Cargo.lock proof/Cargo.lock
