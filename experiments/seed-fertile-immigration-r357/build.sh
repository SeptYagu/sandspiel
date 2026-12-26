#!/usr/bin/env bash
set -euo pipefail
lab=.r357-proof/experiments/seed-fertile-immigration-r357
src=25501d760297072fd4c5821b811e2c76031cff00
tree=d7022cbf9930ddd079772b86b8db9671f0bb124d
mkdir -p proof
test "$GITHUB_REPOSITORY" = SeptYagu/sandspiel;test "$GITHUB_REF" = refs/heads/dot/test-visible-seed-own-water-r292
test "$(git rev-parse HEAD)" = "$src";test "$(git rev-parse 'HEAD^{tree}')" = "$tree";test "$(git -C .r357-proof rev-parse HEAD)" = "$GITHUB_SHA";test -z "$(git diff --name-only)"
printf '%s\n' "$GITHUB_SHA" "$src" "$tree" >proof/source
(cd prior && sha256sum --strict --check evidence.sha256)
test "$(sha256sum prior/evidence.sha256|cut -d' ' -f1)" = 00a828a20f8701fd00588eab2bc9ced8bdb514863a887437cb358b04360d75f3
test "$(head -1 prior/source)" = d47353a95906d99ec83dfcee5414b5a29effc9f1
test "$(sed -n '2p' prior/source)" = "$src";test "$(sed -n '3p' prior/source)" = "$tree"
test "$(sha256sum prior/Cargo.lock|cut -d' ' -f1)" = a70fee1f7582c1e1be6b099a11bc65d85bbaedac690da15b8034f067a23befdd
cp prior/Cargo.lock crate/Cargo.lock;cp crate/Cargo.lock proof/Cargo.lock
rustc --version >proof/rustc.txt;cmp proof/rustc.txt prior/rustc.txt
git apply --check "$lab/overlay.patch";git apply "$lab/overlay.patch"
cp "$lab/r357_fertile_seed_arrival.rs" crate/src/lifetime/r357_fertile_seed_arrival.rs
test "$(sha256sum crate/src/colonization.rs|cut -d' ' -f1)" = 2abff87939eb6ac91ac160c16d7f5ead98d8ee25b0433aec8a9ab9f7db5ceee0
test "$(sha256sum crate/src/lifetime.rs|cut -d' ' -f1)" = 59d9b34e0a0d6780ab5a859ae48ae7bddb4df990fc3f42ce4d9d77531881abde
test "$(sha256sum crate/src/lifetime/r357_fertile_seed_arrival.rs|cut -d' ' -f1)" = 4c462e2a2c208931193dd15558da72437829fba6e1efd84dc7e33e0d07686224
git diff -- crate/src >proof/actual-research-only-overlay.diff
cp crate/src/colonization.rs crate/src/lifetime.rs crate/src/lifetime/r357_fertile_seed_arrival.rs proof/
cp prior/evidence.sha256 proof/actual-original-preflight-evidence.sha256
export CARGO_TARGET_DIR="$(mktemp -d "$RUNNER_TEMP/r357-native-XXXXXXXX")/target"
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
proof/sandtable-native --show-output --test-threads=1 >proof/native-full.log 2>&1 || { tail -100 proof/native-full.log;exit 1; }
grep -Fq 'test result: ok. 201 passed; 0 failed; 22 ignored' proof/native-full.log
python3 - <<'PY'
import re
def p(n):return set(re.findall(r'^test (\S+) \.\.\. ok$',open(n).read(),re.M))
old=p('prior/native-ecology.log');fresh=p('proof/native-full.log')
assert len(old)==200 and fresh==old|{'colonization::r357_actual_fertile_seed_arrival_material_identity'}
PY
grep -Fq 'R357_ACTUAL_FERTILE_SEED_ARRIVAL pairs=384 paid=64 neutral=320 real_structural_payment_independent_arrival_not_founder_or_birth_rng_closed=true' proof/native-full.log
cmp crate/Cargo.lock proof/Cargo.lock
