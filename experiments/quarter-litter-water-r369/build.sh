#!/usr/bin/env bash
set -euo pipefail
lab=.next-proof/experiments/quarter-litter-water-r369
src=487829c2306577b865e9ca0add3657da7ddad113
tree=d2a11a3681add01af0df8e35a6458ed5f7cf8156
mkdir -p proof
test "$GITHUB_REPOSITORY" = SeptYagu/sandspiel;test "$GITHUB_REF" = refs/heads/dot/test-visible-seed-own-water-r292
test "$(git rev-parse HEAD)" = "$src";test "$(git rev-parse 'HEAD^{tree}')" = "$tree";test "$(git -C .next-proof rev-parse HEAD)" = "$GITHUB_SHA";test -z "$(git diff --name-only)"
printf '%s\n' "$GITHUB_SHA" "$src" "$tree" >proof/source
(cd prior && sha256sum --strict --check evidence.sha256)
test "$(head -1 prior/source)" = 01ff9ae802df38a821fa6725aa86eb3ca707c3eb
test "$(sed -n '2p' prior/source)" = "$src";test "$(sed -n '3p' prior/source)" = "$tree"
test "$(sha256sum prior/evidence.sha256|cut -d' ' -f1)" = 3da564267ae9355210fc7ca7215923b362a0c3d37331e15d3d6a026757065721
test "$(sha256sum prior/Cargo.lock|cut -d' ' -f1)" = a70fee1f7582c1e1be6b099a11bc65d85bbaedac690da15b8034f067a23befdd
grep -Fq 'test result: ok. 1 passed; 0 failed' prior/appetite-native.log
grep -Fq 'R366_APPETITE_ONLY actualContexts=288 quarterMeals=192 wellFedWithheld=64 ordinaryFoodFirst=32 realDrinkInstead=32 detritalPayments=0 trueDryForcedFallAlternativeRouteControl=32 noRouteControl=32 lateralDonorForcedFallNegative=32' prior/appetite-native.log
cp prior/Cargo.lock crate/Cargo.lock;cp crate/Cargo.lock proof/Cargo.lock;rustc --version >proof/rustc.txt;cmp prior/rustc.txt proof/rustc.txt
cp prior/evidence.sha256 proof/original-r366d-evidence.sha256
cp prior/source proof/original-r366d-source
for f in lib.rs botany.rs fauna.rs lifetime.rs;do cp "prior/$f" "crate/src/$f";done
cp prior/quarter_bridge.rs crate/src/botany/quarter_bridge.rs
cp prior/r364_appetite_field.rs crate/src/lifetime/r364_appetite_field.rs
# Actual prior native source is individually pinned. Only the explicit three
# research-only overlay files change; prior real baseline fields not rerun.
test "$(sha256sum crate/src/fauna.rs|cut -d' ' -f1)" = 4735dcf8ae86b1a9317059c18e8e9a5abcc98ec005ca999e4fb5daa50400b584
test "$(sha256sum crate/src/botany/quarter_bridge.rs|cut -d' ' -f1)" = 3f10ac752a4248c2755d015eaad9d23b1c65778d2668f8b3a2e8e46bd4373b4d
test "$(sha256sum crate/src/lifetime/r364_appetite_field.rs|cut -d' ' -f1)" = debb4607130fcf5c441f21d1df11ca5f9392f214ae11d2a2a81dc91bb1acebf7
cp "$lab/fauna.rs" crate/src/fauna.rs
cp "$lab/quarter_bridge.rs" crate/src/botany/quarter_bridge.rs
cp "$lab/field.rs" crate/src/lifetime/r364_appetite_field.rs
python3 - <<'PY'
from pathlib import Path
import difflib
paths={'fauna.rs':'fauna.rs','quarter_bridge.rs':'botany/quarter_bridge.rs','r364_appetite_field.rs':'lifetime/r364_appetite_field.rs'}
rows=[]
for n,p in paths.items():
 old=Path('prior',n).read_text();new=Path('crate/src',p).read_text();assert old!=new
 rows.extend(difflib.unified_diff(old.splitlines(keepends=True),new.splitlines(keepends=True),fromfile='sealed-r366d/'+n,tofile='new-r369/'+n))
Path('proof/actual-litter-water-only-change.diff').write_text(''.join(rows))
PY
for f in lib.rs botany.rs lifetime.rs;do cmp "crate/src/$f" "prior/$f";done
git diff -- crate/src >proof/actual-research-only-overlay.diff
cp crate/src/lib.rs crate/src/botany.rs crate/src/fauna.rs crate/src/lifetime.rs crate/src/botany/quarter_bridge.rs crate/src/lifetime/r364_appetite_field.rs proof/
export CARGO_TARGET_DIR="$(mktemp -d "$RUNNER_TEMP/r369-native-XXXXXXXX")/target"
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
proof/sandtable-native fauna::r369_actual_paid_litter_water_only_for_wet_quarter_competition --exact --nocapture --test-threads=1 >proof/appetite-native.log 2>&1 || { tail -100 proof/appetite-native.log;exit 1; }
grep -Fq 'test result: ok. 1 passed; 0 failed' proof/appetite-native.log
grep -Fq 'R369_REAL_LITTER_W actualContexts=320 litterInsteadOfWetSeed=32 originalQuarter=128 ordinaryFoodFirst=32 realWaterOrSoilFirst=64 noActualWetSeedOrNotDry=64 realDonorLedgerClosed=true' proof/appetite-native.log
cmp crate/Cargo.lock proof/Cargo.lock
