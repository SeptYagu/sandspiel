#!/usr/bin/env bash
# Inactive research runner; only root may activate the existing workflow.
set -euo pipefail
FACTOR="${1:?factor}"
case "$FACTOR" in
 off) feature_args=();;
 canopy) feature_args=(--features seed-canopy-open-side-clearance);;
 both) feature_args=(--features natural-arrival-mite-real-food,seed-canopy-open-side-clearance);;
 *) exit 2;;
esac
SOURCE=b72407973f07b6cbf9f27c7c98d2657ae0729b01
TREE=97eb4c1a6122f6d29b3f6d3ec4472ee50c5881e9
OLD=94f9c9c6293b451e1ec9cffb44723e30e110d5845f29f98651cd7375cd95625e
NEW=8f129876bbc7ab3a374c1cd25c24713787d2d40430de30e43939739154751b97
STOCK=87c818e03d87c709eb87b3eeb3b474c7579de770cd76b3e88d8b4858f950744d
PROOF="$GITHUB_WORKSPACE/proof"
PRIOR="$GITHUB_WORKSPACE/prior-v330"
PREV="$GITHUB_WORKSPACE/research/experiments/natural-food-chain-arrival-map03-20261227"
R="$GITHUB_WORKSPACE/research/experiments/seed-canopy-side-real-evidence-20261227"
P="$R/sand-seed-canopy-side-followon-candidate-20261227.patch"
mkdir -p "$PROOF"
test "$GITHUB_REPOSITORY" = SeptYagu/sandspiel
test "$GITHUB_REF" = refs/heads/dot/test-visible-seed-own-water-r292
RESEARCH_HEAD="$GITHUB_SHA"
test "$(git -C "$GITHUB_WORKSPACE/research" rev-parse HEAD)" = "$RESEARCH_HEAD"
cd "$GITHUB_WORKSPACE/source"
test "$(git rev-parse HEAD)" = "$SOURCE"
test "$(git rev-parse 'HEAD^{tree}')" = "$TREE"
test -z "$(git status --porcelain)"
test "$(git hash-object crate/Cargo.toml)" = a599530be8c133981bc3474c5673be41f62eb294
test "$(git hash-object crate/src/fauna.rs)" = 461730a378d20e69e0d78ab6e48170a1bc6fcd61
test "$(git hash-object crate/src/colonization.rs)" = 695fe9506cf8ba3e4e8432a974dd84552d6eec7e
test "$(git hash-object crate/src/species.rs)" = 84bdfd51f2ad7307cf785a3f632108f54eeaed4a
test "$(git hash-object .github/workflows/uz801-release.yml)" = 26267c49aa72e5fab9d9df69f7fe6de040e46ea1
test "$(sha256sum "$PREV/sand-natural-arrival-independent-factors-20261227.patch"|cut -d' ' -f1)" = "$OLD"
test "$(sha256sum "$P"|cut -d' ' -f1)" = "$NEW"
(cd "$PRIOR" && sha256sum --strict --check evidence.sha256)
test "$(sha256sum "$PRIOR/Cargo.lock"|cut -d' ' -f1)" = a70fee1f7582c1e1be6b099a11bc65d85bbaedac690da15b8034f067a23befdd
test "$(sha256sum "$PRIOR/candidate.wasm"|cut -d' ' -f1)" = "$STOCK"
test "$(sed -n '2p' "$PRIOR/source")" = "$SOURCE"
test "$(sed -n '3p' "$PRIOR/source")" = "$TREE"
cp "$PRIOR/Cargo.lock" crate/Cargo.lock
git apply --check "$PREV/sand-natural-arrival-independent-factors-20261227.patch"
git apply "$PREV/sand-natural-arrival-independent-factors-20261227.patch"
test "$(git hash-object crate/Cargo.toml)" = 54f529b781efc830172629ee66f3ee8288e9250b
test "$(git hash-object crate/src/fauna.rs)" = 1976336c765baf7fc16aeedbb44a1adb33a11907
test "$(git hash-object crate/src/colonization.rs)" = b84056316a330708e2950e86f94a319a962b16cd
git apply --check "$P";git apply "$P"
printf '%s\n' crate/Cargo.toml crate/src/colonization.rs crate/src/fauna.rs crate/src/species.rs | diff - <(git diff --name-only | LC_ALL=C sort)
test "$(git hash-object crate/Cargo.toml)" = a9b117dfb75706624d3783e1658df52dce378303
test "$(git hash-object crate/src/species.rs)" = f7f8ee550573b8fbf5f7630f9b29f6d897022d6e
test "$(git hash-object crate/src/fauna.rs)" = 1976336c765baf7fc16aeedbb44a1adb33a11907
test "$(git hash-object crate/src/colonization.rs)" = b84056316a330708e2950e86f94a319a962b16cd
test "$(git hash-object .github/workflows/uz801-release.yml)" = 26267c49aa72e5fab9d9df69f7fe6de040e46ea1
python3 - <<'PY'
import subprocess,tomllib
from pathlib import Path
before=tomllib.loads(subprocess.check_output(['git','show','HEAD:crate/Cargo.toml']).decode())
after=tomllib.loads(Path('crate/Cargo.toml').read_text())
for flag in ('natural-arrival-mite-real-food','natural-arrival-predator-reachable-prey','seed-canopy-open-side-clearance'):
 assert after['features'].pop(flag)==[]
assert before==after and after['features']['default']==['console_error_panic_hook']
PY
{
 printf 'source=%s\nsourceTree=%s\nresearchHead=%s\npreviousPatchSHA256=%s\ncanopyPatchSHA256=%s\nfactor=%s\n' "$SOURCE" "$TREE" "$RESEARCH_HEAD" "$OLD" "$NEW" "$FACTOR"
 rustc --version;wasm-pack --version;node --version;git diff --numstat
} >"$PROOF/provenance.txt"
cp "$P" "$PROOF/canopy.patch"
cp "$PREV/sand-natural-arrival-independent-factors-20261227.patch" "$PROOF/prior-mite.patch"
FAIL=0
run() {
 local label="$1"; shift
 local rc=0
 /usr/bin/time -v -o "$PROOF/$label.time" "$@" >"$PROOF/$label.log" 2>&1 || rc=$?
 printf '%s=%s\n' "$label" "$rc" >>"$PROOF/status.txt"
 if (( rc != 0 )); then FAIL=1; fi
 return "$rc"
}
export GITHUB_SHA="$SOURCE"
run native-suite cargo test --release --locked --manifest-path crate/Cargo.toml "${feature_args[@]}" --lib -- --show-output || :
run native-replay cargo test --release --locked --manifest-path crate/Cargo.toml "${feature_args[@]}" --lib native_replay -- --nocapture || :
if [[ "$FACTOR" == off ]]; then run native-history node tests/engine-replay.cjs --native "$PROOF/native-replay.log" || :;fi
if run wasm-pack wasm-pack build ./crate --target bundler --release --out-dir "$RUNNER_TEMP/canopy-pkg" -- --locked "${feature_args[@]}"; then
 mapfile -t wasm < <(find "$RUNNER_TEMP/canopy-pkg" -type f -name '*_bg.wasm')
 test "${#wasm[@]}" = 1
 cp "${wasm[0]}" "$PROOF/actual.wasm"
 export SAND_RESEARCH_WASM="$PROOF/actual.wasm"
 export EXPECT_WASM_SHA="$(sha256sum "$SAND_RESEARCH_WASM"|cut -d' ' -f1)"
 printf '%s\n' "$EXPECT_WASM_SHA" >"$PROOF/wasm.sha256"
 run paired-replay node "$PREV/sand-natural-arrival-factor-paired-replay-20261227.cjs" "$SAND_RESEARCH_WASM" "$PROOF/native-replay.log" || :
 run historical-replay node tests/engine-replay.cjs "$SAND_RESEARCH_WASM" "$PROOF/native-replay.log" || :
 run mineral-ledger node tests/mineral-ledger.cjs "$SAND_RESEARCH_WASM" || :
 run grass-stage node tests/grass-stage-census.cjs "$SAND_RESEARCH_WASM" || :
 run straight-material node tests/straight-material.cjs "$SAND_RESEARCH_WASM" || :
 run forest-native-wasm node tests/forest-parity.cjs "$SAND_RESEARCH_WASM" "$PROOF/native-suite.log" || :
 run actual-physical node "$R/sand-seed-canopy-factor-controlled-20261227.cjs" "$FACTOR" || :
fi
cmp crate/Cargo.lock "$PRIOR/Cargo.lock"
printf 'research_result_only=yes\ndeployment=no\nlong_field_on_Dot_after_build_only=yes\nformal_release=no\n' >>"$PROOF/provenance.txt"
exit "$FAIL"
