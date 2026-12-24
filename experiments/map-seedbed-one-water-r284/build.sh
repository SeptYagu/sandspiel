#!/usr/bin/env bash
set -euo pipefail
LAB=experiments/map-seedbed-one-water-r284
BASE=f4988b72eff444076e6930b6861575f9dd451ba1
BASE_TREE=16a57bc7baaa0bf07766bee88bb15d337c866ee6
PARENT=c0a9989bf46a017ad2b7622f29aab4996f78e347
PARENT_TREE=07ac29fde1cfad1d7a3820122878e1f70dd38f90
mkdir -p proof
test "$GITHUB_REPOSITORY" = SeptYagu/sandspiel
test "$GITHUB_REF" = refs/heads/dot/test-map-seedbed-one-water-r284
test "$(git rev-parse HEAD)" = "$GITHUB_SHA"
test "$(git rev-parse HEAD^)" = "$PARENT"
test "$(git rev-parse 'HEAD^^{tree}')" = "$PARENT_TREE"
printf '%s\n' .github/workflows/map-seedbed-one-water-r284.yml "$LAB"/{PREREG.md,build.sh,field.sh,compare.py,old-lock.json,Cargo.lock,geometry.mjs} js/worldgen-basin-plans.mjs | LC_ALL=C sort >proof/allow.txt
git diff --name-only HEAD^ HEAD | LC_ALL=C sort | diff - proof/allow.txt
printf '%s\n' "$GITHUB_SHA" "$PARENT" >proof/source
# This world experiment deliberately uses the exact parent engine, not the
# separately retained root helper source present on this combined validation ref.
test "$(git -C .engine rev-parse HEAD)" = "$BASE"
test "$(git -C .engine rev-parse 'HEAD^{tree}')" = "$BASE_TREE"
test "$(git -C .prior275 rev-parse HEAD)" = 530599c5f1f8c5e317934fd921fcbd3fbe411a9e
test "$(git -C .prior275 rev-parse 'HEAD^{tree}')" = 0836949bdc541d510b4e45d9019bc4566c180e3a
test "$(git hash-object .engine/crate/src/fauna.rs)" = 44763875895157f295fe289f690bdeb065484b89
test "$(git hash-object .engine/crate/src/lifetime.rs)" = 361297253d4f84ad3a357f67e83bb9c2f5370219
test "$(git hash-object .engine/crate/src/lib.rs)" = 28eb8e2a7c4b2f9fff2b55ad94d6393591e25407
test "$(git hash-object .engine/crate/src/botany.rs)" = 80f19242f1df593c1ab6dee4c3e4494d9a40ad6d
test "$(git hash-object .engine/crate/src/soil.rs)" = a696b5b4fed72cf0a3914321f3e878316d02c4b6
p="$PWD/.prior275/experiments/map-two-basins-r275"
test "$(git hash-object "$p/native.rs")" = 038d355cf557da76555894749f99c625f8a2502f
test "$(git hash-object "$p/observer.patch")" = 8dc43a376c5e655dc1ae6065352c8eb31f86d24b
git -C .engine apply --check "$p/observer.patch"
git -C .engine apply "$p/observer.patch"
cp "$p/native.rs" .engine/crate/src/lifetime/wet_bank_meadow_0123.rs
printf '%s\n' crate/src/{fauna.rs,lifetime.rs} | LC_ALL=C sort >proof/observed.txt
git -C .engine diff --name-only | LC_ALL=C sort | diff - proof/observed.txt
printf '%s\n' 530599c5f1f8c5e317934fd921fcbd3fbe411a9e 2b0fff5d1dc7b5c5b86cb10d45d666495ac6c8b1 "$BASE" >proof/observer-source
git -C .engine diff -- crate/src >proof/observed.diff
rustc --version >proof/rustc.txt
test "$(cat proof/rustc.txt)" = 'rustc 1.100.1 (20ddd0171 2026-11-25)'
test "$(sha256sum "$LAB/Cargo.lock" | cut -d' ' -f1)" = d9da96469540b2ca4a8849c567ef226e497addfd6c091976cdddef195b525dff
cp "$LAB/Cargo.lock" .engine/crate/Cargo.lock
cp .engine/crate/Cargo.lock proof/Cargo.lock
test "$(sha256sum proof/Cargo.lock | cut -d' ' -f1)" = d9da96469540b2ca4a8849c567ef226e497addfd6c091976cdddef195b525dff
export CARGO_TARGET_DIR="$(mktemp -d "$RUNNER_TEMP/r284-XXXXXXXX")/target"
if ! cargo test --release --locked --manifest-path .engine/crate/Cargo.toml --lib --no-run --message-format=json >proof/build.messages.jsonl 2>proof/build.log;then
 python3 - <<'PY' | tee proof/compiler-diagnostics.txt
from pathlib import Path
import json
for l in Path('proof/build.messages.jsonl').read_text().splitlines():
 try:r=json.loads(l)
 except json.JSONDecodeError:continue
 if r.get('reason')=='compiler-message':print(r['message'].get('rendered')or r['message'].get('message'))
PY
 cat proof/build.log
 exit 101
fi
bin="$(python3 - proof/build.messages.jsonl "$CARGO_TARGET_DIR" <<'PY'
from pathlib import Path
import json,sys
root=Path(sys.argv[2]).resolve();ls=[json.loads(l)for l in Path(sys.argv[1]).read_text().splitlines()];bins=[Path(x['executable']).resolve()for x in ls if x.get('reason')=='compiler-artifact' and x.get('executable') and x.get('target',{}).get('name')=='sandtable' and x.get('profile',{}).get('test') is True];assert len(bins)==1 and bins[0].is_file() and bins[0].is_relative_to(root);print(bins[0])
PY
)"
cp "$bin" proof/sandtable-native
sha256sum proof/sandtable-native | cut -d' ' -f1 >proof/binary.sha256
proof/sandtable-native soil::tests:: --nocapture --test-threads=1 >proof/guard.log 2>&1 || { cat proof/guard.log;exit 1; }
grep -Eq 'test result: ok\. [1-9][0-9]* passed; 0 failed' proof/guard.log
test "$(sha256sum proof/sandtable-native | cut -d' ' -f1)" = "$(cat proof/binary.sha256)"

cmp "$LAB/Cargo.lock" .engine/crate/Cargo.lock
