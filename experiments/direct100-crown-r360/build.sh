#!/usr/bin/env bash
set -euo pipefail
lab=.next-proof/experiments/direct100-crown-r360
src=487829c2306577b865e9ca0add3657da7ddad113
tree=d2a11a3681add01af0df8e35a6458ed5f7cf8156
mkdir -p proof
test "$GITHUB_REPOSITORY" = SeptYagu/sandspiel;test "$GITHUB_REF" = refs/heads/dot/test-visible-seed-own-water-r292
test "$(git rev-parse HEAD)" = "$src";test "$(git rev-parse 'HEAD^{tree}')" = "$tree";test "$(git -C .next-proof rev-parse HEAD)" = "$GITHUB_SHA";test -z "$(git diff --name-only)"
printf '%s\n' "$GITHUB_SHA" "$src" "$tree" >proof/source;printf '%s\n' "$MODE" >proof/mode
(cd prior && sha256sum --strict --check evidence.sha256)
test "$(sed -n '2p' prior/source)" = "$src";test "$(sed -n '3p' prior/source)" = "$tree"
test "$(sha256sum prior/Cargo.lock|cut -d' ' -f1)" = a70fee1f7582c1e1be6b099a11bc65d85bbaedac690da15b8034f067a23befdd
grep -Fq 'R358B_PAID_CURRENT_FERTILE_ARRIVAL fixtures_per_profile=384' prior/native-ecology.log
cp prior/Cargo.lock crate/Cargo.lock;cp crate/Cargo.lock proof/Cargo.lock
rustc --version >proof/rustc.txt;cmp proof/rustc.txt prior/rustc.txt
test "$(git hash-object js/worldgen-recipe.mjs)" = 6579ef97859cfea9dda90427dac5c87f5ec62a75
cp "$lab/direct-founder-witness.rs" crate/src/lifetime/r360_ordinary_founder.rs
test "$(sha256sum crate/src/lifetime/r360_ordinary_founder.rs|cut -d' ' -f1)" = b52d442765a40f73fce51260dce508389f410573fb60adde212f5c31991570e0
printf '\nmod r360_ordinary_founder;\n' >>crate/src/lifetime.rs
git diff -- crate/src >proof/test-only-observer-append.diff
test "$(git diff --name-only)" = crate/src/lifetime.rs
cp crate/src/lifetime/r360_ordinary_founder.rs proof/
features=();case "$MODE" in default) ;; broad-crown) features=(--features fertile-crown-seed);; wet-cap-wait) features=(--features fertile-crown-seed-saturated-wait);; *) exit 2;; esac
export CARGO_TARGET_DIR="$(mktemp -d "$RUNNER_TEMP/r360-native-XXXXXXXX")/target"
if ! cargo test --release --locked --manifest-path crate/Cargo.toml --lib "${features[@]}" --no-run --message-format=json >proof/build.messages.jsonl 2>proof/build.log;then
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
grep -Fxq 'lifetime::r360_ordinary_founder::r360_measure_direct100_ordinary_founder_plants: test' proof/native-list.txt
if [[ "$MODE" != default ]];then
 proof/sandtable-native botany::ripe_head_chute_tests::actual_old_crown_seed_moves_only_into_fertile_chute_and_true_new_seed_is_paid --exact --nocapture --test-threads=1 >proof/crown-control.log 2>&1 || { tail -100 proof/crown-control.log;exit 1; }
 grep -Fq 'test result: ok. 1 passed; 0 failed' proof/crown-control.log
else
 ! grep -Fq 'botany::ripe_head_chute_tests::actual_old_crown_seed_moves_only_into_fertile_chute_and_true_new_seed_is_paid:' proof/native-list.txt
fi
cmp crate/Cargo.lock proof/Cargo.lock
