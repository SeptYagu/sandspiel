#!/usr/bin/env bash
# Research only. Existing locked formal source plus test-only harness, no publication.
set -euo pipefail
scene="${1:?fresh scene}"; case "$scene" in controls-off|controls-on|grass-300|wet-300):;;*) exit 2;; esac
BASE=b3c50469510db35da72c80f4edbbe55bfe9caf03
W="$GITHUB_WORKSPACE";R="$W/research";P="$W/proof";Q="$R/experiments/locked-v333-fresh02-proposal-20261228";F="$R/experiments/organic-root-mineral-proposal-20261227"
NEW="$R/experiments/locked-v333-paid-graze02-proposal-20261228";EVID="$R/experiments/locked-v333-fresh02-run133-evidence-20261228"
D="$W/formal-dist";wasm="$D/867aef13b9199a2a132b.module.wasm"
mkdir -p "$P";cd "$W/source"
test "$GITHUB_REPOSITORY" = SeptYagu/sandspiel
test "$GITHUB_REF" = refs/heads/dot/test-visible-seed-own-water-r292
test "$(git -C "$R" rev-parse HEAD)" = "$GITHUB_SHA"
test "$(git rev-parse HEAD)" = "$BASE"
test "$(git rev-parse HEAD^{tree})" = b2d64abc6c85461ecbc43b87c6914ae123d0b2d4
test -z "$(git status --porcelain)"
test "$(git -C "$D" rev-parse HEAD)" = fadef47b0c03b9b46d7700dc1a710326a6f34d2a
test "$(wc -c <"$wasm")" -eq 208104
test "$(sha256sum "$wasm"|cut -d' ' -f1)" = 87c818e03d87c709eb87b3eeb3b474c7579de770cd76b3e88d8b4858f950744d
test "$(git hash-object .github/workflows/uz801-release.yml)" = 704b152de9867e802fc8023af51ced863cf7d114
test "$(git hash-object crate/Cargo.lock)" = cabfbbdb1fc7a135f589bac0bb34b2a50a720b5c
test "$(git hash-object "$F/native-field-test.patch")" = b09317e9e67b1d5121ba485493d4be2b973edc60
git apply --check "$F/native-field-test.patch";git apply "$F/native-field-test.patch"
test "$(git hash-object crate/src/lifetime.rs)" = da8ba0ab035fd9ac3b387cb6cba319670d34ae89
test "$(git hash-object crate/src/root_organic_mineral_field_research.rs)" = 2bb157ddf3b5c2cb20eeabdd5508eeaf81bf1599
test "$(git hash-object "$Q/fresh-field-test-only.patch")" = 5aa421d0ffd8e4b7e0700c3609d53132d561e5c5
git apply --check "$Q/fresh-field-test-only.patch";git apply "$Q/fresh-field-test-only.patch"
test "$(git hash-object crate/src/root_organic_mineral_field_research.rs)" = b2d8b04acbf5d72078f0d824fea589bcd270500d
git add -- crate/src/lifetime.rs crate/src/root_organic_mineral_field_research.rs
test "$(git write-tree)" = 83150f3c72195de850f4e361064cfda35a6ef5cb
test "$(git hash-object "$NEW/two-passive-hooks-only.patch")" = db49be2c9d6b46ca392be7e8dedcf9db9b10045f
git apply --check --index "$NEW/two-passive-hooks-only.patch";git apply --index "$NEW/two-passive-hooks-only.patch"
test "$(git hash-object crate/src/fauna.rs)" = a53a600cb54439b7ef9848669e15cf0042bffd56
test "$(git hash-object crate/src/root_organic_mineral_field_research.rs)" = 56599958b859aff8f61bc225c353fee781c4c082
test "$(git write-tree)" = fd266b9149d14a00ef1e264cc2a36a1c8c09efc0
Z="$R/experiments/locked-v333-paid-detritus02-proposal-20261228";PREV="$R/experiments/locked-v333-paid-graze02-run134-evidence-20261228"
test "$(git hash-object "$Z/e-only-receipt-controls.patch")" = ecbb4eb3858634e8fbd65ba559bfd087df2289e1
test "$(git hash-object "$Z/previous-graze-full-state-hashes.json")" = 6c4e39514203eabfee5b6ec6d286af7c98731070
git apply --check --index "$Z/e-only-receipt-controls.patch";git apply --index "$Z/e-only-receipt-controls.patch"
test "$(git hash-object crate/src/fauna.rs)" = c58375fb698edd3da45d8187c225c9765e6068a0
test "$(git hash-object crate/src/root_organic_mineral_field_research.rs)" = 512796f04987744728ac044008df317ff7af2795
test "$(git write-tree)" = 3a57dffdb9637c59bec665cdcc1615a623976af7
CROWN="$R/experiments/locked-v333-crown02-proposal-20261228"
test "$(git hash-object "$CROWN/passive-crown-witness.patch")" = 4505eb6199ca2882cb1d89f1ace33a399c270021
test "$(git hash-object crate/src/botany.rs)" = 26bcf26368f4a3fec8572e53edb9956142ef4f42
git apply --check --index "$CROWN/passive-crown-witness.patch";git apply --index "$CROWN/passive-crown-witness.patch"
test "$(git hash-object crate/src/botany.rs)" = f103ea4e89f886426bdf2d236998a9fb3741c542
test "$(git hash-object crate/src/root_organic_mineral_field_research.rs)" = 79893dd6ad99eaff0fa7ad7ac294af2086a0f100
test "$(git write-tree)" = d3ef000a64b12b88ecb58f1aff8347fdebc4c07a
SEC="$R/experiments/locked-v333-secondary-root02-proposal-20261228"
test "$(git hash-object "$SEC/secondary-soil-witness.patch")" = 5c10d84cddfd97205497603a275f68bb6ae26383
git apply --check --index "$SEC/secondary-soil-witness.patch";git apply --index "$SEC/secondary-soil-witness.patch"
test "$(git hash-object crate/src/botany.rs)" = aa85ec0b7c8c4428554dc818e690d50b7b4f381f
test "$(git hash-object crate/src/root_organic_mineral_field_research.rs)" = 7a2bd0563235cf6dd96d125948ad1ef7dcacebdf
test "$(git write-tree)" = 98731809c97a0bc2ce63f0b3a5402072cd781da2
OLDTERM="$R/experiments/locked-v333-old-terminal02-proposal-20261228"
test "$(git hash-object "$OLDTERM/old-stage-only.patch")" = cc74f15670cb2810c7b8448b78afec9207581d7f
git apply --check --index "$OLDTERM/old-stage-only.patch";git apply --index "$OLDTERM/old-stage-only.patch"
test "$(git hash-object crate/Cargo.toml)" = f684b5dcc12cf11fe1e9c0400c19a0c483d43732
test "$(git hash-object crate/src/botany.rs)" = a06e6ed688e7c9951e2787144413ada548e05d6b
test "$(git hash-object crate/src/root_organic_mineral_field_research.rs)" = d4b162f0502d98126a733449490861cb99396ff2
test "$(git write-tree)" = 8c9759beb1ed7a1bb5bf64b7942f9f34b0383541
test "$(git hash-object "$EVID/game-only-metrics.json")" = 0dc5b1d5ddd02cbbf9d2d47f165c6413e0dd83a1
test "$(git hash-object "$EVID/game-only-second-reference-digests.json")" = 9f3f99383f454de6be8e7d1137d9c897f00d8506
test "$(git hash-object "$Q/export-opening.cjs")" = 6de5da5e592aa225756cf2a8e5a41b3be3028d24
test "$(git hash-object "$Q/actual-opening-fingerprints.json")" = 96bf2713a21c9e84e13912fb13d6710f5853d9f6
test "$(git hash-object js/worldgen.mjs)" = f8feedfafe529603e31d99b0ed96e5418f8b8136
python3 -c 'from pathlib import Path;import sys;s=Path(sys.argv[1]).read_text();k=s[s.index("// Pure WORLD-02"):s.index("const cases=")].rstrip();assert k==Path("js/worldgen.mjs").read_text().replace("export ","").rstrip()' "$Q/export-opening.cjs"
{
 printf 'research=%s\nsource=%s\ntestTree=%s\noriginalWasmDist=%s\nscene=%s\n' "$GITHUB_SHA" "$BASE" "$(git write-tree)" "$(git -C "$D" rev-parse HEAD)" "$scene"
 printf 'sameD0=verified-by-original-opening-hash\nnormalExpiry=preserved\nnotRelease=true\nnoDeployment=true\n'
 rustc --version;cargo --version;node --version
} >"$P/provenance.txt"
snap(){ { date -u --iso-8601=seconds; cat /proc/loadavg;head -n1 /proc/stat;grep -E '^(MemTotal|MemAvailable):' /proc/meminfo;for f in /sys/fs/cgroup/cpu.max /sys/fs/cgroup/cpu.stat /sys/fs/cgroup/memory.current /sys/fs/cgroup/memory.peak;do if test -r "$f";then echo "$f";cat "$f";fi;done; } >"$1"; }
rc=0
feature=grass-root-organic-second-reserve,mite-paid-low-plant-graze,mite-paid-detrital-energy,fertile-crown-seed,established-root-secondary-mineral
if [[ "$scene" != controls-off ]];then feature="$feature,old-terminal-paid-seed";fi
if [[ "$scene" == controls-* ]];then
 snap "$P/before-controls.txt"
 /usr/bin/time -v -o "$P/controls.time" cargo test --release --locked --manifest-path crate/Cargo.toml --features "$feature" --lib actual_old_terminal02_paid_head_stage_boundaries -- --nocapture --test-threads=1 >"$P/controls.log" 2>&1 || rc=$?
 printf 'actual-native-controls-exit=%s\n' "$rc" >"$P/status.txt"
 snap "$P/after-controls.txt"
 if ((rc==0));then if [[ "$scene" == controls-off ]];then grep -Fq 'ACTUAL_OLD_TERMINAL02 cases=288 original_mature=24 old_paid=0 refused=264 source_expiry_preserved=true' "$P/controls.log";else grep -Fq 'ACTUAL_OLD_TERMINAL02 cases=288 original_mature=24 old_paid=72 refused=192 source_expiry_preserved=true' "$P/controls.log";fi;grep -q '1 passed; 0 failed' "$P/controls.log";fi
else
export SAND_NATIVE_FIELD_OPENING="$RUNNER_TEMP/opening"
SAND_RESEARCH_WASM="$wasm" EXPECT_WASM_SHA=87c818e03d87c709eb87b3eeb3b474c7579de770cd76b3e88d8b4858f950744d SAND_NATIVE_OPENING_OUT="$SAND_NATIVE_FIELD_OPENING" node "$Q/export-opening.cjs" stock "$scene" --native-opening >"$P/original-fresh-plan.json"
expected="$(python3 -c 'import json,sys;print(json.load(open(sys.argv[1]))[sys.argv[2]]["documentSHA256"])' "$Q/actual-opening-fingerprints.json" "$scene")"
test "$(sha256sum "$SAND_NATIVE_FIELD_OPENING/opening.json"|cut -d' ' -f1)" = "$expected"
cp "$SAND_NATIVE_FIELD_OPENING/opening.json" "$P/actual-opening.json"
 export SAND_FRESH_ARM=second SAND_NATIVE_FIELD_OUT="$P/actual-field"
 snap "$P/before-actual-field.txt"
 /usr/bin/time -v -o "$P/actual-field.time" cargo test --release --locked --manifest-path crate/Cargo.toml --features "$feature" --lib actual_locked_02_old_terminal_field -- --ignored --nocapture --test-threads=1 >"$P/actual-field.log" 2>&1 || rc=$?
 printf 'actual-native-graze-field-exit=%s\n' "$rc" >"$P/status.txt"
 snap "$P/after-actual-field.txt"
 if ((rc==0));then
  grep -q '1 passed; 0 failed' "$P/actual-field.log"
  python3 "$CROWN/review-crowns.py" "$P/actual-field" >"$P/actual-crown-review.json" && python3 "$SEC/review-secondary.py" "$P/actual-field" >"$P/actual-secondary-review.json" && python3 "$OLDTERM/review-old-terminal.py" "$P/actual-field" >"$P/actual-old-terminal-review.json" || rc=$?
  printf 'actual-new-field-review=%s\n' "$rc" >>"$P/status.txt"
 fi
fi
git diff HEAD --exit-code -- crate/Cargo.lock
exit "$rc"
