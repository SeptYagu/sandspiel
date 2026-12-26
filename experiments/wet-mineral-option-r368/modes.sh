#!/usr/bin/env bash
set -euo pipefail
lab=.r368-proof/experiments/wet-mineral-option-r368
src=c8f95daf39529e4aff8b2fc4aff9372fa21c1f6c
base=db333fad04a055d9d995c3e59c3b69c82de229b1
tree=06f9abc0af943b02e08a55f6c5d8065311787148
mkdir -p proof
test "$GITHUB_REPOSITORY" = SeptYagu/sandspiel;test "$GITHUB_REF" = refs/heads/dot/test-visible-seed-own-water-r292
test "$(git rev-parse HEAD)" = "$src";test "$(git rev-parse HEAD^)" = "$base";test "$(git rev-parse 'HEAD^{tree}')" = "$tree";test "$(git -C .r368-proof rev-parse HEAD)" = "$GITHUB_SHA"
printf '%s\n' crate/Cargo.toml crate/src/replay.rs crate/src/scenarios.rs crate/src/soil.rs | diff - <(git diff --name-only HEAD^ HEAD|LC_ALL=C sort)
test "$(git hash-object crate/Cargo.toml)" = 38449e5b3a17a5a0688756c517f0ef9e05b23da3
test "$(git hash-object crate/src/soil.rs)" = 79fa6f88ab8e722b0b9087b2265b001ea9d00ffa
test "$(git hash-object crate/src/replay.rs)" = 3ba680cf4bb886159f7c2b0e31b883e7a76fcc74
test "$(git hash-object crate/src/scenarios.rs)" = 6a6e5f0d65546c97f2bd18b127408f35a0d01c5f
test "$(git hash-object .github/workflows/uz801-release.yml)" = 26267c49aa72e5fab9d9df69f7fe6de040e46ea1
printf '%s\n' "$GITHUB_SHA" "$src" "$tree" "$base" >proof/source
(cd prior && sha256sum --strict --check evidence.sha256)
(cd old-modes && sha256sum --strict --check evidence.sha256)
(cd verified-modes && sha256sum --strict --check evidence.sha256)
test "$(sha256sum prior/evidence.sha256|cut -d' ' -f1)" = f37c8b177dad282cd1938ca27d3931c2f1a15eda017e436d1013dd02e61fd85a
test "$(sha256sum old-modes/evidence.sha256|cut -d' ' -f1)" = 061c155292708f58a17ef51dd732f5d29fe1e0bffb0c556d04d19dc30aab6b6b
test "$(sha256sum verified-modes/summary.json|cut -d' ' -f1)" = 0f1edb48c8be223ef5ad5b6d0781855f012a97989b3cdbc904df912dd20fa9b2
test "$(sed -n '2p' prior/source)" = 876c2b07183b7ec603aeaa2df254afd6cce87a31
test "$(sed -n '2p' old-modes/source)" = 9e82b34603d8d1a3c6c59276a8072363b79a1c71
test "$(sha256sum prior/Cargo.lock|cut -d' ' -f1)" = a70fee1f7582c1e1be6b099a11bc65d85bbaedac690da15b8034f067a23befdd
cmp prior/Cargo.lock old-modes/Cargo.lock
cp prior/Cargo.lock crate/Cargo.lock;cp crate/Cargo.lock crate/Cargo.toml crate/src/soil.rs crate/src/replay.rs crate/src/scenarios.rs proof/
rustc --version >proof/rustc.txt;cmp prior/rustc.txt proof/rustc.txt
wasm-pack --version >proof/wasm-pack.txt;cmp prior/wasm-pack.txt proof/wasm-pack.txt
git show HEAD^:crate/Cargo.toml >proof/base-Cargo.toml
git show HEAD^:crate/src/replay.rs >proof/base-replay.rs
git show HEAD^:crate/src/scenarios.rs >proof/base-scenarios.rs
for n in lib.rs botany.rs fauna.rs lifetime.rs;do cmp "crate/src/$n" "prior/$n";cp "crate/src/$n" proof/;done
python3 - <<'PY'
import tomllib
a=tomllib.load(open('proof/base-Cargo.toml','rb'));b=tomllib.load(open('crate/Cargo.toml','rb'));n='soil-wet-upward-mineral';assert b['features'][n]==[] and n not in b['features']['default'];assert {k:v for k,v in b['features'].items()if k!=n}==a['features']
PY
# Build the exact final source mode, not the already retained previous ON
# artifact. The full new native mode must actually pass its own intentional
# physical pins and original other tests. No old field or direct full tick
# replay: equivalence to the already sealed ON executable/mode proof is checked.
wasm-pack build ./crate --target bundler --release --out-dir "$RUNNER_TEMP/r368-on" -- --features soil-wet-upward-mineral >proof/on-wasm-build.log 2>&1
shopt -s nullglob;w=("$RUNNER_TEMP/r368-on/"*_bg.wasm);test "${#w[@]}" = 1;cp "${w[0]}" proof/on.wasm
cargo test --release --locked --manifest-path crate/Cargo.toml --lib --features soil-wet-upward-mineral -- --show-output --test-threads=1 >proof/on-native-full.log 2>&1 || { tail -100 proof/on-native-full.log;exit 1; }
grep -Fq 'test result: ok. 204 passed; 0 failed; 22 ignored' proof/on-native-full.log
grep -Fq 'R368_WET_MINERAL_DROUGHT actualWaterRows=2 peak=74 remaining=38 totalMaterialChecks=3601' proof/on-native-full.log
grep -Fq 'R368_WET_MINERAL_DROUGHT actualWaterRows=0 peak=0 remaining=0 totalMaterialChecks=3601' proof/on-native-full.log
grep -Fq 'R355_OPTIONAL_WET_MINERAL_MODE enabled=true cases=480 eligible=160 unchanged=320 real_transfers=192 real_root_uptakes=32' proof/on-native-full.log
cmp crate/Cargo.lock proof/Cargo.lock;test -z "$(git diff --name-only)"
node .r368-proof/experiments/wet-mineral-option-r362/on-parity.cjs proof/on.wasm proof/on-native-full.log >proof/on-actual-parity.json
python3 "$lab/on-proof.py"
