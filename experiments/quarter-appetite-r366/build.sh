#!/usr/bin/env bash
set -euo pipefail
lab=.next-proof/experiments/quarter-appetite-r366
src=487829c2306577b865e9ca0add3657da7ddad113
tree=d2a11a3681add01af0df8e35a6458ed5f7cf8156
mkdir -p proof
test "$GITHUB_REPOSITORY" = SeptYagu/sandspiel;test "$GITHUB_REF" = refs/heads/dot/test-visible-seed-own-water-r292
test "$(git rev-parse HEAD)" = "$src";test "$(git rev-parse 'HEAD^{tree}')" = "$tree";test "$(git -C .next-proof rev-parse HEAD)" = "$GITHUB_SHA";test -z "$(git diff --name-only)"
printf '%s\n' "$GITHUB_SHA" "$src" "$tree" >proof/source
(cd prior && sha256sum --strict --check evidence.sha256)
test "$(head -1 prior/source)" = 125ef763c231d641005156e8d460c12a9b7a186f
test "$(sed -n '2p' prior/source)" = "$src";test "$(sed -n '3p' prior/source)" = "$tree"
test "$(sha256sum prior/Cargo.lock|cut -d' ' -f1)" = a70fee1f7582c1e1be6b099a11bc65d85bbaedac690da15b8034f067a23befdd
grep -Fq 'R361_CURRENT_PAID actualFundingPairs=416 paid=192 neutral=224 fullNativeCurrentTerminalPairs=32' prior/default-native-full.log
grep -Fq 'R361_PHYSICAL actualPaidRoots=32 actualQuarterMeals=32 actualMineralRecombined=32' prior/default-native-full.log
test "$(sha256sum prior/evidence.sha256|cut -d' ' -f1)" = a93e595dcec734644a7a306ce05bfc156e1d6772d9977c1292209646af5fd663
grep -Fq 'R364_REAL_APPETITE actualContexts=320 quarterMeals=160 detritalBefore=64 wellFedWithheld=64 ordinaryFoodFirst=32 realDrinkInstead=32' prior/on-appetite-native.log
cp prior/Cargo.lock crate/Cargo.lock;cp crate/Cargo.lock proof/Cargo.lock;rustc --version >proof/rustc.txt;cmp prior/rustc.txt proof/rustc.txt
for f in lib.rs botany.rs fauna.rs lifetime.rs;do cp "prior/$f" "crate/src/$f";done
cp prior/quarter_bridge.rs crate/src/botany/quarter_bridge.rs
# Exact same prior actual bridge and appetite mechanism; only the new test
# observes no-feature controls and isolated field input is intentionally changed.
test "$(sha256sum crate/src/fauna.rs|cut -d' ' -f1)" = c7d140185539f2ac6088c83ae6b5bc2b1233e262589dda51ad1db76a4c87816f
test "$(sha256sum crate/src/botany/quarter_bridge.rs|cut -d' ' -f1)" = e60eaa33076280a3890a2cb6c3b26cf3d34f7d2f21385073328280980fcb899e
test "$(sha256sum prior/r364_appetite_field.rs|cut -d' ' -f1)" = 0b397c4d8838f52bbca311cd907bcfdda63fe7f41c917ef5093683eb154d89ac
cp "$lab/quarter_bridge.rs" crate/src/botany/quarter_bridge.rs
cp "$lab/field.rs" crate/src/lifetime/r364_appetite_field.rs
python3 - <<'PY'
from pathlib import Path
p=Path('crate/src/fauna.rs');s=p.read_text()
old='for(dx,dy)in adjacent(){if let Some(j)=index(u,x+dx,y+dy){if super::botany::quarter_bridge::autonomous_bite(u,i,j,immediate_drink){return;}}}'
new='for(dx,dy)in adjacent(){if let Some(j)=index(u,x+dx,y+dy){let before=u.cells[i];if super::botany::quarter_bridge::autonomous_bite(u,i,j,immediate_drink){r366_observe_water_route(u,i,x,y,before);return;}}}'
assert s.count(old)==1
p.write_text(s.replace(old,new))
PY
cat "$lab/controls.rs" >>crate/src/fauna.rs
git diff -- crate/src >proof/actual-research-only-overlay.diff
cp crate/src/lib.rs crate/src/botany.rs crate/src/fauna.rs crate/src/lifetime.rs crate/src/botany/quarter_bridge.rs crate/src/lifetime/r364_appetite_field.rs proof/
export CARGO_TARGET_DIR="$(mktemp -d "$RUNNER_TEMP/r366-native-XXXXXXXX")/target"
if ! cargo test --release --locked --manifest-path crate/Cargo.toml --lib --no-run --message-format=json >proof/build.messages.jsonl 2>proof/build.log;then
 python3 - <<'PY'
import json
for l in open('proof/on-build.messages.jsonl'):
 try:x=json.loads(l)
 except json.JSONDecodeError:continue
 if x.get('reason')=='compiler-message':print(x['message'].get('rendered')or x['message'].get('message'))
PY
 cat proof/build.log;exit 101
fi
bin="$(python3 - proof/on-build.messages.jsonl "$CARGO_TARGET_DIR" <<'PY'
import json,sys
from pathlib import Path
root=Path(sys.argv[2]).resolve();rows=[Path(x['executable']).resolve()for x in map(json.loads,open(sys.argv[1]))if x.get('reason')=='compiler-artifact'and x.get('executable')and x.get('target',{}).get('name')=='sandtable'and x.get('profile',{}).get('test')is True];assert len(rows)==1 and rows[0].is_file()and rows[0].is_relative_to(root);print(rows[0])
PY
)"
cp "$bin" proof/sandtable-native;sha256sum proof/sandtable-native|cut -d' ' -f1 >proof/binary.sha256
proof/sandtable-native botany::quarter_bridge::tests --show-output --test-threads=1 >proof/quarter-native.log 2>&1 || { tail -100 proof/quarter-native.log;exit 1; }
grep -Fq 'test result: ok. 3 passed; 0 failed' proof/quarter-native.log
grep -Fq 'R366_OWNER_SHADOW actualSameOwnerPaid=32 distinctOwnerSameCoarseStampUnpaid=32' proof/quarter-native.log
proof/sandtable-native fauna::r366_actual_appetite_without_detrital_feature --exact --nocapture --test-threads=1 >proof/appetite-native.log 2>&1 || { tail -100 proof/appetite-native.log;exit 1; }
grep -Fq 'test result: ok. 1 passed; 0 failed' proof/appetite-native.log
grep -Fq 'R366_APPETITE_ONLY actualContexts=256 quarterMeals=160 wellFedWithheld=64 ordinaryFoodFirst=32 realDrinkInstead=32 detritalPayments=0 trueDryAlternativeRouteControl=32 noRouteControl=32' proof/appetite-native.log
cmp crate/Cargo.lock proof/Cargo.lock
