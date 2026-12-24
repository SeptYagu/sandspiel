#!/usr/bin/env bash
set -euo pipefail
base=f4988b72eff444076e6930b6861575f9dd451ba1
candidate_tree=a162aec9a0a62f1c524b04801362983a1d577cbc
mkdir -p proof-root-source
test "$(git rev-parse HEAD)" = "$GITHUB_SHA"
test "$(git rev-parse HEAD^)" = "$base"
files=(crate/src/botany.rs crate/src/shared_bed.rs crate/src/botany/primary_root.rs crate/src/botany/primary_root_receipts.json)
index="$(mktemp "$RUNNER_TEMP/r282-reusable-index-XXXXXX")";rm "$index";export GIT_INDEX_FILE="$index"
git read-tree "$base"
for f in "${files[@]}";do h="$(git rev-parse "HEAD:$f")";git update-index --add --cacheinfo "100644,$h,$f";printf '%s %s\n' "$h" "$f";done >proof-root-source/four-blobs.txt
tree="$(git write-tree)";test "$tree" = "$candidate_tree";unset GIT_INDEX_FILE;rm "$index"
base_dir="$RUNNER_TEMP/r282-root-source-before";candidate_dir="$RUNNER_TEMP/r282-root-source-after";mkdir "$base_dir" "$candidate_dir"
git archive "$base" | tar -x -C "$base_dir"
git archive "$tree" | tar -x -C "$candidate_dir"
for f in "${files[@]}";do test "$(git hash-object "$candidate_dir/$f")" = "$(git rev-parse "HEAD:$f")";done
printf '%s\n' "$GITHUB_SHA" "$base" "$tree" >proof-root-source/source
# The two actual helpers are inactive in default gameplay: direct native tests
# exercise the reusable source and exact old/new build verifies this claim.
rustc --version >proof-root-source/rustc.txt
cargo generate-lockfile --manifest-path "$base_dir/crate/Cargo.toml"
cargo generate-lockfile --manifest-path "$candidate_dir/crate/Cargo.toml"
cmp "$base_dir/crate/Cargo.lock" "$candidate_dir/crate/Cargo.lock"
cp "$candidate_dir/crate/Cargo.lock" proof-root-source/Cargo.lock
export CARGO_TARGET_DIR="$RUNNER_TEMP/r282-reusable-native"
cargo test --release --locked --manifest-path "$candidate_dir/crate/Cargo.toml" --lib botany::primary_root::tests -- --nocapture 2>&1 | tee proof-root-source/native-root-source.log
grep -q 'test result: ok. 2 passed; 0 failed' proof-root-source/native-root-source.log
cargo test --release --locked --manifest-path "$candidate_dir/crate/Cargo.toml" --lib -- --show-output 2>&1 | tee proof-root-source/native-all.log
wasm-pack --version | tee proof-root-source/wasm-pack.txt | grep -Fx 'wasm-pack 0.15.1'
export CARGO_TARGET_DIR="$RUNNER_TEMP/r282-reusable-baseline-wasm"
wasm-pack build "$base_dir/crate" --target bundler --release --out-dir "$RUNNER_TEMP/r282-reusable-baseline-pkg" -- --locked 2>&1 | tee proof-root-source/before-wasm.log
export CARGO_TARGET_DIR="$RUNNER_TEMP/r282-reusable-candidate-wasm"
wasm-pack build "$candidate_dir/crate" --target bundler --release --out-dir "$RUNNER_TEMP/r282-reusable-candidate-pkg" -- --locked 2>&1 | tee proof-root-source/after-wasm.log
python3 - <<'PY'
from pathlib import Path
import os,json,hashlib,shutil
p=Path('proof-root-source');t=Path(os.environ['RUNNER_TEMP']);base,=list((t/'r282-reusable-baseline-pkg').glob('*_bg.wasm'));candidate,=list((t/'r282-reusable-candidate-pkg').glob('*_bg.wasm'))
a=base.read_bytes();b=candidate.read_bytes();shutil.copyfile(base,p/'before.wasm');shutil.copyfile(candidate,p/'after.wasm')
r={'combinedSourceSha':os.environ['GITHUB_SHA'],'base':(p/'source').read_text().splitlines()[1],'sourceOnlyTree':(p/'source').read_text().splitlines()[2],'before':{'bytes':len(a),'sha256':hashlib.sha256(a).hexdigest()},'after':{'bytes':len(b),'sha256':hashlib.sha256(b).hexdigest()},'actualProductionWasmIdentical':a==b,'rootSourceNativeTests':2,'defaultPolicyNotEnabled':True}
(p/'wasm-equivalence.json').write_text(json.dumps(r,indent=2,sort_keys=True)+'\n');assert a==b;print(json.dumps(r))
PY
