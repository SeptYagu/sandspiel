#!/usr/bin/env bash
set -euo pipefail
lab=.next-proof/experiments/direct-vertical-proof-r373
src=487829c2306577b865e9ca0add3657da7ddad113
tree=d2a11a3681add01af0df8e35a6458ed5f7cf8156
mkdir -p proof
test "$GITHUB_REPOSITORY" = SeptYagu/sandspiel;test "$GITHUB_REF" = refs/heads/dot/test-visible-seed-own-water-r292
test "$(git rev-parse HEAD)" = "$src";test "$(git rev-parse 'HEAD^{tree}')" = "$tree";test "$(git -C .next-proof rev-parse HEAD)" = "$GITHUB_SHA";test -z "$(git diff --name-only)"
printf '%s\n' "$GITHUB_SHA" "$src" "$tree" >proof/source
(cd prior && sha256sum --strict --check evidence.sha256)
test "$(head -1 prior/source)" = 309c88902ec303aebc068f2d0d710721f0ad613c
test "$(sed -n '2p' prior/source)" = "$src";test "$(sed -n '3p' prior/source)" = "$tree"
test "$(sha256sum prior/evidence.sha256|cut -d' ' -f1)" = a902c79da6e40a2ab9f263b10914c051edb509227ae1ec86da6c75f3dd2f4521
test "$(sha256sum prior/Cargo.lock|cut -d' ' -f1)" = a70fee1f7582c1e1be6b099a11bc65d85bbaedac690da15b8034f067a23befdd
grep -Fq 'test result: ok. 1 passed; 0 failed' prior/appetite-native.log
grep -Fq 'R372_REAL_UPPER_PAID_ALLOCATION neutral=232 paidUpper=480 denied=4944 total=5656' prior/appetite-native.log
grep -Fq 'R372_PAIRED_PAID_UPPER packets=64 actualUpperRootHigherThanEven=32 actualLowerRootLowerThanEvenButLegacy19=32 identicalActualMiteMeals=64 sameRngWaterMineral=true' prior/appetite-native.log
cp prior/Cargo.lock crate/Cargo.lock;cp crate/Cargo.lock proof/Cargo.lock;rustc --version >proof/rustc.txt;cmp prior/rustc.txt proof/rustc.txt
cp prior/evidence.sha256 proof/original-r372-evidence.sha256
cp prior/source proof/original-r372-source
for f in lib.rs botany.rs fauna.rs lifetime.rs;do cp "prior/$f" "crate/src/$f";done
cp prior/quarter_bridge.rs crate/src/botany/quarter_bridge.rs
cp prior/r364_appetite_field.rs crate/src/lifetime/r364_appetite_field.rs
# Actual prior native source is individually pinned. Only the explicit three
# research-only overlay files change; prior real baseline fields not rerun.
test "$(sha256sum crate/src/fauna.rs|cut -d' ' -f1)" = 4735dcf8ae86b1a9317059c18e8e9a5abcc98ec005ca999e4fb5daa50400b584
test "$(sha256sum crate/src/botany/quarter_bridge.rs|cut -d' ' -f1)" = 0651c2e803ae8070238e73b3ae5f770b4fa8f789d237ce2422ef89e53ffeb2cb
test "$(sha256sum crate/src/lifetime/r364_appetite_field.rs|cut -d' ' -f1)" = 5812d6557183a32e511e9af3784e1fb8f3c4ce59f0514ff8a2080255c3a48409
cp prior/seed_packet_payment.rs crate/src/botany/seed_packet_payment.rs
test "$(sha256sum crate/src/botany/seed_packet_payment.rs|cut -d' ' -f1)" = 1d2dfae4de5b5664832a8e9aaca2f196da7f97d0d402f768957703c1a1fb0615
test "$(sha256sum crate/src/lifetime.rs|cut -d' ' -f1)" = 0423b2bd3690d3730eff78fb455028026046b67abc7583fa5559797e88bcb074
test "$(git hash-object crate/src/shared_bed.rs)" = 42a6e3e1c1093708a7b7bac5e0a485023cbd2f82
test "$(git hash-object js/worldgen-recipe.mjs)" = 6579ef97859cfea9dda90427dac5c87f5ec62a75
cp crate/src/shared_bed.rs proof/original-physical-shared-bed.rs
cp "$lab/lifetime.rs" crate/src/lifetime.rs
cp "$lab/quarter_bridge.rs" crate/src/botany/quarter_bridge.rs
cp "$lab/shared_bed.rs" crate/src/shared_bed.rs
cp "$lab/field.rs" crate/src/lifetime/r364_appetite_field.rs
python3 - <<'PY'
from pathlib import Path
import difflib
paths={'lifetime.rs':'lifetime.rs','quarter_bridge.rs':'botany/quarter_bridge.rs','r364_appetite_field.rs':'lifetime/r364_appetite_field.rs'}
rows=[]
for n,p in paths.items():
 old=Path('prior',n).read_text();new=Path('crate/src',p).read_text();assert old!=new
 rows.extend(difflib.unified_diff(old.splitlines(keepends=True),new.splitlines(keepends=True),fromfile='sealed-r372/'+n,tofile='new-r373/'+n))
old=Path('proof/original-physical-shared-bed.rs').read_text();new=Path('crate/src/shared_bed.rs').read_text();assert old!=new
rows.extend(difflib.unified_diff(old.splitlines(keepends=True),new.splitlines(keepends=True),fromfile='sealed-source/shared_bed.rs',tofile='new-r373/shared_bed.rs'))
Path('proof/actual-observer-and-external-opener.diff').write_text(''.join(rows))
PY
for f in lib.rs botany.rs fauna.rs;do cmp "crate/src/$f" "prior/$f";done
cmp crate/src/botany/seed_packet_payment.rs prior/seed_packet_payment.rs
git diff -- crate/src >proof/actual-research-only-overlay.diff
cp crate/src/lib.rs crate/src/botany.rs crate/src/fauna.rs crate/src/lifetime.rs crate/src/botany/quarter_bridge.rs crate/src/lifetime/r364_appetite_field.rs crate/src/botany/seed_packet_payment.rs crate/src/shared_bed.rs proof/
export CARGO_TARGET_DIR="$(mktemp -d "$RUNNER_TEMP/r373-native-XXXXXXXX")/target"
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
proof/sandtable-native lifetime::r373_actual_direct_vertical_growth_and_replacement_transfer --exact --nocapture --test-threads=1 >proof/appetite-native.log 2>&1 || { tail -100 proof/appetite-native.log;exit 1; }
proof/sandtable-native shared_bed::r373_actual_shared_projection_prunes_conservative_edge_without_material_change --exact --nocapture --test-threads=1 >>proof/appetite-native.log 2>&1 || { tail -100 proof/appetite-native.log;exit 1; }
test "$(grep -Fc 'test result: ok. 1 passed; 0 failed' proof/appetite-native.log)" = 2
grep -Fq 'R373_ACTUAL_OPERATION_EDGE parityContexts=96 trueVertical=32 sameStampIndependentBrushCleared=32 sameSpeciesSameStampSwapCleared=32 noPhysicalOrRngChange=true' proof/appetite-native.log
grep -Fq 'R373_SHARED_PROJECTION actualProjectionPrimitivePairs=32 sameOwnerPreservedButProofConservativelyCleared=32' proof/appetite-native.log
cmp crate/Cargo.lock proof/Cargo.lock
