#!/usr/bin/env bash
set -euo pipefail
lab=.next-proof/experiments/public-hydrated-cold-r380
mkdir -p proof
test "$GITHUB_REPOSITORY" = SeptYagu/sandspiel;test "$GITHUB_REF" = refs/heads/dot/test-visible-seed-own-water-r292
case "$MODE" in
 old) src=7785737819c4df3d0ac164e7c6e971bc114be69f;tree=a2cf3b7d0cbc84e2a7eeb6ab7aad953ca1910e39;bot=08ce1bf17f11e753e3e129266396d8f5dca47437 ;;
 cold-rest) src=a358c7aedbac4c5c2dceeaefbee6bb47f7ad9d8c;tree=571815fb750f6408759a265614530c76779df744;bot=b35274e325a7238f2979b225d13ba260bb8ee27c ;;
 *) exit 2 ;;
esac
test "$(git rev-parse HEAD)" = "$src";test "$(git rev-parse 'HEAD^{tree}')" = "$tree";test "$(git -C .next-proof rev-parse HEAD)" = "$GITHUB_SHA";test -z "$(git diff --name-only)"
test "$(git hash-object crate/src/botany.rs)" = "$bot"
test "$(git hash-object crate/src/lifetime.rs)" = da3f318f7717edf11690fb30ae1b90594504962a
test "$(git hash-object crate/src/botany/quarter_bridge.rs)" = e959601a554e68d31096a74614cbb78de7c258ee
test "$(git hash-object crate/src/shared_bed.rs)" = 4b9a1cdae6081dca3c8350a4a36f294c410bc9ca
test "$(git hash-object crate/Cargo.toml)" = 38449e5b3a17a5a0688756c517f0ef9e05b23da3
printf '%s\n' "$GITHUB_SHA" "$src" "$tree" "$MODE" >proof/source
(cd prior && sha256sum --strict --check evidence.sha256)
test "$(sha256sum prior/evidence.sha256|cut -d' ' -f1)" = 61361bf2170884405f729a14f06d59035761a63cf9e9b2b2e3e7cfbdc90e964f
test "$(sed -n '2p' prior/source)" = 7785737819c4df3d0ac164e7c6e971bc114be69f
test "$(sed -n '3p' prior/source)" = a2cf3b7d0cbc84e2a7eeb6ab7aad953ca1910e39
test "$(sha256sum prior/Cargo.lock|cut -d' ' -f1)" = a70fee1f7582c1e1be6b099a11bc65d85bbaedac690da15b8034f067a23befdd
cp prior/Cargo.lock crate/Cargo.lock;cp crate/Cargo.lock proof/Cargo.lock;rustc --version >proof/rustc.txt;cmp prior/rustc.txt proof/rustc.txt
cp prior/evidence.sha256 proof/original-r378-evidence.sha256;cp prior/source proof/original-r378-source
cp crate/src/botany.rs crate/src/lifetime.rs crate/src/fauna.rs crate/src/shared_bed.rs crate/src/botany/quarter_bridge.rs proof/
cp "$lab/field.rs" crate/src/lifetime/r380_coarse_field.rs
printf '\nmod r380_coarse_field;\n' >>crate/src/lifetime.rs
cp crate/src/lifetime/r380_coarse_field.rs proof/;cp crate/src/lifetime.rs proof/actual-harness-lifetime.rs
test "$(git hash-object crate/src/botany.rs)" = "$bot"
test "$(git diff --name-only)" = crate/src/lifetime.rs
export CARGO_TARGET_DIR="$(mktemp -d "$RUNNER_TEMP/r380-native-XXXXXXXX")/target"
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
proof/sandtable-native --list >proof/native-registered.log
grep -Fq 'lifetime::r380_coarse_field::r380_measure_direct100_production_coarse: test' proof/native-registered.log
if test "$MODE" = cold-rest;then
 proof/sandtable-native botany::r380_actual_public_generous_hydrated_mature_cold_paid_rest_only --exact --nocapture --test-threads=1 >proof/native.log 2>&1 || { tail -100 proof/native.log;exit 1; }
 grep -Fq 'test result: ok. 1 passed; 0 failed' proof/native.log
 grep -Fq 'R380_REAL_PUBLIC_GENEROUS_HYDRATED_COLD restedPaidFourDay=32 originalE37 newE49 warmDryYoungOldHazardExpiryNeutral=96 unchangedWaterMineralIdentityRng=true' proof/native.log
else
 printf '%s\n' 'Old exact production source has no new cold policy; only new common coarse field harness registered. No old native suite replay.' >proof/native.log
fi
cmp crate/Cargo.lock proof/Cargo.lock
