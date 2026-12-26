#!/usr/bin/env bash
set -euo pipefail
lab=.next-proof/experiments/wet-mineral-option-r362b
oldlab=.next-proof/experiments/wet-mineral-option-r362
src=9e82b34603d8d1a3c6c59276a8072363b79a1c71
base=487829c2306577b865e9ca0add3657da7ddad113
tree=9368e1352c46e11f51b6ff4ac2ea6359af85951b
mkdir -p proof
test "$GITHUB_REPOSITORY" = SeptYagu/sandspiel;test "$GITHUB_REF" = refs/heads/dot/test-visible-seed-own-water-r292
test "$(git rev-parse HEAD)" = "$src";test "$(git rev-parse HEAD^)" = "$base";test "$(git rev-parse 'HEAD^{tree}')" = "$tree";test "$(git -C .next-proof rev-parse HEAD)" = "$GITHUB_SHA"
test "$(git hash-object crate/src/replay.rs)" = 2ed87eacfd82d4d0a6d709ab004ab407d194cc77
test "$(git hash-object crate/src/scenarios.rs)" = 052cefb3da290a2d5aea13f913bda7f8c1ed659e
test "$(git hash-object crate/src/soil.rs)" = 79fa6f88ab8e722b0b9087b2265b001ea9d00ffa
printf '%s\n' "$GITHUB_SHA" "$src" "$tree" "$base" >proof/source
(cd failed && sha256sum --strict --check evidence.sha256)
test "$(sha256sum failed/evidence.sha256|cut -d' ' -f1)" = 061c155292708f58a17ef51dd732f5d29fe1e0bffb0c556d04d19dc30aab6b6b
test "$(head -1 failed/source)" = b46c254cb4f71d7861210bead1244a2f5bd63e22
test "$(sed -n '2p' failed/source)" = "$src";test "$(sed -n '3p' failed/source)" = "$tree"
test "$(sha256sum failed/off.wasm|cut -d' ' -f1)" = 54ac91cbebdc62ab6a2ecf2e26cde2e1f0211aa82f61d61fd669a6273dd610c0
test "$(sha256sum failed/on.wasm|cut -d' ' -f1)" = 3d1af0601c64fe44f10e72871207ad93d9d9fc9decd68a296cd5ab884771bcab
test "$(sha256sum failed/Cargo.lock|cut -d' ' -f1)" = a70fee1f7582c1e1be6b099a11bc65d85bbaedac690da15b8034f067a23befdd
grep -Fq 'test result: FAILED. 200 passed; 2 failed; 21 ignored' failed/on-native-full.log
grep -Fq 'DROUGHT remaining=38 peak=74' failed/on-native-full.log
grep -Fq 'R355_OPTIONAL_WET_MINERAL_MODE enabled=true cases=480 eligible=160 unchanged=320 real_transfers=192 real_root_uptakes=32' failed/on-native-full.log
cp failed/Cargo.lock crate/Cargo.lock;cp crate/Cargo.lock proof/Cargo.lock;rustc --version >proof/rustc.txt;cmp proof/rustc.txt failed/rustc.txt
cp failed/source proof/original-failed-source;cp failed/evidence.sha256 proof/original-failed-evidence.sha256
# Only previously unrun independent observations; original actual failing
# tests remain in source entirely unchanged. No recompile of either WASM,
# repeat of 200 passed native tests, or official publication.
cat "$lab/replay-append.rs" >>crate/src/replay.rs
cat "$lab/drought-append.rs" >>crate/src/scenarios.rs
cat "$oldlab/witness.rs" >>crate/src/soil.rs
git diff -- crate/src >proof/native-append-only.diff
printf '%s\n' crate/src/replay.rs crate/src/scenarios.rs crate/src/soil.rs |diff - <(git diff --name-only|LC_ALL=C sort)
for mode in off on;do
 features=();if [[ "$mode" = on ]];then features=(--features soil-wet-upward-mineral);fi
 cargo test --release --locked --manifest-path crate/Cargo.toml --lib "${features[@]}" soil::r355_optional_full_engine_real_wet_mineral -- --exact --nocapture --test-threads=1 >"proof/$mode-full-tick.log" 2>&1 || { tail -80 "proof/$mode-full-tick.log";exit 1; }
 cargo test --release --locked --manifest-path crate/Cargo.toml --lib "${features[@]}" scenarios::r362b_actual_full_drought_and_strict_zero_water_receipt -- --exact --nocapture --test-threads=1 >"proof/$mode-drought.log" 2>&1 || { tail -80 "proof/$mode-drought.log";exit 1; }
 grep -Fq 'test result: ok. 1 passed; 0 failed' "proof/$mode-full-tick.log"
 grep -Fq 'test result: ok. 1 passed; 0 failed' "proof/$mode-drought.log"
done
cargo test --release --locked --manifest-path crate/Cargo.toml --lib --features soil-wet-upward-mineral replay::r362b_actual_on_replay_all_modes_readonly_receipt -- --exact --nocapture --test-threads=1 >proof/on-complete-native-parity.log 2>&1 || { tail -80 proof/on-complete-native-parity.log;exit 1; }
grep -Fq 'test result: ok. 1 passed; 0 failed' proof/on-complete-native-parity.log
python3 - <<'PY'
from pathlib import Path
f=lambda n:[l for l in Path(n).read_text().splitlines()if l.startswith('ENGINE_PARITY ')]
a=f('failed/on-native-full.log');b=f('proof/on-complete-native-parity.log');assert len(a)==64 and len(b)==104 and b[:len(a)]==a
PY
node "$oldlab/on-parity.cjs" failed/on.wasm proof/on-complete-native-parity.log >proof/on-actual-complete-wasm-parity.json
node "$oldlab/modes.cjs" failed/off.wasm failed/on.wasm proof/off-full-tick.log proof/on-full-tick.log failed/off-direct.log failed/on-native-full.log >proof/actual-wet-mineral-mode-proof.json
git restore crate/src/replay.rs crate/src/scenarios.rs crate/src/soil.rs;test -z "$(git diff --name-only)";cmp crate/Cargo.lock proof/Cargo.lock
python3 "$lab/review.py"
