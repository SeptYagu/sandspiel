#!/usr/bin/env bash
set -euo pipefail
lab=experiments/drought-material-diagnostic-r297b
mkdir -p proof
test "$GITHUB_REPOSITORY" = SeptYagu/sandspiel
test "$GITHUB_REF" = refs/heads/dot/test-visible-seed-own-water-r292
test "$(git rev-parse HEAD)" = "$GITHUB_SHA"
test "$(git rev-parse HEAD^)" = 7bf54175661eeaeaf5ec30178f5b7c223b7862e6
test "$(git rev-parse 'HEAD^^{tree}')" = f2cbab373ef5fd41d6a02d7509d46fc9c67008d8
printf '%s\n' .github/workflows/visible-seed-own-water-r292.yml "$lab"/{PREREG.md,run.sh,instrument.py,scenario.rs,botany-observer.rs,compare.py} | LC_ALL=C sort >proof/allowed.txt
git diff --name-only HEAD^ HEAD | LC_ALL=C sort | diff - proof/allowed.txt
case "$MODE:$EXACT_SOURCE:$EXACT_BOTANY" in
old:f07b68c2e1d9bbc10fb193e2148ec5ed0c1eb057:975fe7ceb13708415b5b0989aa87c36497d0b985|new:7bf54175661eeaeaf5ec30178f5b7c223b7862e6:3fa2c54b61fad0a718bc5fd1da612c00bb2ef05b) :;;
*) exit 2;;esac
test "$(git -C .exact rev-parse HEAD)" = "$EXACT_SOURCE"
test "$(git hash-object .exact/crate/src/botany.rs)" = "$EXACT_BOTANY"
test "$(git hash-object .exact/crate/src/scenarios.rs)" = 052cefb3da290a2d5aea13f913bda7f8c1ed659e
test "$(git hash-object .exact/crate/src/species.rs)" = e2b9e105d1fc0e4801ba9c43b71336e6cfeb5309
test "$(git hash-object .exact/crate/src/lib.rs)" = 28eb8e2a7c4b2f9fff2b55ad94d6393591e25407
test "$(git hash-object .exact/crate/Cargo.toml)" = 8c87123c2ae8e938e0179d8972f9d502fe3a863f
test -z "$(git -C .exact diff --name-only HEAD)"
printf '%s\n' "$GITHUB_SHA" "$EXACT_SOURCE" "$MODE" >proof/source
cp .exact/crate/src/scenarios.rs proof/exact-original-scenarios.rs;cp .exact/crate/src/botany.rs proof/exact-original-botany.rs;cp .exact/crate/src/species.rs proof/exact-original-species.rs
python3 "$lab/instrument.py" .exact "$lab"
printf '%s\n' crate/src/botany.rs crate/src/scenarios.rs | diff - <(git -C .exact diff --name-only HEAD | LC_ALL=C sort)
git -C .exact diff -- crate/src >proof/test-only-drought.diff
python3 - <<'PY'
from pathlib import Path
original=Path('proof/exact-original-scenarios.rs').read_bytes();current=Path('.exact/crate/src/scenarios.rs').read_bytes();assert current.startswith(original);assert current[len(original):]==Path('experiments/drought-material-diagnostic-r297b/scenario.rs').read_bytes()
PY
rustc --version >proof/rustc.txt;grep -Fx 'rustc 1.100.1 (20ddd0171 2026-11-25)' proof/rustc.txt
test "$(sha256sum experiments/visible-seed-own-water-r292/Cargo.lock | cut -d' ' -f1)" = d9da96469540b2ca4a8849c567ef226e497addfd6c091976cdddef195b525dff
cp experiments/visible-seed-own-water-r292/Cargo.lock .exact/crate/Cargo.lock;cp .exact/crate/Cargo.lock proof/Cargo.lock
export CARGO_TARGET_DIR="$(mktemp -d "$RUNNER_TEMP/r297b-XXXXXXXX")/target"
export R297B_MODE="$MODE" R297B_SOURCE="$EXACT_SOURCE" R297B_OUTPUT="$PWD/proof/drought.json"
cargo test --release --locked --manifest-path .exact/crate/Cargo.toml --features fertile-crown-seed,firm-visible-root-seat --lib --no-run --message-format=json >proof/build.messages.jsonl 2>proof/build.log || { cat proof/build.log;exit 1; }
bin="$(python3 - proof/build.messages.jsonl "$CARGO_TARGET_DIR" <<'PY'
import sys,json
from pathlib import Path
root=Path(sys.argv[2]).resolve();j=[json.loads(l)for l in open(sys.argv[1])];rows=[Path(x['executable']).resolve()for x in j if x.get('reason')=='compiler-artifact' and x.get('executable') and x.get('target',{}).get('name')=='sandtable' and x.get('profile',{}).get('test')is True];assert len(rows)==1 and rows[0].is_file()and rows[0].is_relative_to(root);print(rows[0])
PY
)"
cp "$bin" proof/sandtable-native;sha256sum proof/sandtable-native | cut -d' ' -f1 >proof/binary.sha256
proof/sandtable-native scenarios::r297b_drought_trace::original_drought_fixture_actual_three_day_material_and_root_receipts --exact --nocapture --test-threads=1 >proof/diagnostic.log 2>&1 || { cat proof/diagnostic.log;exit 1; }
grep -q 'test result: ok. 1 passed; 0 failed' proof/diagnostic.log
test -s proof/drought.json
test "$(sha256sum proof/sandtable-native | cut -d' ' -f1)" = "$(cat proof/binary.sha256)"
# The exact original drought test and prior official failure are not changed or replaced.
