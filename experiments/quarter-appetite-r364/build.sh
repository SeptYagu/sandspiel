#!/usr/bin/env bash
set -euo pipefail
lab=.next-proof/experiments/quarter-appetite-r364
oldlab=.next-proof/experiments/quarter-paid-bridge-r361
src=487829c2306577b865e9ca0add3657da7ddad113
tree=d2a11a3681add01af0df8e35a6458ed5f7cf8156
mkdir -p proof
test "$GITHUB_REPOSITORY" = SeptYagu/sandspiel;test "$GITHUB_REF" = refs/heads/dot/test-visible-seed-own-water-r292
test "$(git rev-parse HEAD)" = "$src";test "$(git rev-parse 'HEAD^{tree}')" = "$tree";test "$(git -C .next-proof rev-parse HEAD)" = "$GITHUB_SHA";test -z "$(git diff --name-only)"
printf '%s\n' "$GITHUB_SHA" "$src" "$tree" >proof/source
(cd prior && sha256sum --strict --check evidence.sha256)
test "$(head -1 prior/source)" = b46c254cb4f71d7861210bead1244a2f5bd63e22
test "$(sed -n '2p' prior/source)" = "$src";test "$(sed -n '3p' prior/source)" = "$tree"
test "$(sha256sum prior/Cargo.lock|cut -d' ' -f1)" = a70fee1f7582c1e1be6b099a11bc65d85bbaedac690da15b8034f067a23befdd
grep -Fq 'R361_CURRENT_PAID actualFundingPairs=416 paid=192 neutral=224 fullNativeCurrentTerminalPairs=32' prior/native-full.log
grep -Fq 'R361_PHYSICAL actualPaidRoots=32 actualQuarterMeals=32 actualMineralRecombined=32' prior/native-full.log
cp prior/Cargo.lock crate/Cargo.lock;cp crate/Cargo.lock proof/Cargo.lock;rustc --version >proof/rustc.txt;cmp prior/rustc.txt proof/rustc.txt
git apply --check "$oldlab/overlay.patch";git apply "$oldlab/overlay.patch"
for f in lib.rs botany.rs fauna.rs;do cmp "crate/src/$f" "prior/$f";done
test "$(sha256sum crate/src/lifetime.rs|cut -d' ' -f1)" = e9fbc4128c1e14596b8db81c17ec95abfff3deb9a55b8b41c1b911154aa6a0f2
git apply --check "$lab/fauna-appetite.patch";git apply "$lab/fauna-appetite.patch"
cp "$lab/quarter_bridge.rs" crate/src/botany/quarter_bridge.rs
cp "$lab/field.rs" crate/src/lifetime/r364_appetite_field.rs
test "$(sha256sum crate/src/fauna.rs|cut -d' ' -f1)" = c7d140185539f2ac6088c83ae6b5bc2b1233e262589dda51ad1db76a4c87816f
test "$(sha256sum crate/src/botany/quarter_bridge.rs|cut -d' ' -f1)" = e60eaa33076280a3890a2cb6c3b26cf3d34f7d2f21385073328280980fcb899e
test "$(sha256sum crate/src/lifetime/r364_appetite_field.rs|cut -d' ' -f1)" = 0b397c4d8838f52bbca311cd907bcfdda63fe7f41c917ef5093683eb154d89ac
printf '\nmod r364_appetite_field;\n' >>crate/src/lifetime.rs
git diff -- crate/src >proof/actual-research-only-overlay.diff
cp crate/src/lib.rs crate/src/botany.rs crate/src/fauna.rs crate/src/lifetime.rs crate/src/botany/quarter_bridge.rs crate/src/lifetime/r364_appetite_field.rs proof/
export CARGO_TARGET_DIR="$(mktemp -d "$RUNNER_TEMP/r364-native-XXXXXXXX")/target"
# The new experimental hooks must keep the original disabled native suite.
cargo test --release --locked --manifest-path crate/Cargo.toml --lib -- --show-output --test-threads=1 >proof/default-native-full.log 2>&1 || { tail -100 proof/default-native-full.log;exit 1; }
grep -Fq 'test result: ok. 203 passed; 0 failed; 22 ignored' proof/default-native-full.log
python3 - <<'PY'
import re
def names(n):return set(re.findall(r'^test (\S+) \.\.\. ok$',open(n).read(),re.M))
assert names('proof/default-native-full.log')==names('prior/native-full.log')
PY
# The only true experimental source feature in these new fields is the
# previously verified paid detrital energy, NOT the spare-mineral arm.
if ! cargo test --release --locked --manifest-path crate/Cargo.toml --lib --features mite-paid-detrital-energy --no-run --message-format=json >proof/on-build.messages.jsonl 2>proof/on-build.log;then
 python3 - <<'PY'
import json
for l in open('proof/on-build.messages.jsonl'):
 try:x=json.loads(l)
 except json.JSONDecodeError:continue
 if x.get('reason')=='compiler-message':print(x['message'].get('rendered')or x['message'].get('message'))
PY
 cat proof/on-build.log;exit 101
fi
bin="$(python3 - proof/on-build.messages.jsonl "$CARGO_TARGET_DIR" <<'PY'
import json,sys
from pathlib import Path
root=Path(sys.argv[2]).resolve();rows=[Path(x['executable']).resolve()for x in map(json.loads,open(sys.argv[1]))if x.get('reason')=='compiler-artifact'and x.get('executable')and x.get('target',{}).get('name')=='sandtable'and x.get('profile',{}).get('test')is True];assert len(rows)==1 and rows[0].is_file()and rows[0].is_relative_to(root);print(rows[0])
PY
)"
cp "$bin" proof/sandtable-native;sha256sum proof/sandtable-native|cut -d' ' -f1 >proof/binary.sha256
proof/sandtable-native botany::quarter_bridge::tests --show-output --test-threads=1 >proof/on-quarter-native.log 2>&1 || { tail -100 proof/on-quarter-native.log;exit 1; }
grep -Fq 'test result: ok. 2 passed; 0 failed' proof/on-quarter-native.log
proof/sandtable-native fauna::r364_actual_paid_quarter_appetite_and_alternative_order --exact --nocapture --test-threads=1 >proof/on-appetite-native.log 2>&1 || { tail -100 proof/on-appetite-native.log;exit 1; }
grep -Fq 'test result: ok. 1 passed; 0 failed' proof/on-appetite-native.log
grep -Fq 'R364_REAL_APPETITE actualContexts=320 quarterMeals=160 detritalBefore=64 wellFedWithheld=64 ordinaryFoodFirst=32 realDrinkInstead=32' proof/on-appetite-native.log
cmp crate/Cargo.lock proof/Cargo.lock
