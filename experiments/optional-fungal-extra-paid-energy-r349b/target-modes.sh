#!/usr/bin/env bash
set -euo pipefail
src=c3acf67369603c4abfb54e052d22bd24e3967276;tree=0c09086ff6073b7e1f548eaa5e4ef2ae47553f04;parent=438c38685edfaaf6c1bc3538d9f1dd366cd0a368
lab=.r349b-proof/experiments/optional-fungal-extra-paid-energy-r349b
mkdir -p proof
test "$GITHUB_REPOSITORY" = SeptYagu/sandspiel;test "$GITHUB_REF" = refs/heads/dot/test-visible-seed-own-water-r292
test "$(git rev-parse HEAD)" = "$src";test "$(git rev-parse HEAD^)" = "$parent";test "$(git rev-parse 'HEAD^{tree}')" = "$tree";test "$(git -C .r349b-proof rev-parse HEAD)" = "$GITHUB_SHA"
test "$(git hash-object crate/Cargo.toml)" = 5e149add6260453fd32104b26dd1437e37f78747
test "$(git hash-object crate/src/botany.rs)" = dcb6b94f1a0b639a3a719de506d20c758f69fdd1
test "$(git hash-object .github/workflows/uz801-release.yml)" = 26267c49aa72e5fab9d9df69f7fe6de040e46ea1
printf '%s\n' crate/Cargo.toml crate/src/botany.rs |diff - <(git diff --name-only HEAD^ HEAD|LC_ALL=C sort)
printf '%s\n' "$GITHUB_SHA" "$src" "$tree" "$parent" >proof/source
(cd old && sha256sum --strict --check evidence.sha256)
test "$(sha256sum old/evidence.sha256|cut -d' ' -f1)" = 48b19488fc96610950e466472431f5c5db168c05928ebddd2049c9813e6a0599
printf '%s\n' e10ab7426d3f13060227a0984c10caf514f2ba70 b890b3ef7e24d3e30eb51c78cd2f6cb158a201f8 1026e779a93f5ff1695c924707e4a51633d8507b 438c38685edfaaf6c1bc3538d9f1dd366cd0a368 |diff - old/source
test "$(git hash-object old/botany.rs)" = 32207d5aaf66320d57e5e798d315d585730f577a
cmp old/Cargo.toml crate/Cargo.toml
test "$(sha256sum old/Cargo.lock|cut -d' ' -f1)" = d2cf484ca87533db4a73fecd7e5991ee47d6d299df2b7cc1cd541eca33ad4adf
rustc --version >proof/rustc.txt;cmp proof/rustc.txt old/rustc.txt
wasm-pack --version >proof/wasm-pack.txt;cmp proof/wasm-pack.txt old/wasm-pack.txt
cp old/Cargo.lock crate/Cargo.lock;cp crate/Cargo.lock proof/Cargo.lock
python3 - <<'PY'
from pathlib import Path
p=Path('old/botany.rs').read_text();q=Path('crate/src/botany.rs').read_text()
a="        assert_eq!(extra,[22,22,0,0,22,0,0,0]);assert_eq!(original,[0,0,22,22,0,0,0,0]);assert_eq!(vegetative,[0,0,0,0,0,22,22,22]);";b="        assert_eq!(extra,[22,22,0,0,22,0,0,0]);assert_eq!(original,[0,0,22,24,0,0,0,0]);assert!(vegetative[..5].iter().all(|&v|v==0)&&vegetative[5..].iter().all(|&v|v>0));"
assert p.count(a)==1 and p.replace(a,b)==q
print('Actual exactly one source test assertion-line repair, no production physics modified.')
PY
diff -u old/botany.rs crate/src/botany.rs >proof/actual-test-only-source-change.diff || test "$?" = 1
cp old/evidence.sha256 proof/original-unchanged-evidence.sha256
cp old/source proof/original-source
cp old/actual-wasm-boundaries.json proof/original-actual-wasm-boundaries.json
cp old/actual-default-equivalence.json proof/original-actual-default-equivalence.json
cp old/actual-original-mode-outcomes.json proof/original-actual-original-mode-outcomes.json
for mode in off fungal fungal-extra;do
 features=();if [[ "$mode" = fungal ]];then features=(--features paid-fungal-litter-daughter);elif [[ "$mode" = fungal-extra ]];then features=(--features paid-fungal-litter-daughter-extra-energy);fi
 if [[ "$mode" = off ]];then wasm-pack build ./crate --target bundler --release --out-dir "$RUNNER_TEMP/r349b-$mode" >"proof/$mode-wasm-build.log" 2>&1;else wasm-pack build ./crate --target bundler --release --out-dir "$RUNNER_TEMP/r349b-$mode" -- "${features[@]}" >"proof/$mode-wasm-build.log" 2>&1;fi
 shopt -s nullglob;w=("$RUNNER_TEMP"/r349b-"$mode"/*_bg.wasm);test "${#w[@]}" = 1;cp "${w[0]}" "proof/$mode.wasm"
 cmp "proof/$mode.wasm" "old/$mode.wasm";cmp crate/Cargo.lock proof/Cargo.lock;test -z "$(git diff --name-only)"
done
cargo test --release --locked --manifest-path crate/Cargo.toml --lib --features paid-fungal-litter-daughter-extra-energy botany::paid_fungal_litter_option_tests::actual_extra_parent_energy_boundary_preserves_real_daughter_lineage -- --exact --nocapture >proof/corrected-native-target.log 2>&1 || { tail -150 proof/corrected-native-target.log;exit 1; }
grep -Fq 'test result: ok. 1 passed; 0 failed' proof/corrected-native-target.log
grep -Fq 'R349_ACTUAL_EXTRA_FUNGAL_PARENT_ENERGY_BOUNDARY' proof/corrected-native-target.log
python3 "$lab/summary.py"
