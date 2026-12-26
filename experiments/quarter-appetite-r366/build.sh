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
test "$(head -1 prior/source)" = e7dd3f34b7b740a176d94437842d07fe39256f67
test "$(sed -n '2p' prior/source)" = "$src";test "$(sed -n '3p' prior/source)" = "$tree"
test "$(sha256sum prior/evidence.sha256|cut -d' ' -f1)" = 75f49647586168949c20a1a9be12e6fd291e428727ff47ca7bb67a9701084533
test "$(sha256sum prior/Cargo.lock|cut -d' ' -f1)" = a70fee1f7582c1e1be6b099a11bc65d85bbaedac690da15b8034f067a23befdd
grep -Fq 'test result: ok. 3 passed; 0 failed' prior/quarter-native.log
grep -Fq 'R361_CURRENT_PAID actualFundingPairs=416 paid=192 neutral=224 fullNativeCurrentTerminalPairs=32' prior/quarter-native.log
grep -Fq 'R361_PHYSICAL actualPaidRoots=32 actualQuarterMeals=32 actualMineralRecombined=32' prior/quarter-native.log
grep -Fq 'R366_OWNER_SHADOW actualSameOwnerPaid=32 distinctOwnerSameCoarseStampUnpaid=32' prior/quarter-native.log
grep -Fq 'assertion failed: options.iter().any(|v| v[1] == serde_json::json!(s.idx(x-2,y)))' prior/appetite-native.log
cp prior/Cargo.lock crate/Cargo.lock;cp crate/Cargo.lock proof/Cargo.lock;rustc --version >proof/rustc.txt;cmp prior/rustc.txt proof/rustc.txt
cp prior/evidence.sha256 proof/original-r366b-evidence.sha256
cp prior/source proof/original-r366b-source
for f in lib.rs botany.rs fauna.rs lifetime.rs;do cp "prior/$f" "crate/src/$f";done
cp prior/quarter_bridge.rs crate/src/botany/quarter_bridge.rs
cp prior/r364_appetite_field.rs crate/src/lifetime/r364_appetite_field.rs
# Exactly actual prior physical source, control-only geometry correction. The
# earlier three independent native tests actually passed; leave those sealed.
test "$(sha256sum crate/src/fauna.rs|cut -d' ' -f1)" = ca3e4d42aaa60f0217d154240001ce2f81cca89d791fb380988f5b6af2f6fdef
cmp crate/src/botany/quarter_bridge.rs "$lab/quarter_bridge.rs"
cmp crate/src/lifetime/r364_appetite_field.rs "$lab/field.rs"
python3 - <<'PY'
from pathlib import Path
import difflib
p=Path('crate/src/fauna.rs');old=p.read_text();new=Path('.next-proof/experiments/quarter-appetite-r366/controls.rs').read_text()
marker='// R366 same already-observed R364 physiological admission as sole factor,'
observer='// Pure passive read following an actual quarter water meal.'
assert old.count(marker)==old.count(observer)==new.count(marker)==new.count(observer)==1
assert old.split(observer)[1]==new.split(observer)[1], 'passive observer not changed'
prefix=old.split(marker)[0]
replacement=prefix+new[new.index(marker):]
assert replacement.split(marker)[0]==prefix
p.write_text(replacement)
Path('proof/actual-fixture-only-change.diff').write_text(''.join(difflib.unified_diff(old.splitlines(keepends=True),replacement.splitlines(keepends=True),fromfile='prior-r366b-fauna.rs',tofile='new-fixture-fauna.rs')))
PY
for f in lib.rs botany.rs lifetime.rs;do cmp "crate/src/$f" "prior/$f";done
git diff -- crate/src >proof/actual-research-only-overlay.diff
cp crate/src/lib.rs crate/src/botany.rs crate/src/fauna.rs crate/src/lifetime.rs crate/src/botany/quarter_bridge.rs crate/src/lifetime/r364_appetite_field.rs proof/
export CARGO_TARGET_DIR="$(mktemp -d "$RUNNER_TEMP/r366c-native-XXXXXXXX")/target"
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
proof/sandtable-native fauna::r366_actual_appetite_without_detrital_feature --exact --nocapture --test-threads=1 >proof/appetite-native.log 2>&1 || { tail -100 proof/appetite-native.log;exit 1; }
grep -Fq 'test result: ok. 1 passed; 0 failed' proof/appetite-native.log
grep -Fq 'R366_APPETITE_ONLY actualContexts=288 quarterMeals=192 wellFedWithheld=64 ordinaryFoodFirst=32 realDrinkInstead=32 detritalPayments=0 trueDryForcedFallAlternativeRouteControl=32 noRouteControl=32 lateralDonorForcedFallNegative=32' proof/appetite-native.log
cmp crate/Cargo.lock proof/Cargo.lock
