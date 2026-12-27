#!/usr/bin/env bash
# Inactive proposal: run only if the existing research workflow is explicitly
# activated on its existing branch. No deployment, no production credentials.
set -euo pipefail
FACTOR="${1:?factor}"
case "$FACTOR" in
 off) feature_args=();;
 mite) feature_args=(--features natural-arrival-mite-real-food);;
 prey) feature_args=(--features natural-arrival-predator-reachable-prey);;
 both) feature_args=(--features natural-arrival-mite-real-food,natural-arrival-predator-reachable-prey);;
 *) exit 2;;
esac
SOURCE=b72407973f07b6cbf9f27c7c98d2657ae0729b01
TREE=97eb4c1a6122f6d29b3f6d3ec4472ee50c5881e9
PATCH=94f9c9c6293b451e1ec9cffb44723e30e110d5845f29f98651cd7375cd95625e
STOCK=87c818e03d87c709eb87b3eeb3b474c7579de770cd76b3e88d8b4858f950744d
PROOF="$GITHUB_WORKSPACE/proof"
PRIOR="$GITHUB_WORKSPACE/prior-v330"
R="$GITHUB_WORKSPACE/research/experiments/natural-food-chain-arrival-map03-20261227"
P="$R/sand-natural-arrival-independent-factors-20261227.patch"
mkdir -p "$PROOF"
test "$GITHUB_REPOSITORY" = SeptYagu/sandspiel
test "$GITHUB_REF" = refs/heads/dot/test-visible-seed-own-water-r292
test "$(git -C "$GITHUB_WORKSPACE/research" rev-parse HEAD)" = "$GITHUB_SHA"
cd "$GITHUB_WORKSPACE/source"
test "$(git rev-parse HEAD)" = "$SOURCE"
test "$(git rev-parse 'HEAD^{tree}')" = "$TREE"
test -z "$(git status --porcelain)"
test "$(git hash-object crate/Cargo.toml)" = a599530be8c133981bc3474c5673be41f62eb294
test "$(git hash-object crate/src/fauna.rs)" = 461730a378d20e69e0d78ab6e48170a1bc6fcd61
test "$(git hash-object crate/src/colonization.rs)" = 695fe9506cf8ba3e4e8432a974dd84552d6eec7e
test "$(git hash-object .github/workflows/uz801-release.yml)" = 26267c49aa72e5fab9d9df69f7fe6de040e46ea1
test "$(sha256sum "$P"|cut -d' ' -f1)" = "$PATCH"
(cd "$PRIOR" && sha256sum --strict --check evidence.sha256)
test "$(sha256sum "$PRIOR/Cargo.lock"|cut -d' ' -f1)" = a70fee1f7582c1e1be6b099a11bc65d85bbaedac690da15b8034f067a23befdd
test "$(sha256sum "$PRIOR/candidate.wasm"|cut -d' ' -f1)" = "$STOCK"
test "$(sed -n '2p' "$PRIOR/source")" = "$SOURCE"
test "$(sed -n '3p' "$PRIOR/source")" = "$TREE"
cp "$PRIOR/Cargo.lock" crate/Cargo.lock
git apply --check "$P"
git apply "$P"
printf '%s\n' crate/Cargo.toml crate/src/colonization.rs crate/src/fauna.rs | diff - <(git diff --name-only | LC_ALL=C sort)
test "$(git hash-object crate/Cargo.toml)" = 54f529b781efc830172629ee66f3ee8288e9250b
test "$(git hash-object crate/src/fauna.rs)" = 1976336c765baf7fc16aeedbb44a1adb33a11907
test "$(git hash-object crate/src/colonization.rs)" = b84056316a330708e2950e86f94a319a962b16cd
test "$(git hash-object .github/workflows/uz801-release.yml)" = 26267c49aa72e5fab9d9df69f7fe6de040e46ea1
python3 - <<'PY'
import subprocess,tomllib
from pathlib import Path
before=tomllib.loads(subprocess.check_output(['git','show','HEAD:crate/Cargo.toml']).decode())
after=tomllib.loads(Path('crate/Cargo.toml').read_text())
for flag in ('natural-arrival-mite-real-food','natural-arrival-predator-reachable-prey'):
 assert after['features'].pop(flag)==[]
assert before==after and after['features']['default']==['console_error_panic_hook']
PY
{
 printf 'source=%s\nsourceTree=%s\nresearchHead=%s\npatchSHA256=%s\nfactor=%s\n' "$SOURCE" "$TREE" "$GITHUB_SHA" "$PATCH" "$FACTOR"
 rustc --version
 wasm-pack --version
 node --version
 git diff --numstat
} >"$PROOF/provenance.txt"
cp "$P" "$PROOF/candidate.patch"
# Capture each independent actual result even if a previous gate fails.
# Failure is not a reason to discard positive/negative research evidence.
FAIL=0
run() {
 local label="$1"; shift
 local rc=0
 /usr/bin/time -v -o "$PROOF/$label.time" "$@" >"$PROOF/$label.log" 2>&1 || rc=$?
 printf '%s=%s\n' "$label" "$rc" >>"$PROOF/status.txt"
 if (( rc != 0 )); then FAIL=1; fi
 return "$rc"
}
# Same exact source pin for existing build identity helper; the real research
# head is separately recorded and immutable. Nothing is built locally on Dot.
export GITHUB_SHA="$SOURCE"
run native-suite cargo test --release --locked --manifest-path crate/Cargo.toml "${feature_args[@]}" --lib -- --show-output || :
run native-replay cargo test --release --locked --manifest-path crate/Cargo.toml "${feature_args[@]}" --lib native_replay -- --nocapture || :
if [[ "$FACTOR" == off ]]; then
 run native-history node tests/engine-replay.cjs --native "$PROOF/native-replay.log" || :
fi
if run wasm-pack wasm-pack build ./crate --target bundler --release --out-dir "$RUNNER_TEMP/factor-pkg" -- --locked "${feature_args[@]}"; then
 mapfile -t wasm < <(find "$RUNNER_TEMP/factor-pkg" -type f -name '*_bg.wasm')
 test "${#wasm[@]}" = 1
 cp "${wasm[0]}" "$PROOF/actual.wasm"
 export SAND_RESEARCH_WASM="$PROOF/actual.wasm"
 export EXPECT_WASM_SHA="$(sha256sum "$SAND_RESEARCH_WASM"|cut -d' ' -f1)"
 export ARRIVAL_FACTOR="$FACTOR"
 printf '%s\n' "$EXPECT_WASM_SHA" >"$PROOF/wasm.sha256"
 run paired-replay node "$R/sand-natural-arrival-factor-paired-replay-20261227.cjs" "$SAND_RESEARCH_WASM" "$PROOF/native-replay.log" || :
 # Original historical whole-engine script is never changed. In an ON
 # research arm its state-pin difference is evidence, not a new baseline.
 run historical-replay node tests/engine-replay.cjs "$SAND_RESEARCH_WASM" "$PROOF/native-replay.log" || :
 run mineral-ledger node tests/mineral-ledger.cjs "$SAND_RESEARCH_WASM" || :
 run grass-stage node tests/grass-stage-census.cjs "$SAND_RESEARCH_WASM" || :
 run straight-material node tests/straight-material.cjs "$SAND_RESEARCH_WASM" || :
 run forest-native-wasm node tests/forest-parity.cjs "$SAND_RESEARCH_WASM" "$PROOF/native-suite.log" || :
 run controlled node "$R/sand-natural-arrival-factor-controlled-20261227.cjs" || :
 for case in grass-300 wet-450 fungal-300 fungal-450; do
  run "field-$case" node "$R/sand-natural-arrival-factor-fields-20261227.cjs" "$case" || :
 done
 if [[ "$FACTOR" == off ]]; then
  printf 'built=%s\nstock=%s\n' "$EXPECT_WASM_SHA" "$STOCK" >"$PROOF/stock-digests.txt"
  SAND_RESEARCH_WASM="$PRIOR/candidate.wasm" EXPECT_WASM_SHA="$STOCK" run stock-wet-450 node "$R/sand-natural-arrival-factor-fields-20261227.cjs" wet-450 || :
 fi
fi
cmp crate/Cargo.lock "$PRIOR/Cargo.lock"
printf 'research_result_only=yes\ndeployment=no\nformal_release=no\n' >>"$PROOF/provenance.txt"
# Intentionally nonzero if any original/native check fails. The compare
# job still archives all resulting data and labels historic drift honestly.
exit "$FAIL"
