#!/usr/bin/env bash
set -euo pipefail
lab=.r355-proof/experiments/soil-upward-wet-mineral-r355
src=5cb81060dec156b9c3192f00fdd579b1a1d6621c
tree=826e480b79b182483c8b572a928661675d4957f6
mkdir -p proof
test "$GITHUB_REPOSITORY" = SeptYagu/sandspiel;test "$GITHUB_REF" = refs/heads/dot/test-visible-seed-own-water-r292
test "$(git rev-parse HEAD)" = "$src";test "$(git rev-parse 'HEAD^{tree}')" = "$tree";test "$(git -C .r355-proof rev-parse HEAD)" = "$GITHUB_SHA";test -z "$(git diff --name-only)"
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
git diff -- crate/src >proof/actual-original-r353b-overlay.diff
cmp proof/actual-original-r353b-overlay.diff prior/actual-research-only-overlay.diff
git apply --check "$lab/overlay.patch";git apply "$lab/overlay.patch"
test "$(sha256sum crate/src/soil.rs|cut -d' ' -f1)" = ef7832a1874b036b2140a70f1754c0eff6b1985b7440d9b51bf54fe7b0ddfd1c
test "$(sha256sum crate/src/lifetime.rs|cut -d' ' -f1)" = 8c0b0b2f1b1ce448210c0d3aeec74550057a4c621f640e070c9bc221efcee214
test "$(sha256sum crate/src/lifetime/mite_founder_window_diagnosis.rs|cut -d' ' -f1)" = e527b79de74ffc88277510acca82a7e708b1564bbbddd2209eb5aae55c3cd285
test "$(sha256sum crate/src/botany.rs|cut -d' ' -f1)" = d3506ee40ad835e9db66b1f2515d1cb761aabef118ee2bb72f8f2b4848b02f5a
test "$(sha256sum crate/src/fauna/mite_window_observation.rs|cut -d' ' -f1)" = e850f5c3e7133f488774e6b68e69b153bcfad56550a41303adc08bb6c7d37dca
(cd failed-r355 && sha256sum --strict --check evidence.sha256)
test "$(sha256sum failed-r355/evidence.sha256|cut -d' ' -f1)" = d99d1d2621da08ba3dbe3bccb8e1da489e6dab82861c83e9600eca3da15faa80
test "$(head -1 failed-r355/source)" = b6e0dd575f736a84d38894d5dab24289e8f4a1a8
cmp crate/src/soil.rs failed-r355/soil.rs;cmp crate/src/fauna.rs failed-r355/fauna.rs;cmp crate/src/lifetime.rs failed-r355/lifetime.rs;cmp crate/src/shared_bed.rs failed-r355/shared_bed.rs;cmp crate/src/lifetime/mite_founder_window_diagnosis.rs failed-r355/mite_founder_window_diagnosis.rs
git diff -- crate/src >proof/actual-original-r355-failed-overlay.diff;cmp proof/actual-original-r355-failed-overlay.diff failed-r355/actual-research-only-overlay.diff
grep -Fq 'too many leading `super` keywords' failed-r355/build.messages.jsonl
cp failed-r355/source proof/original-failed-r355-source;cp failed-r355/evidence.sha256 proof/original-failed-r355-evidence.sha256
python3 - <<'PY'
from pathlib import Path
p=Path('crate/src/soil.rs');s=p.read_text()
a='    use super::super::{botany,lifecycle};'
b='    use super::{botany,lifecycle};'
assert s.count(a)==1 and 'fn r355_actual_wet_vertical_minimum_material_gradient(){\n'+a in s
p.write_text(s.replace(a,b))
PY
test "$(sha256sum crate/src/soil.rs|cut -d' ' -f1)" = 762f2e44538a2473003d79127f623fa2a8b8d4ce15338021e0c3fa9a9f5f3f17
git diff --no-index failed-r355/soil.rs crate/src/soil.rs >proof/exact-test-only-import-correction.diff || test "$?" = 1
git diff -- crate/src >proof/actual-research-only-overlay.diff
cp crate/src/fauna.rs crate/src/lifetime.rs crate/src/botany.rs crate/src/shared_bed.rs crate/src/soil.rs crate/src/fauna/mite_window_observation.rs crate/src/lifetime/mite_founder_window_diagnosis.rs proof/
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
assert len(old)==209 and fresh==old|{'fauna::r353_actual_selected_seed_appetite_priority_boundaries','soil::r355_actual_wet_vertical_minimum_material_gradient'}
PY
grep -Fq 'R355_ACTUAL_WET_VERTICAL_MINERAL pairs=384 paid=128 neutral=256 actual_one_unit_transfers=160 actual_native_root_uptakes=32 true_no_water_energy_temperature_rng_or_material_change=true' proof/native-full.log
cmp crate/Cargo.lock proof/Cargo.lock
