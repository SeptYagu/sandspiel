#!/usr/bin/env bash
# Research only. Existing locked formal source plus test-only harness, no publication.
set -euo pipefail
scene="${1:?fresh scene}"; case "$scene" in grass-300|wet-300):;;*) exit 2;; esac
BASE=b3c50469510db35da72c80f4edbbe55bfe9caf03
W="$GITHUB_WORKSPACE";R="$W/research";P="$W/proof";Q="$R/experiments/locked-v333-fresh02-proposal-20261228";F="$R/experiments/organic-root-mineral-proposal-20261227"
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
test "$(git hash-object "$Q/export-opening.cjs")" = 6de5da5e592aa225756cf2a8e5a41b3be3028d24
test "$(git hash-object "$Q/actual-opening-fingerprints.json")" = 96bf2713a21c9e84e13912fb13d6710f5853d9f6
test "$(git hash-object js/worldgen.mjs)" = f8feedfafe529603e31d99b0ed96e5418f8b8136
python3 -c 'from pathlib import Path;import sys;s=Path(sys.argv[1]).read_text();k=s[s.index("// Pure WORLD-02"):s.index("const cases=")].rstrip();assert k==Path("js/worldgen.mjs").read_text().replace("export ","").rstrip()' "$Q/export-opening.cjs"
export SAND_NATIVE_FIELD_OPENING="$RUNNER_TEMP/opening"
SAND_RESEARCH_WASM="$wasm" EXPECT_WASM_SHA=87c818e03d87c709eb87b3eeb3b474c7579de770cd76b3e88d8b4858f950744d SAND_NATIVE_OPENING_OUT="$SAND_NATIVE_FIELD_OPENING" node "$Q/export-opening.cjs" stock "$scene" --native-opening >"$P/original-fresh-plan.json"
expected="$(python3 -c 'import json,sys;print(json.load(open(sys.argv[1]))[sys.argv[2]]["documentSHA256"])' "$Q/actual-opening-fingerprints.json" "$scene")"
test "$(sha256sum "$SAND_NATIVE_FIELD_OPENING/opening.json"|cut -d' ' -f1)" = "$expected"
cp "$SAND_NATIVE_FIELD_OPENING/opening.json" "$P/actual-opening.json"
{
 printf 'research=%s\nsource=%s\ntestTree=%s\noriginalWasmDist=%s\nscene=%s\n' "$GITHUB_SHA" "$BASE" "$(git write-tree)" "$(git -C "$D" rev-parse HEAD)" "$scene"
 printf 'sameD0=verified-by-original-opening-hash\nnormalExpiry=preserved\nnotRelease=true\nnoDeployment=true\n'
 rustc --version;cargo --version;node --version
} >"$P/provenance.txt"
snap(){ { date -u --iso-8601=seconds; cat /proc/loadavg;head -n1 /proc/stat;grep -E '^(MemTotal|MemAvailable):' /proc/meminfo;for f in /sys/fs/cgroup/cpu.max /sys/fs/cgroup/cpu.stat /sys/fs/cgroup/memory.current /sys/fs/cgroup/memory.peak;do if test -r "$f";then echo "$f";cat "$f";fi;done; } >"$1"; }
rc=0
for arm in root second;do
 if [[ "$arm" == root ]];then feature=grass-root-organic-mineral;else feature=grass-root-organic-second-reserve;fi
 snap "$P/before-$arm.txt"
 export SAND_FRESH_ARM="$arm" SAND_NATIVE_FIELD_OUT="$P/$arm"
 status=0
 /usr/bin/time -v -o "$P/$arm.time" cargo test --release --locked --manifest-path crate/Cargo.toml --features "$feature" --lib actual_locked_fresh_ordinary_02_true_mother_field -- --ignored --nocapture --test-threads=1 >"$P/$arm.log" 2>&1 || status=$?
 printf 'actual-%s-native-exit=%s\n' "$arm" "$status" >>"$P/status.txt"
 snap "$P/after-$arm.txt"
 if ((status!=0));then rc="$status";break;fi
 grep -q '1 passed; 0 failed' "$P/$arm.log"
done
if ((rc==0));then python3 "$Q/review-fresh-fields.py" "$P" "$Q/actual-opening-fingerprints.json" "$scene" >"$P/actual-pair-summary.json" || rc=$?; printf 'actual-physical-pair-review=%s\n' "$rc" >>"$P/status.txt";fi
git diff HEAD --exit-code -- crate/Cargo.lock
exit "$rc"
