#!/usr/bin/env bash
set -euo pipefail
lab=.next-proof/experiments/quarter-upper-energy-r372
src=487829c2306577b865e9ca0add3657da7ddad113
tree=d2a11a3681add01af0df8e35a6458ed5f7cf8156
mkdir -p proof
test "$GITHUB_REPOSITORY" = SeptYagu/sandspiel;test "$GITHUB_REF" = refs/heads/dot/test-visible-seed-own-water-r292
test "$(git rev-parse HEAD)" = "$src";test "$(git rev-parse 'HEAD^{tree}')" = "$tree";test "$(git -C .next-proof rev-parse HEAD)" = "$GITHUB_SHA";test -z "$(git diff --name-only)"
printf '%s\n' "$GITHUB_SHA" "$src" "$tree" >proof/source
(cd prior && sha256sum --strict --check evidence.sha256)
test "$(head -1 prior/source)" = 0f77b6a44685b7afcfa47c7eb67c7d005d245744
test "$(sed -n '2p' prior/source)" = "$src";test "$(sed -n '3p' prior/source)" = "$tree"
test "$(sha256sum prior/evidence.sha256|cut -d' ' -f1)" = 9b6fcae72535aee76d5a24292895cb3342f735254ffa3c8b3b6792cd31011bcf
test "$(sha256sum prior/Cargo.lock|cut -d' ' -f1)" = a70fee1f7582c1e1be6b099a11bc65d85bbaedac690da15b8034f067a23befdd
grep -Fq 'test result: ok. 1 passed; 0 failed' prior/appetite-native.log
grep -Fq 'R370_EXACT_ENERGY_ALLOCATION neutral=232 paidSurplus=480 denied=4944 total=5656' prior/appetite-native.log
grep -Fq 'R370_NATIVE_PAIRED_PAID_ENERGY actualPackets=32 trueRootEnergyIncrease=32 sameActualMiteMeal=32 sameRngAndRealWaterMineral=true' prior/appetite-native.log
cp prior/Cargo.lock crate/Cargo.lock;cp crate/Cargo.lock proof/Cargo.lock;rustc --version >proof/rustc.txt;cmp prior/rustc.txt proof/rustc.txt
cp prior/evidence.sha256 proof/original-r370-evidence.sha256
cp prior/source proof/original-r370-source
for f in lib.rs botany.rs fauna.rs lifetime.rs;do cp "prior/$f" "crate/src/$f";done
cp prior/quarter_bridge.rs crate/src/botany/quarter_bridge.rs
cp prior/r364_appetite_field.rs crate/src/lifetime/r364_appetite_field.rs
# Actual prior native source is individually pinned. Only the explicit three
# research-only overlay files change; prior real baseline fields not rerun.
test "$(sha256sum crate/src/fauna.rs|cut -d' ' -f1)" = 4735dcf8ae86b1a9317059c18e8e9a5abcc98ec005ca999e4fb5daa50400b584
test "$(sha256sum crate/src/botany/quarter_bridge.rs|cut -d' ' -f1)" = f46c69e38246db5e6d3927b2f048e35812a75a231df6539a9fc53ce3b05ce4bd
test "$(sha256sum crate/src/lifetime/r364_appetite_field.rs|cut -d' ' -f1)" = 5755014a98131bcbbb3a7baa3af0bda72f3af341f45990f5b9cad23acd3421f0
cp prior/seed_packet_payment.rs crate/src/botany/seed_packet_payment.rs
test "$(sha256sum crate/src/botany/seed_packet_payment.rs|cut -d' ' -f1)" = 351e74c786b29755ce87819ad747017398b45e2d72618fe824097f07c96a0856
cp crate/src/botany/seed_packet_payment.rs proof/original-seed-packet-payment.rs
cp "$lab/payment.rs" crate/src/botany/seed_packet_payment.rs
cp "$lab/quarter_bridge.rs" crate/src/botany/quarter_bridge.rs
cp "$lab/field.rs" crate/src/lifetime/r364_appetite_field.rs
python3 - <<'PY'
from pathlib import Path
import difflib
paths={'quarter_bridge.rs':'botany/quarter_bridge.rs','r364_appetite_field.rs':'lifetime/r364_appetite_field.rs'}
rows=[]
for n,p in paths.items():
 old=Path('prior',n).read_text();new=Path('crate/src',p).read_text();assert old!=new
 rows.extend(difflib.unified_diff(old.splitlines(keepends=True),new.splitlines(keepends=True),fromfile='sealed-r370/'+n,tofile='new-r372/'+n))
old=Path('proof/original-seed-packet-payment.rs').read_text();new=Path('crate/src/botany/seed_packet_payment.rs').read_text();assert old!=new
rows.extend(difflib.unified_diff(old.splitlines(keepends=True),new.splitlines(keepends=True),fromfile='sealed-source/seed_packet_payment.rs',tofile='new-r372/seed_packet_payment.rs'))
Path('proof/actual-upper-paid-head-energy-only-change.diff').write_text(''.join(rows))
PY
for f in lib.rs botany.rs fauna.rs lifetime.rs;do cmp "crate/src/$f" "prior/$f";done
git diff -- crate/src >proof/actual-research-only-overlay.diff
cp crate/src/lib.rs crate/src/botany.rs crate/src/fauna.rs crate/src/lifetime.rs crate/src/botany/quarter_bridge.rs crate/src/lifetime/r364_appetite_field.rs crate/src/botany/seed_packet_payment.rs proof/
export CARGO_TARGET_DIR="$(mktemp -d "$RUNNER_TEMP/r372-native-XXXXXXXX")/target"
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
proof/sandtable-native botany::seed_packet_payment::tests::r372_same_paid_upper_slot_surplus_without_lower_below_legacy --exact --nocapture --test-threads=1 >proof/appetite-native.log 2>&1 || { tail -100 proof/appetite-native.log;exit 1; }
proof/sandtable-native botany::quarter_bridge::tests::r372_actual_upper_and_lower_root_tradeoff_same_paid_packet --exact --nocapture --test-threads=1 >>proof/appetite-native.log 2>&1 || { tail -100 proof/appetite-native.log;exit 1; }
test "$(grep -Fc 'test result: ok. 1 passed; 0 failed' proof/appetite-native.log)" = 2
grep -Fq 'R372_REAL_UPPER_PAID_ALLOCATION neutral=232 paidUpper=480 denied=4944 total=5656' proof/appetite-native.log
grep -Fq 'R372_PAIRED_PAID_UPPER packets=64 actualUpperRootHigherThanEven=32 actualLowerRootLowerThanEvenButLegacy19=32 identicalActualMiteMeals=64 sameRngWaterMineral=true' proof/appetite-native.log
cmp crate/Cargo.lock proof/Cargo.lock
