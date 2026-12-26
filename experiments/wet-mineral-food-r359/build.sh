#!/usr/bin/env bash
set -euo pipefail
lab=.next-proof/experiments/wet-mineral-food-r359
src=487829c2306577b865e9ca0add3657da7ddad113
tree=d2a11a3681add01af0df8e35a6458ed5f7cf8156
mkdir -p proof
test "$GITHUB_REPOSITORY" = SeptYagu/sandspiel;test "$GITHUB_REF" = refs/heads/dot/test-visible-seed-own-water-r292
test "$(git rev-parse HEAD)" = "$src";test "$(git rev-parse 'HEAD^{tree}')" = "$tree";test "$(git -C .next-proof rev-parse HEAD)" = "$GITHUB_SHA";test -z "$(git diff --name-only)"
printf '%s\n' "$GITHUB_SHA" "$src" "$tree" >proof/source
(cd prior && sha256sum --strict --check evidence.sha256)
test "$(sed -n '2p' prior/source)" = "$src";test "$(sed -n '3p' prior/source)" = "$tree"
test "$(sha256sum prior/Cargo.lock|cut -d' ' -f1)" = a70fee1f7582c1e1be6b099a11bc65d85bbaedac690da15b8034f067a23befdd
grep -Fq 'R358B_PAID_CURRENT_FERTILE_ARRIVAL fixtures_per_profile=384' prior/native-ecology.log
cp prior/Cargo.lock crate/Cargo.lock;cp crate/Cargo.lock proof/Cargo.lock;rustc --version >proof/rustc.txt;cmp proof/rustc.txt prior/rustc.txt
git apply --check "$lab/overlay.patch";git apply "$lab/overlay.patch"
cp "$lab/r359_wet_mineral_food.rs" crate/src/lifetime/r359_wet_mineral_food.rs
test "$(sha256sum crate/src/soil.rs|cut -d' ' -f1)" = 817dcae1f71c35d8236ebcdda62656fdd29542370687ef44d30dc1c2329e697b
test "$(sha256sum crate/src/lifetime.rs|cut -d' ' -f1)" = 81f605c4907d3bd505ba5f44dfac8693c39e4989f0fa9d83b9567df70b18961f
test "$(sha256sum crate/src/fauna.rs|cut -d' ' -f1)" = cc821fc0f20e946d60df4f626ce05ea9acd55ae0837131de82b1e19d4eeca5b0
test "$(sha256sum crate/src/lifetime/r359_wet_mineral_food.rs|cut -d' ' -f1)" = 8d4c4350689b00c6dedb312f7a21429d7143704c097ff92a485e1c0b9a6a9b9f
git diff -- crate/src >proof/actual-research-only-overlay.diff
cp crate/src/soil.rs crate/src/lifetime.rs crate/src/fauna.rs crate/src/lifetime/r359_wet_mineral_food.rs proof/
export CARGO_TARGET_DIR="$(mktemp -d "$RUNNER_TEMP/r359-native-XXXXXXXX")/target"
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
old=p('prior/native-ecology.log');fresh=p('proof/native-full.log')
assert len(old)==201 and fresh==old|{'soil::r359_upward_mineral_exact_paid_and_neutral','fauna::r359_actual_mite_meal_receipts_are_passive'}
PY
grep -Fq 'R359_ACTUAL_UPWARD_MINERAL fixtures=480 paid=160 neutral=320 transfer_units=192 actual_root_uptake=32' proof/native-full.log
grep -Fq 'R359_ACTUAL_MEALS passive_224_true_bites_same_physics_rng_material_160_actual_lineage_fixtures' proof/native-full.log
cmp crate/Cargo.lock proof/Cargo.lock
