#!/usr/bin/env bash
set -euo pipefail
lab=.next-proof/experiments/quarter-paid-bridge-r361
src=487829c2306577b865e9ca0add3657da7ddad113
tree=d2a11a3681add01af0df8e35a6458ed5f7cf8156
mkdir -p proof
test "$GITHUB_REPOSITORY" = SeptYagu/sandspiel;test "$GITHUB_REF" = refs/heads/dot/test-visible-seed-own-water-r292
test "$(git rev-parse HEAD)" = "$src";test "$(git rev-parse 'HEAD^{tree}')" = "$tree";test "$(git -C .next-proof rev-parse HEAD)" = "$GITHUB_SHA";test -z "$(git diff --name-only)"
printf '%s\n' "$GITHUB_SHA" "$src" "$tree" >proof/source
(cd prior && sha256sum --strict --check evidence.sha256)
test "$(sha256sum prior/evidence.sha256|cut -d' ' -f1)" = 0926f6268f19f19f01c18a80cfbd66038efc33b06312e465399dec078fd8f24b
test "$(sed -n '2p' prior/source)" = "$src";test "$(sed -n '3p' prior/source)" = "$tree"
test "$(sha256sum prior/Cargo.lock|cut -d' ' -f1)" = a70fee1f7582c1e1be6b099a11bc65d85bbaedac690da15b8034f067a23befdd
cp prior/Cargo.lock crate/Cargo.lock;cp crate/Cargo.lock proof/Cargo.lock;rustc --version >proof/rustc.txt;cmp proof/rustc.txt prior/rustc.txt
test "$(git hash-object crate/src/botany/quarter_storage.rs)" = d60cb697ae844bc30ee624246e08e65ce9afd06b
test "$(git hash-object crate/src/botany/quarter_physical_dry_key.rs)" = 6996d355e1ac082154f4560cd077c52b2048236e
git apply --check "$lab/overlay.patch";git apply "$lab/overlay.patch"
cp "$lab/quarter_bridge.rs" crate/src/botany/quarter_bridge.rs
test "$(sha256sum crate/src/lib.rs|cut -d' ' -f1)" = 4e4d97974c7b13d56f9bd231605946d6c5e9270221dc98180f64cd5049ccca47
test "$(sha256sum crate/src/botany.rs|cut -d' ' -f1)" = 0116adb65c47d7b9153580709532d5c043da8ba8f06cd7bd1e87e24db9a9cc66
test "$(sha256sum crate/src/fauna.rs|cut -d' ' -f1)" = 3ff5642c967bbe6a5008a3b5be3224679237b726808f4c652da3b2be327d83c1
test "$(sha256sum crate/src/lifetime.rs|cut -d' ' -f1)" = e9fbc4128c1e14596b8db81c17ec95abfff3deb9a55b8b41c1b911154aa6a0f2
test "$(sha256sum crate/src/botany/quarter_bridge.rs|cut -d' ' -f1)" = eb7e80d4996f4296590bd23a9b2b1cca5c8863adb366196d8f2798b0172b902c
cp "$lab/field.rs" crate/src/lifetime/r361_quarter_field.rs
test "$(sha256sum crate/src/lifetime/r361_quarter_field.rs|cut -d' ' -f1)" = be581642a21652da6d1c01e4ae9d52e52f9f577267a5fed121b21a0aab82709a
printf '\nmod r361_quarter_field;\n' >>crate/src/lifetime.rs
git diff -- crate/src >proof/actual-research-only-overlay.diff
cp crate/src/lib.rs crate/src/botany.rs crate/src/fauna.rs crate/src/lifetime.rs crate/src/botany/quarter_bridge.rs crate/src/lifetime/r361_quarter_field.rs proof/
export CARGO_TARGET_DIR="$(mktemp -d "$RUNNER_TEMP/r361-native-XXXXXXXX")/target"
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
proof/sandtable-native --show-output --test-threads=1 >proof/native-full.log 2>&1 || { tail -100 proof/native-full.log;exit 1; }
grep -Fq 'test result: ok. 203 passed; 0 failed; 22 ignored' proof/native-full.log
python3 - <<'PY'
import re
def p(n):return set(re.findall(r'^test (\S+) \.\.\. ok$',open(n).read(),re.M))
a=p('prior/native-ecology.log');b=p('proof/native-full.log')
assert len(a)==201 and b==a|{'botany::quarter_bridge::tests::actual_paid_packet_current_terminal_bridge_and_neutrals','botany::quarter_bridge::tests::actual_paid_quarter_collision_food_root_and_husk_material'}
PY
grep -Fq 'R361_CURRENT_PAID actualFundingPairs=416 paid=192 neutral=224 fullNativeCurrentTerminalPairs=32' proof/native-full.log
grep -Fq 'R361_PHYSICAL actualPaidRoots=32 actualQuarterMeals=32 actualMineralRecombined=32' proof/native-full.log
cmp crate/Cargo.lock proof/Cargo.lock
