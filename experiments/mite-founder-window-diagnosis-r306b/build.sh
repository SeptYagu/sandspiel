#!/usr/bin/env bash
set -euo pipefail
lab=.r306b-proof/experiments/mite-founder-window-diagnosis-r306b
src=457143efb0dd5cfbc080abf7fe1e5fe2b1f6b557
tree=8aef7596d5b92be0dda832123de7ac2ca48dd0d1
mkdir -p proof
test "$GITHUB_REPOSITORY" = SeptYagu/sandspiel;test "$GITHUB_REF" = refs/heads/dot/test-visible-seed-own-water-r292
test "$(git rev-parse HEAD)" = "$src";test "$(git rev-parse 'HEAD^{tree}')" = "$tree"
test "$(git -C .r306b-proof rev-parse HEAD)" = "$GITHUB_SHA";test -z "$(git diff --name-only)"
printf '%s\n' "$GITHUB_SHA" "$src" "$tree" >proof/source
test "$(git hash-object crate/Cargo.toml)" = 3c0998261f24e140724e5d2bd981284e488db62c
test "$(git hash-object crate/src/fauna.rs)" = 96b0e2c43d36f1dd330537b149a8c9ce4a07b73c
test "$(git hash-object crate/src/lifetime.rs)" = 7db64f242ab86fe99ab4f25fad1bfa9be9e28801
cp crate/Cargo.toml crate/src/fauna.rs crate/src/lifetime.rs proof/
(cd old-formal && sha256sum --strict --check evidence.sha256)
test "$(sed -n '2p' old-formal/source)" = "$src";test -s old-formal/verified.txt
cp old-formal/Cargo.lock crate/Cargo.lock;cp crate/Cargo.lock proof/Cargo.lock
rustc --version | tee proof/rustc.txt;cmp proof/rustc.txt old-formal/rustc.txt
python3 "$lab/instrument.py" crate/src "$lab"
git diff -- crate/src >proof/test-only-instrument.diff
cp crate/src/fauna/mite_window_observation.rs crate/src/lifetime/mite_founder_window_diagnosis.rs proof/
export CARGO_TARGET_DIR="$(mktemp -d "$RUNNER_TEMP/mite-window-XXXXXXXX")/target"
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
cp "$bin" proof/sandtable-native;sha256sum proof/sandtable-native | cut -d' ' -f1 >proof/binary.sha256
proof/sandtable-native --show-output --test-threads=1 >proof/native-full.log 2>&1 || { tail -150 proof/native-full.log;exit 1; }
grep -E '^test result: ok\.[ ]+[0-9]+ passed; 0 failed;' proof/native-full.log
python3 - <<'PY'
import re
def passed(p):return set(re.findall(r'^test (\S+) \.\.\. ok$',open(p).read(),re.M))
old=passed('old-formal/native-ecology.log');new=passed('proof/native-full.log')
assert old==new,(len(old),len(new),sorted(old-new),sorted(new-old));print('All',len(old),'original passing native product tests remain exact with pure diagnosis installed.')
PY
cmp crate/Cargo.lock proof/Cargo.lock
