#!/usr/bin/env bash
# Inactive proposal; use exact existing-run WASM, repair native test context only.
set -euo pipefail
FACTOR="${1:?factor}"
case "$FACTOR" in
 off) features=(); wasmsha=c1335bce5208a1a02fd7f1807224d2fa306fa51a513f0297cf6a9cefc4faea1f;;
 canopy) features=(--features seed-canopy-open-side-clearance); wasmsha=7f786021258080245c8f04e43677c5680df26b83d8f2c811e701c025f32818d7;;
 both) features=(--features natural-arrival-mite-real-food,seed-canopy-open-side-clearance); wasmsha=f5c6b41af674a9aa5ee25de969ff2e299105b199b76174b42dbbc77d38a5fee7;;
 *) exit 2;;
esac
SOURCE=b72407973f07b6cbf9f27c7c98d2657ae0729b01
TREE=97eb4c1a6122f6d29b3f6d3ec4472ee50c5881e9
PREVIOUS=4f8aa646786e8e5edbd061223bb586cfa530f854
PROOF="$GITHUB_WORKSPACE/proof"
LOCK="$GITHUB_WORKSPACE/prior-v330"
RUN107="$GITHUB_WORKSPACE/previous-factor"
R="$GITHUB_WORKSPACE/research"
OLD="$R/experiments/natural-food-chain-arrival-map03-20261227/sand-natural-arrival-independent-factors-20261227.patch"
CANOPY="$R/experiments/seed-canopy-side-real-evidence-20261227/sand-seed-canopy-side-followon-candidate-20261227.patch"
TEST="$R/experiments/seed-canopy-run107-actual-evidence-20261227/sand-canopy-run107-test-context-repair-20261227.patch"
mkdir -p "$PROOF"
test "$GITHUB_REPOSITORY" = SeptYagu/sandspiel
test "$GITHUB_REF" = refs/heads/dot/test-visible-seed-own-water-r292
test "$(git -C "$R" rev-parse HEAD)" = "$GITHUB_SHA"
cd "$GITHUB_WORKSPACE/source"
test "$(git rev-parse HEAD)" = "$SOURCE";test "$(git rev-parse HEAD^{tree})" = "$TREE"
test -z "$(git status --porcelain)"
test "$(git hash-object .github/workflows/uz801-release.yml)" = 26267c49aa72e5fab9d9df69f7fe6de040e46ea1
test "$(sha256sum "$OLD"|cut -d' ' -f1)" = 94f9c9c6293b451e1ec9cffb44723e30e110d5845f29f98651cd7375cd95625e
test "$(sha256sum "$CANOPY"|cut -d' ' -f1)" = 8f129876bbc7ab3a374c1cd25c24713787d2d40430de30e43939739154751b97
test "$(sha256sum "$TEST"|cut -d' ' -f1)" = 520155e06485d6aa45d07967596a26e81b761885646c96d68ff5382d163648c2
(cd "$LOCK" && sha256sum --strict --check evidence.sha256)
test "$(sha256sum "$LOCK/Cargo.lock"|cut -d' ' -f1)" = a70fee1f7582c1e1be6b099a11bc65d85bbaedac690da15b8034f067a23befdd
test "$(sha256sum "$LOCK/candidate.wasm"|cut -d' ' -f1)" = 87c818e03d87c709eb87b3eeb3b474c7579de770cd76b3e88d8b4858f950744d
test "$(sed -n '2p' "$LOCK/source")" = "$SOURCE";test "$(sed -n '3p' "$LOCK/source")" = "$TREE"
(cd "$RUN107" && sha256sum --strict --check evidence.sha256)
test "$(sha256sum "$RUN107/actual.wasm"|cut -d' ' -f1)" = "$wasmsha"
test "$(cat "$RUN107/wasm.sha256")" = "$wasmsha"
grep -Fx "source=$SOURCE" "$RUN107/provenance.txt";grep -Fx "sourceTree=$TREE" "$RUN107/provenance.txt";grep -Fx "researchHead=$PREVIOUS" "$RUN107/provenance.txt";grep -Fx "factor=$FACTOR" "$RUN107/provenance.txt"
grep -Fx 'native-replay=0' "$RUN107/status.txt";grep -Fx 'paired-replay=0' "$RUN107/status.txt";grep -Fx 'historical-replay=0' "$RUN107/status.txt";grep -Fx 'mineral-ledger=0' "$RUN107/status.txt";grep -Fx 'grass-stage=0' "$RUN107/status.txt";grep -Fx 'straight-material=0' "$RUN107/status.txt";grep -Fx 'actual-physical=0' "$RUN107/status.txt"
cp "$LOCK/Cargo.lock" crate/Cargo.lock
git apply --check "$OLD";git apply "$OLD"
git apply --check "$CANOPY";git apply "$CANOPY"
test "$(git hash-object crate/src/species.rs)" = f7f8ee550573b8fbf5f7630f9b29f6d897022d6e
test "$(git hash-object crate/src/scenarios.rs)" = 6a6e5f0d65546c97f2bd18b127408f35a0d01c5f
git apply --check "$TEST";git apply "$TEST"
printf '%s\n' crate/Cargo.toml crate/src/colonization.rs crate/src/fauna.rs crate/src/scenarios.rs crate/src/species.rs | diff - <(git diff --name-only | LC_ALL=C sort)
test "$(git hash-object crate/Cargo.toml)" = a9b117dfb75706624d3783e1658df52dce378303
test "$(git hash-object crate/src/fauna.rs)" = 1976336c765baf7fc16aeedbb44a1adb33a11907
test "$(git hash-object crate/src/colonization.rs)" = b84056316a330708e2950e86f94a319a962b16cd
test "$(git hash-object crate/src/species.rs)" = 580051e0590efd366a113cb4c273761015d9b777
test "$(git hash-object crate/src/scenarios.rs)" = 888e9c8bad806986260119b727f35506bf53cad0
test "$(git hash-object .github/workflows/uz801-release.yml)" = 26267c49aa72e5fab9d9df69f7fe6de040e46ea1
{
 printf 'source=%s\nsourceTree=%s\nresearchHead=%s\npreviousRun=52099308083\npreviousHead=%s\npreviousActualWasmSHA256=%s\nfactor=%s\n' "$SOURCE" "$TREE" "$GITHUB_SHA" "$PREVIOUS" "$wasmsha" "$FACTOR"
 printf 'testContextPatchSHA256=520155e06485d6aa45d07967596a26e81b761885646c96d68ff5382d163648c2\n'
 rustc --version;node --version;git diff --numstat
 printf 'no_new_WASM_build=true\nprior_exact_actual_WASM_used=true\nproduction_source_change_from_run107=false\nformal_release=false\ndeployment=false\n'
} >"$PROOF/provenance.txt"
cp "$RUN107/status.txt" "$PROOF/run107-status.txt"
cp "$RUN107/evidence.sha256" "$PROOF/run107-evidence.sha256"
cp "$TEST" "$PROOF/test-context.patch"
FAIL=0
run(){
 local label="$1";shift;local rc=0
 /usr/bin/time -v -o "$PROOF/$label.time" "$@" >"$PROOF/$label.log" 2>&1 || rc=$?
 printf '%s=%s\n' "$label" "$rc" >>"$PROOF/status.txt"
 if ((rc!=0));then FAIL=1;fi
}
export GITHUB_SHA="$SOURCE"
run native-suite cargo test --release --locked --manifest-path crate/Cargo.toml "${features[@]}" --lib -- --show-output
run forest-native-wasm node tests/forest-parity.cjs "$RUN107/actual.wasm" "$PROOF/native-suite.log"
cmp crate/Cargo.lock "$LOCK/Cargo.lock"
if [[ "$FACTOR" == off ]]; then move=0;else move=5;fi
if ! grep -Fx "ACTUAL_CANOPY_OPEN_SIDE_OPTION cases=11 side_transfers=$move native_single_claim_preserved=true material_lineage_heat_rng_preserved=true" "$PROOF/native-suite.log";then FAIL=1;fi
if ! grep -F 'FOREST_PARITY matched all 36 snapshots' "$PROOF/forest-native-wasm.log";then FAIL=1;fi
exit "$FAIL"
