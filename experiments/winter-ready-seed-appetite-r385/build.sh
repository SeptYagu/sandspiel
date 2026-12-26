#!/usr/bin/env bash
set -euo pipefail
lab=.r385-proof/experiments/winter-ready-seed-appetite-r385
src=5548cfa0c9e2468d8f2d7223b7e242eab40bb03d
tree=a406be65fa053baa8ffe9f685da7236da2fa176c
mkdir -p proof
test "$GITHUB_REPOSITORY" = SeptYagu/sandspiel
test "$GITHUB_REF" = refs/heads/dot/test-visible-seed-own-water-r292
test "$(git rev-parse HEAD)" = "$src";test "$(git rev-parse 'HEAD^{tree}')" = "$tree";test "$(git -C .r385-proof rev-parse HEAD)" = "$GITHUB_SHA"
test "$(git hash-object crate/src/botany.rs)" = b35274e325a7238f2979b225d13ba260bb8ee27c
test "$(git hash-object crate/src/sprout.rs)" = cc7b37831c96fbe0c6a2a47709e352ed1443ad14
test "$(git hash-object crate/src/fauna.rs)" = ffadd368e42c3583b48396cffe624b318435f372
test "$(git hash-object crate/src/shared_bed.rs)" = 4b9a1cdae6081dca3c8350a4a36f294c410bc9ca
test "$(git hash-object crate/src/botany/quarter_bridge.rs)" = e959601a554e68d31096a74614cbb78de7c258ee
test "$(git hash-object crate/src/lifetime/checkpoint.rs)" = 8fba5a148d5f63145e90a13896b671d07309b436
test -z "$(git diff --name-only)"
printf '%s\n' "$GITHUB_SHA" "$src" "$tree" >proof/source
(cd prior-cold && sha256sum --strict --check evidence.sha256)
test "$(sha256sum prior-cold/evidence.sha256|cut -d' ' -f1)" = c8b5f3c30b0721540788d10ef87bdb2f99fb035ed8eb6c12f90702f22ea29a4e
test "$(sed -n '2p' prior-cold/source)" = "$src"
test "$(sed -n '3p' prior-cold/source)" = "$tree"
test "$(sha256sum prior-cold/Cargo.lock|cut -d' ' -f1)" = a70fee1f7582c1e1be6b099a11bc65d85bbaedac690da15b8034f067a23befdd
cp prior-cold/Cargo.lock crate/Cargo.lock;cp crate/Cargo.lock proof/Cargo.lock
rustc --version >proof/rustc.txt;cmp proof/rustc.txt prior-cold/rustc.txt
cp "$lab/fauna.rs" crate/src/fauna.rs
cp "$lab/quarter_bridge.rs" crate/src/botany/quarter_bridge.rs
cp "$lab/shared_bed.rs" crate/src/shared_bed.rs
cp "$lab/checkpoint.rs" crate/src/lifetime/checkpoint.rs
printf '%s\n' crate/src/botany/quarter_bridge.rs crate/src/fauna.rs crate/src/lifetime/checkpoint.rs crate/src/shared_bed.rs|diff - <(git diff --name-only|LC_ALL=C sort)
git diff -- crate/src/fauna.rs crate/src/shared_bed.rs crate/src/botany/quarter_bridge.rs crate/src/lifetime/checkpoint.rs >proof/actual-test-only-overlay.diff
cp crate/src/botany.rs crate/src/fauna.rs crate/src/shared_bed.rs crate/src/botany/quarter_bridge.rs crate/src/lifetime/checkpoint.rs proof/
export CARGO_TARGET_DIR="$(mktemp -d "$RUNNER_TEMP/r385-native-XXXXXXXX")/target"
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
proof/sandtable-native fauna::r385_actual_ready_mite_visible_and_parked_grass_seed_appetite --exact --nocapture --test-threads=1 >proof/native.log 2>&1 || { tail -120 proof/native.log;exit 1; }
grep -Fq 'test result: ok. 1 passed; 0 failed' proof/native.log
grep -Fq 'R385_ACTUAL_READY_MITE_SEED_APPETITE visibleTrueSeedWait=16 trueParkedSeedWait=16 nonReadyOtherFoodOldProfileNeutral=160 genuineSeedMealPaymentAndIdentity=true' proof/native.log
cmp crate/Cargo.lock proof/Cargo.lock
