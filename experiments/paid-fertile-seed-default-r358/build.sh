#!/usr/bin/env bash
set -euo pipefail
lab=.r357-final/experiments/paid-fertile-seed-default-r358
src=90e80063b939cf5e95f2aa19f6f16497f1e9bde8
base=25501d760297072fd4c5821b811e2c76031cff00
tree=51eeb67980ed35cc649139d29fdb610363377f13
mkdir -p proof
test "$GITHUB_REPOSITORY" = SeptYagu/sandspiel;test "$GITHUB_REF" = refs/heads/dot/test-visible-seed-own-water-r292
test "$(git rev-parse HEAD)" = "$src";test "$(git rev-parse HEAD^)" = "$base";test "$(git rev-parse 'HEAD^{tree}')" = "$tree";test "$(git -C .r357-final rev-parse HEAD)" = "$GITHUB_SHA"
test "$(git diff --name-only HEAD^ HEAD)" = crate/src/colonization.rs
test "$(git hash-object crate/src/colonization.rs)" = 2c5b49aeacd7c960232734ddda1e6ea7d8694c04
test "$(git hash-object js/worldgen-recipe.mjs)" = 6579ef97859cfea9dda90427dac5c87f5ec62a75
printf '%s\n' "$GITHUB_SHA" "$src" "$tree" "$base" >proof/source
(cd prior-native && sha256sum --strict --check evidence.sha256)
test "$(head -1 prior-native/source)" = 6ad82b173a6bfe5dae4f074b0107561b2674df71;test "$(sed -n '2p' prior-native/source)" = "$base"
test "$(sha256sum prior-native/Cargo.lock|cut -d' ' -f1)" = a70fee1f7582c1e1be6b099a11bc65d85bbaedac690da15b8034f067a23befdd
grep -Fq 'R357_ACTUAL_FERTILE_SEED_ARRIVAL pairs=384 paid=64 neutral=320' prior-native/native-full.log
rustc --version >proof/rustc.txt;cmp proof/rustc.txt prior-native/rustc.txt
cp prior-native/Cargo.lock crate/Cargo.lock;cp crate/Cargo.lock proof/Cargo.lock
cp crate/src/colonization.rs proof/
git show HEAD^:crate/src/colonization.rs >proof/base-colonization.rs
cp "$lab/physical-witness.rs" crate/src/lifetime/r357_final_physical_witness.rs
printf '\nmod r357_final_physical_witness;\n' >>crate/src/lifetime.rs
git diff -- crate/src >proof/test-only-observer-append.diff
test "$(git diff --name-only)" = crate/src/lifetime.rs
cp crate/src/lifetime/r357_final_physical_witness.rs proof/
export CARGO_TARGET_DIR="$(mktemp -d "$RUNNER_TEMP/r358-native-XXXXXXXX")/target"
if ! cargo test --release --locked --manifest-path crate/Cargo.toml --lib --no-run --message-format=json >proof/build.messages.jsonl 2>proof/build.log;then
 python3 - <<'PY'
import json
for l in open('proof/build.messages.jsonl'):
 try:x=json.loads(l)
 except json.JSONDecodeError:continue
 if x.get('reason')=='compiler-message':print(x['message'].get('rendered')or x['message'].get('message'))
PY
 cat proof/build.log;exit 101
fi
bin="$(python3 - proof/build.messages.jsonl "$CARGO_TARGET_DIR" <<'PY'
import json,sys
from pathlib import Path
root=Path(sys.argv[2]).resolve();rows=[Path(x['executable']).resolve()for x in map(json.loads,open(sys.argv[1]))if x.get('reason')=='compiler-artifact'and x.get('executable')and x.get('target',{}).get('name')=='sandtable'and x.get('profile',{}).get('test')is True];assert len(rows)==1 and rows[0].is_file()and rows[0].is_relative_to(root);print(rows[0])
PY
)"
cp "$bin" proof/sandtable-native;sha256sum proof/sandtable-native|cut -d' ' -f1 >proof/binary.sha256
proof/sandtable-native --list >proof/native-list.txt
grep -Fxq 'lifetime::r357_final_physical_witness::r357_confirm_exact_default_physical_trajectory: test' proof/native-list.txt
cmp crate/Cargo.lock proof/Cargo.lock
