#!/usr/bin/env bash
# Inactive proposal: non-publishing eligibility of the three-file standalone candidate.
set -euo pipefail
FACTOR="${1:?factor}"
case "$FACTOR" in
 off) FEATURE=(); previous=c1335bce5208a1a02fd7f1807224d2fa306fa51a513f0297cf6a9cefc4faea1f;;
 canopy) FEATURE=(--features seed-canopy-open-side-clearance); previous=7f786021258080245c8f04e43677c5680df26b83d8f2c811e701c025f32818d7;;
 *) exit 2;;
esac
SOURCE=b72407973f07b6cbf9f27c7c98d2657ae0729b01
SOURCE_TREE=97eb4c1a6122f6d29b3f6d3ec4472ee50c5881e9
PATCH_SHA=ca515a2dd356549df24dc0d5871ea24aad0897bd6453409ea7d87b2ea3a9eb32
R="$GITHUB_WORKSPACE/research"
PROOF="$GITHUB_WORKSPACE/proof"
LOCK="$GITHUB_WORKSPACE/prior-v330"
PRIOR="$GITHUB_WORKSPACE/run107-factor"
OLD="$R/experiments/natural-food-chain-arrival-map03-20261227"
C="$R/experiments/seed-canopy-side-real-evidence-20261227"
P="$R/experiments/seed-canopy-formal-qualification-20261227/sand-canopy-formal-standalone-candidate-20261227.patch"
mkdir -p "$PROOF"
test "$GITHUB_REPOSITORY" = SeptYagu/sandspiel
test "$GITHUB_REF" = refs/heads/dot/test-visible-seed-own-water-r292
test "$(git -C "$R" rev-parse HEAD)" = "$GITHUB_SHA"
cd "$GITHUB_WORKSPACE/source"
test "$(git rev-parse HEAD)" = "$SOURCE"
test "$(git rev-parse 'HEAD^{tree}')" = "$SOURCE_TREE"
test -z "$(git status --porcelain)"
test "$(git hash-object .github/workflows/uz801-release.yml)" = 26267c49aa72e5fab9d9df69f7fe6de040e46ea1
test "$(git hash-object crate/Cargo.toml)" = a599530be8c133981bc3474c5673be41f62eb294
test "$(git hash-object crate/src/species.rs)" = 84bdfd51f2ad7307cf785a3f632108f54eeaed4a
test "$(git hash-object crate/src/scenarios.rs)" = 6a6e5f0d65546c97f2bd18b127408f35a0d01c5f
test "$(git hash-object crate/src/fauna.rs)" = 461730a378d20e69e0d78ab6e48170a1bc6fcd61
test "$(git hash-object crate/src/colonization.rs)" = 695fe9506cf8ba3e4e8432a974dd84552d6eec7e
test "$(sha256sum "$P"|cut -d' ' -f1)" = "$PATCH_SHA"
(cd "$LOCK" && sha256sum --strict --check evidence.sha256)
test "$(sha256sum "$LOCK/Cargo.lock"|cut -d' ' -f1)" = a70fee1f7582c1e1be6b099a11bc65d85bbaedac690da15b8034f067a23befdd
test "$(sha256sum "$LOCK/candidate.wasm"|cut -d' ' -f1)" = 87c818e03d87c709eb87b3eeb3b474c7579de770cd76b3e88d8b4858f950744d
test "$(sed -n '2p' "$LOCK/source")" = "$SOURCE";test "$(sed -n '3p' "$LOCK/source")" = "$SOURCE_TREE"
(cd "$PRIOR" && sha256sum --strict --check evidence.sha256)
test "$(sha256sum "$PRIOR/actual.wasm"|cut -d' ' -f1)" = "$previous"
grep -Fx 'researchHead=4f8aa646786e8e5edbd061223bb586cfa530f854' "$PRIOR/provenance.txt"
grep -Fx "factor=$FACTOR" "$PRIOR/provenance.txt"
grep -Fx 'actual-physical=0' "$PRIOR/status.txt"
cp "$LOCK/Cargo.lock" crate/Cargo.lock
git apply --check "$P";git apply "$P"
printf '%s\n' crate/Cargo.toml crate/src/scenarios.rs crate/src/species.rs | diff - <(git diff --name-only | LC_ALL=C sort)
test "$(git hash-object crate/Cargo.toml)" = 4813e7196b77c39287848f8b58cde6cc42187a5c
test "$(git hash-object crate/src/species.rs)" = 580051e0590efd366a113cb4c273761015d9b777
test "$(git hash-object crate/src/scenarios.rs)" = 888e9c8bad806986260119b727f35506bf53cad0
test "$(git hash-object crate/src/fauna.rs)" = 461730a378d20e69e0d78ab6e48170a1bc6fcd61
test "$(git hash-object crate/src/colonization.rs)" = 695fe9506cf8ba3e4e8432a974dd84552d6eec7e
test "$(git hash-object .github/workflows/uz801-release.yml)" = 26267c49aa72e5fab9d9df69f7fe6de040e46ea1
python3 - <<'PY'
import subprocess,tomllib
from pathlib import Path
before=tomllib.loads(subprocess.check_output(['git','show','HEAD:crate/Cargo.toml']).decode())
after=tomllib.loads(Path('crate/Cargo.toml').read_text())
assert after['features'].pop('seed-canopy-open-side-clearance')==[]
assert before==after and after['features']['default']==['console_error_panic_hook']
PY
git add -- crate/Cargo.toml crate/src/scenarios.rs crate/src/species.rs
CANDIDATE_TREE="$(git write-tree)"
test "$CANDIDATE_TREE" = e6386a067e9278e6003db3cae6fdd68275d360b6
{
 printf 'source=%s\nsourceTree=%s\nresearchHead=%s\nstandalonePatchSHA256=%s\nstandaloneCandidateTree=%s\nfactor=%s\npreviousActualWasmSHA256=%s\n' "$SOURCE" "$SOURCE_TREE" "$GITHUB_SHA" "$PATCH_SHA" "$CANDIDATE_TREE" "$FACTOR" "$previous"
 rustc --version;wasm-pack --version;node --version;git diff --cached --numstat
 printf 'formalRelease=no\ndeployment=no\npreviousExperimentalNaturalArrivalFlagsExcluded=yes\ndefaultChanged=no\n'
} > "$PROOF/provenance.txt"
cp "$P" "$PROOF/standalone.patch"
FAIL=0
run(){
 local label="$1";shift;local rc=0
 /usr/bin/time -v -o "$PROOF/$label.time" "$@" >"$PROOF/$label.log" 2>&1 || rc=$?
 printf '%s=%s\n' "$label" "$rc" >>"$PROOF/status.txt"
 if ((rc!=0));then FAIL=1;fi
 return "$rc"
}
# Existing pinned replay fixtures refer to their original reviewed source base;
# provenance separately records the exact modified candidate tree.
export GITHUB_SHA="$SOURCE"
run native-suite cargo test --release --locked --manifest-path crate/Cargo.toml "${FEATURE[@]}" --lib -- --show-output || :
run native-replay cargo test --release --locked --manifest-path crate/Cargo.toml "${FEATURE[@]}" --lib native_replay -- --nocapture || :
if [[ "$FACTOR" == off ]];then
 run native-history node tests/engine-replay.cjs --native "$PROOF/native-replay.log" || :
 # The shared helper's signature changed; prove the already existing independent
 # Seed-over-Seed option still compiles and passes its own original 11 controls.
 run old-seed-side-native cargo test --release --locked --manifest-path crate/Cargo.toml --features seed-open-side-clearance --lib actual_ordinary_seed_open_side_option_preserves_real_material_and_identity -- --nocapture || :
 run combined-side-native cargo test --release --locked --manifest-path crate/Cargo.toml --features seed-open-side-clearance,seed-canopy-open-side-clearance --lib open_side -- --nocapture || :
fi
if run wasm-pack wasm-pack build ./crate --target bundler --release --out-dir "$RUNNER_TEMP/standalone-pkg" -- --locked "${FEATURE[@]}";then
 mapfile -t ws < <(find "$RUNNER_TEMP/standalone-pkg" -type f -name '*_bg.wasm')
 test "${#ws[@]}" = 1
 cp "${ws[0]}" "$PROOF/actual.wasm"
 export SAND_RESEARCH_WASM="$PROOF/actual.wasm";export EXPECT_WASM_SHA="$(sha256sum "$SAND_RESEARCH_WASM"|cut -d' ' -f1)"
 printf '%s\n' "$EXPECT_WASM_SHA" >"$PROOF/wasm.sha256"
 run paired-replay node "$OLD/sand-natural-arrival-factor-paired-replay-20261227.cjs" "$SAND_RESEARCH_WASM" "$PROOF/native-replay.log" || :
 run historical-replay node tests/engine-replay.cjs "$SAND_RESEARCH_WASM" "$PROOF/native-replay.log" || :
 run mineral-ledger node tests/mineral-ledger.cjs "$SAND_RESEARCH_WASM" || :
 run grass-stage node tests/grass-stage-census.cjs "$SAND_RESEARCH_WASM" || :
 run straight-material node tests/straight-material.cjs "$SAND_RESEARCH_WASM" || :
 run forest-native-wasm node tests/forest-parity.cjs "$SAND_RESEARCH_WASM" "$PROOF/native-suite.log" || :
 # Reuse the complete verified original actual physical data if and only if the newly produced bytes match.
 if [[ "$EXPECT_WASM_SHA" == "$previous" ]];then
  printf 'exact_previous_WASM_and_verified_manifest=%s; physical data reused, not rerun\n' "$previous" >"$PROOF/physical-reuse.txt"
  cp "$PRIOR/actual-physical.log" "$PROOF/actual-physical.log"
 else
  run actual-physical node "$C/sand-seed-canopy-factor-controlled-20261227.cjs" "$FACTOR" || :
 fi
 run physical-compare python3 - "$PRIOR/actual-physical.log" "$PROOF/actual-physical.log" <<'PY' || :
import json,sys
def rows(p):
 r=[json.loads(x) for x in open(p)]
 assert len(r)==8
 for row in r:
  row.pop('wasmSha256');assert len(row['completeActualRows'])==256
 return r
x,y=map(rows,sys.argv[1:]);assert x==y
print('2048 actual controlled cases exact older reference, all rows and RNG, same arm')
PY
fi
cmp crate/Cargo.lock "$LOCK/Cargo.lock"
# Targeted world/save format and deterministic observations are checked here;
# complete unchanged formal build/frontend/scalar/browser/LIFE gates run only
# when root authorizes the legitimate formal source release.
run save-and-observations bash -c 'node tests/worldgen.mjs && node tests/world-opening-season.mjs && node tests/random-checkpoint.mjs && node tests/age-checkpoint.mjs && node tests/shared-bed-format.mjs && node tests/recovery-format.mjs && node tests/world-backup.mjs && node tests/grass-seed-birth-observation.mjs && node tests/grass-reproduction-csv.mjs && node tests/animal-event-csv.mjs' || :
exit "$FAIL"
