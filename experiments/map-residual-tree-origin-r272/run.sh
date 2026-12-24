set -euo pipefail
lab=experiments/map-residual-tree-origin-r272
oldlab=.prior270/experiments/map-fertile-seed-sites-r270
mkdir -p proof
printf '%s\n' "$GITHUB_SHA" "$BASE" 456b08daa78b95e97ecd22ad8e086fd8ee14e8df >proof/source
test "$GITHUB_REPOSITORY" = SeptYagu/sandspiel
test "$GITHUB_REF" = refs/heads/dot/test-map-residual-tree-origin-r272
test "$(git rev-parse HEAD)" = "$GITHUB_SHA"
test "$(git rev-parse 'HEAD^')" = "$BASE"
test "$(git rev-parse 'HEAD^^{tree}')" = "$BASETREE"
printf '%s\n' .github/workflows/map-residual-tree-origin-r272.yml "$lab"/{PREREG.md,repair.py,guard.rs,compare.py,run.sh} | LC_ALL=C sort >proof/allow.txt
git diff --name-only --diff-filter=A HEAD^ HEAD | LC_ALL=C sort | diff - proof/allow.txt
git diff --name-only HEAD^ HEAD | LC_ALL=C sort | diff - proof/allow.txt
test "$(git -C .prior270 rev-parse HEAD)" = 456b08daa78b95e97ecd22ad8e086fd8ee14e8df
test "$(git -C .prior270 rev-parse 'HEAD^{tree}')" = ff187e27231bf5c5e8bdf84f22b7487a1c048dc0
(cd old && sha256sum --strict --check evidence.sha256)
(cd geometry && sha256sum --strict --check evidence.sha256)
for x in old geometry;do test "$(sed -n '1p' "$x/source")" = 456b08daa78b95e97ecd22ad8e086fd8ee14e8df;done
test "$(sha256sum old/remote.raw.log |cut -d' ' -f1)" = a5db43fbe94df41e28b2513b538b7c6c8e19c54704bc67c00b4b398cabfa670b
test "$(git hash-object "$oldlab/pool.mjs")" = ac596d375cb0d546abc7db07d434369e6372469b
test "$(git hash-object "$oldlab/fertile.mjs")" = 4a9705689326892f5bb29dbc89ca34e02b485947
test "$(git hash-object "$oldlab/prepare.mjs")" = 1a2d6e185806786c451d7e6cf9b6078ad6cd88b5
test "$(git hash-object "$oldlab/native.rs")" = 87b155d38f1ce4dd702bee2cc843d1dc4ab268da
test "$(git hash-object "$oldlab/observer.patch")" = 8dc43a376c5e655dc1ae6065352c8eb31f86d24b
test "$(git hash-object crate/src/fauna.rs)" = 44763875895157f295fe289f690bdeb065484b89
test "$(git hash-object crate/src/lifetime.rs)" = 9d68925b858a6a3991485dc7b56d5455acd3f610
test "$(git hash-object crate/src/lib.rs)" = 28eb8e2a7c4b2f9fff2b55ad94d6393591e25407
test "$(git hash-object crate/src/botany.rs)" = 80f19242f1df593c1ab6dee4c3e4494d9a40ad6d
test "$(git hash-object crate/src/soil.rs)" = a696b5b4fed72cf0a3914321f3e878316d02c4b6
test "$(git hash-object crate/src/woodland.rs)" = 6a1d96019be32303edd528b894a3a676b4ef28e0
node "$oldlab/prepare.mjs" materialize 300-q2 geometry/openings.json "$RUNNER_TEMP/exact-input"
test "$(sha256sum "$RUNNER_TEMP/exact-input/remote/cells.bin"|cut -d' ' -f1)" = 882531b36cbb5b2c4e7d5859e25d703f06eb574006095a9633f184a7c642b652
test "$(sha256sum "$RUNNER_TEMP/exact-input/remote/heat.bin"|cut -d' ' -f1)" = 73f7f65b33c2a94e90e1c1a6dbb3535bc4a0ce1a5789ccb257fb4b06a7715c36
cp "$RUNNER_TEMP/exact-input/remote/meta.json" proof/opening.json
git apply --check "$oldlab/observer.patch"
git apply "$oldlab/observer.patch"
cp "$oldlab/native.rs" crate/src/lifetime/wet_bank_meadow_0123.rs
cp "$lab/guard.rs" crate/src/lifetime/r272_origin_guard.rs
python3 "$lab/repair.py"
printf '%s\n' crate/src/{fauna.rs,lifetime.rs} | LC_ALL=C sort >proof/observed.txt
git diff --name-only | LC_ALL=C sort | diff - proof/observed.txt
rustc --version >proof/rustc.txt
test "$(cat proof/rustc.txt)" = 'rustc 1.100.1 (20ddd0171 2026-11-25)'
cargo generate-lockfile --manifest-path crate/Cargo.toml
cp crate/Cargo.lock proof/Cargo.lock
test "$(sha256sum proof/Cargo.lock|cut -d' ' -f1)" = d9da96469540b2ca4a8849c567ef226e497addfd6c091976cdddef195b525dff
local_target="$(mktemp -d "$RUNNER_TEMP/r272-XXXXXXXX")"
export CARGO_TARGET_DIR="$local_target/target"
cargo test --release --locked --manifest-path crate/Cargo.toml --lib --no-run --message-format=json >"$local_target/messages.json" 2>proof/build.log || {
  python3 - "$local_target/messages.json" <<'PYDIAG' | tee proof/compile-diagnostics.txt
import json,sys
for line in open(sys.argv[1]):
    r=json.loads(line)
    if r.get('reason')=='compiler-message' and r['message']['level']=='error':print(r['message'].get('rendered')or r['message']['message'])
PYDIAG
  cat proof/build.log;exit 101;
}
bin="$(python3 - "$local_target/messages.json" "$CARGO_TARGET_DIR" <<'PYBIN'
from pathlib import Path
import json,sys
target=Path(sys.argv[2]).resolve();lines=[json.loads(l)for l in Path(sys.argv[1]).read_text().splitlines()]
bins=[Path(x['executable']).resolve()for x in lines if x.get('reason')=='compiler-artifact' and x.get('executable') and x['target']['name']=='sandtable' and x.get('profile',{}).get('test')is True]
assert len(bins)==1 and bins[0].is_file() and bins[0].is_relative_to(target)
print(bins[0])
PYBIN
)"
sha256sum "$bin"|cut -d' ' -f1 >proof/binary.sha256
export MEADOW_NATIVE_INPUT="$RUNNER_TEMP/exact-input/remote"
"$bin" lifetime::r272_actual_residual_leaf_seed_preserves_physics_and_strict_parent_identity --exact --nocapture --test-threads=1 >proof/guard.log 2>&1 || { cat proof/guard.log;exit 1; }
grep -q 'test result: ok. 1 passed; 0 failed' proof/guard.log
set +e
"$bin" --test-threads=1 >proof/full-tests.log 2>&1
regression=$?
"$bin" lifetime::wet_bank_meadow_0123::wet_bank_meadow_0123_lineages --exact --ignored --nocapture --test-threads=1 >proof/remote.raw.log 2>&1
native=$?
set -e
printf '%s %s\n' "$regression" "$native" >proof/native-exit-codes
if [ "$regression" -ne 0 ] || [ "$native" -ne 0 ];then tail -80 proof/full-tests.log;tail -80 proof/remote.raw.log;exit 1;fi
test "$(sha256sum "$bin"|cut -d' ' -f1)" = "$(cat proof/binary.sha256)"
python3 "$lab/compare.py"
