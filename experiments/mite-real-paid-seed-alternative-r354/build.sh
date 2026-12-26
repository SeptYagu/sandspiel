#!/usr/bin/env bash
set -euo pipefail
lab=.r354-proof/experiments/mite-real-paid-seed-alternative-r354
src=5cb81060dec156b9c3192f00fdd579b1a1d6621c
tree=826e480b79b182483c8b572a928661675d4957f6
mkdir -p proof
test "$GITHUB_REPOSITORY" = SeptYagu/sandspiel;test "$GITHUB_REF" = refs/heads/dot/test-visible-seed-own-water-r292
test "$(git rev-parse HEAD)" = "$src";test "$(git rev-parse 'HEAD^{tree}')" = "$tree";test "$(git -C .r354-proof rev-parse HEAD)" = "$GITHUB_SHA";test -z "$(git diff --name-only)"
printf '%s\n' "$GITHUB_SHA" "$src" "$tree" >proof/source
test "$(git hash-object crate/src/shared_bed.rs)" = 42a6e3e1c1093708a7b7bac5e0a485023cbd2f82
(cd prior && sha256sum --strict --check evidence.sha256)
test "$(sha256sum prior/evidence.sha256|cut -d' ' -f1)" = da3140e04bd53f807987dbfebe8f9e2edefe607bc14bb7ea7ebd3ce48e13f3ea
test "$(head -1 prior/source)" = d47353a95906d99ec83dfcee5414b5a29effc9f1
test "$(sed -n '2p' prior/source)" = "$src";test "$(sed -n '3p' prior/source)" = "$tree"
test "$(sha256sum prior/sandtable-native|cut -d' ' -f1)" = 20636ba5c8c429dd9535192cfa325fe1c6c5239d4bba02ffb2bdc03b19aee867
grep -Fq 'R353_ACTUAL_SELECTED_SEED_APPETITE triples=1152 actual_seed_preserved=240 unchanged_other=816 actual_mixed_seed_first=12 actual_mixed_plant_first_unchanged=84' prior/native-full.log
(cd previous-native && sha256sum --strict --check evidence.sha256)
test "$(sha256sum previous-native/evidence.sha256|cut -d' ' -f1)" = 7d1e330aa74d8ba1518076e301c0bcb12bb93b1659fc1704e7cdd40291cfb351
test "$(head -1 previous-native/source)" = b9779de2fbc574320ff54d5edb0411cdc58c6460
cp prior/Cargo.lock crate/Cargo.lock;cp crate/Cargo.lock proof/Cargo.lock
rustc --version >proof/rustc.txt;cmp proof/rustc.txt prior/rustc.txt
git apply --check prior/actual-research-only-overlay.diff;git apply prior/actual-research-only-overlay.diff
mkdir -p crate/src/fauna crate/src/lifetime
cp prior/mite_window_observation.rs crate/src/fauna/mite_window_observation.rs;cp prior/mite_founder_window_diagnosis.rs crate/src/lifetime/mite_founder_window_diagnosis.rs
cmp crate/src/fauna.rs prior/fauna.rs;cmp crate/src/lifetime.rs prior/lifetime.rs;cmp crate/src/botany.rs prior/botany.rs
test "$(git hash-object crate/src/shared_bed.rs)" = 553b88d6d2cc8f8187c230502250cc38ba764388
git diff -- crate/src >proof/actual-original-r353b-overlay.diff
cmp proof/actual-original-r353b-overlay.diff prior/actual-research-only-overlay.diff
git apply --check "$lab/overlay.patch";git apply "$lab/overlay.patch"
test "$(sha256sum crate/src/fauna.rs|cut -d' ' -f1)" = 52013f41cc78c593b8fd7e8ac33c53f9d0f1c1cb2754d9e298a6e04170632edf
test "$(sha256sum crate/src/lifetime.rs|cut -d' ' -f1)" = fabf4e51d6000ca34ee80f25ae759758357eae78c844ddc97f1631d7c03a740f
test "$(sha256sum crate/src/lifetime/mite_founder_window_diagnosis.rs|cut -d' ' -f1)" = 6d3e982cd6301767fb15ef7256b7b3c3c9edba60954094007d45d4b83ae050e0
test "$(sha256sum crate/src/shared_bed.rs|cut -d' ' -f1)" = 38ee953cd49ececf528cb7b783234d4be15f5d8af21364c14261d4607c162f67
test "$(sha256sum crate/src/botany.rs|cut -d' ' -f1)" = d3506ee40ad835e9db66b1f2515d1cb761aabef118ee2bb72f8f2b4848b02f5a
test "$(sha256sum crate/src/fauna/mite_window_observation.rs|cut -d' ' -f1)" = e850f5c3e7133f488774e6b68e69b153bcfad56550a41303adc08bb6c7d37dca
git diff -- crate/src >proof/actual-research-only-overlay.diff
cp crate/src/fauna.rs crate/src/lifetime.rs crate/src/botany.rs crate/src/shared_bed.rs crate/src/fauna/mite_window_observation.rs crate/src/lifetime/mite_founder_window_diagnosis.rs proof/
export CARGO_TARGET_DIR="$(mktemp -d "$RUNNER_TEMP/mite-window-XXXXXXXX")/target"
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
grep -Fq 'test result: ok. 211 passed; 0 failed' proof/native-full.log
python3 - <<'PY'
import re
def p(n):return set(re.findall(r'^test (\S+) \.\.\. ok$',open(n).read(),re.M))
old=p('previous-native/native-full.log');fresh=p('proof/native-full.log')
assert len(old)==209 and fresh==old|{'fauna::r353_actual_selected_seed_appetite_priority_boundaries','fauna::r354_actual_same_paid_mineral_alternative_to_true_seed'}
PY
grep -Eq 'R354_ACTUAL_TRUE_SEED_LIVING_ALTERNATIVE pairs=832 actual_visible=[1-9][0-9]* actual_shared=[1-9][0-9]* actual_low_living=[1-9][0-9]* actual_tree_seed=[1-9][0-9]* actual_neutral=[1-9][0-9]* real_same_paid_mineral_identity_rng_closed=true' proof/native-full.log
cmp crate/Cargo.lock proof/Cargo.lock
