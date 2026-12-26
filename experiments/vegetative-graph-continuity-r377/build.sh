#!/usr/bin/env bash
set -euo pipefail
lab=.next-proof/experiments/vegetative-graph-continuity-r377
src=487829c2306577b865e9ca0add3657da7ddad113
tree=d2a11a3681add01af0df8e35a6458ed5f7cf8156
mkdir -p proof
test "$GITHUB_REPOSITORY" = SeptYagu/sandspiel;test "$GITHUB_REF" = refs/heads/dot/test-visible-seed-own-water-r292
test "$(git rev-parse HEAD)" = "$src";test "$(git rev-parse 'HEAD^{tree}')" = "$tree";test "$(git -C .next-proof rev-parse HEAD)" = "$GITHUB_SHA";test -z "$(git diff --name-only)"
printf '%s\n' "$GITHUB_SHA" "$src" "$tree" >proof/source
(cd prior && sha256sum --strict --check evidence.sha256)
test "$(head -1 prior/source)" = 52e8c2d461a6e3125f12deeb1d8883cb078740d1
test "$(sed -n '2p' prior/source)" = "$src";test "$(sed -n '3p' prior/source)" = "$tree"
test "$(sha256sum prior/evidence.sha256|cut -d' ' -f1)" = b3cf0fbea0cee8f215e219e044d1746a0286de61c678f6133d136af50a27d6d0
test "$(sha256sum prior/Cargo.lock|cut -d' ' -f1)" = a70fee1f7582c1e1be6b099a11bc65d85bbaedac690da15b8034f067a23befdd
test "$(cat prior/binary.sha256)" = 0f10464d324880f3b483ed74e081cd85639672859a9b0e622b2019cd5c8f6bdc
grep -Fq 'R376_ACTUAL_ATOMIC_HOST parkedMiteConsumption=32 actualHazardProjection=32 actualDetachmentProjection=32 trueNeighborReplacementRejected=32 identicalPhysicalIdentityAndRng=true' prior/native.log
cp prior/Cargo.lock crate/Cargo.lock;cp crate/Cargo.lock proof/Cargo.lock;rustc --version >proof/rustc.txt;cmp prior/rustc.txt proof/rustc.txt
cp prior/evidence.sha256 proof/original-r376-evidence.sha256;cp prior/source proof/original-r376-source
for f in lib.rs botany.rs fauna.rs lifetime.rs shared_bed.rs;do cp "prior/$f" "crate/src/$f";done
cp prior/quarter_bridge.rs crate/src/botany/quarter_bridge.rs
cp prior/r364_appetite_field.rs crate/src/lifetime/r364_appetite_field.rs
cp prior/seed_packet_payment.rs crate/src/botany/seed_packet_payment.rs
test "$(sha256sum crate/src/lifetime.rs|cut -d' ' -f1)" = 17e6f02204b1e212c86075c6b18e679e7554ebce7099a2c63323fbb36691f466
test "$(sha256sum crate/src/shared_bed.rs|cut -d' ' -f1)" = 16f8b18c2e5c5065598ff9a06eb78e53de3a586bf3c38874f025c3eacbc25247
test "$(sha256sum crate/src/botany/quarter_bridge.rs|cut -d' ' -f1)" = 4ad89ebf2a961f8de4e03e3b1475646c62274202584a8b5b879a5359c100defa
test "$(sha256sum crate/src/botany/seed_packet_payment.rs|cut -d' ' -f1)" = 8219fc89f2ee5c23b5333a40533be7fb5cb0546ae7296d4d03d291af7c08c16b
test "$(sha256sum crate/src/lifetime/r364_appetite_field.rs|cut -d' ' -f1)" = 11b82fa3bb7566cc6c1ab48464a4df02922f2ead6036229f7ba844a11b14f7a2
cp "$lab/lifetime.rs" crate/src/lifetime.rs
cp "$lab/quarter_bridge.rs" crate/src/botany/quarter_bridge.rs
cp "$lab/field.rs" crate/src/lifetime/r364_appetite_field.rs
python3 - <<'PY'
from pathlib import Path
import difflib
paths={'lifetime.rs':'lifetime.rs','quarter_bridge.rs':'botany/quarter_bridge.rs','r364_appetite_field.rs':'lifetime/r364_appetite_field.rs'}
rows=[]
for n,p in paths.items():
 old=Path('prior',n).read_text();new=Path('crate/src',p).read_text();assert old!=new
 rows.extend(difflib.unified_diff(old.splitlines(keepends=True),new.splitlines(keepends=True),fromfile='sealed-r376/'+n,tofile='new-r377/'+n))
Path('proof/actual-graph-proof-and-continuity-observer.diff').write_text(''.join(rows))
PY
for f in lib.rs botany.rs fauna.rs shared_bed.rs;do cmp "crate/src/$f" "prior/$f";done
cmp crate/src/botany/seed_packet_payment.rs prior/seed_packet_payment.rs
cp crate/src/lib.rs crate/src/botany.rs crate/src/fauna.rs crate/src/lifetime.rs crate/src/botany/quarter_bridge.rs crate/src/lifetime/r364_appetite_field.rs crate/src/botany/seed_packet_payment.rs crate/src/shared_bed.rs proof/
export CARGO_TARGET_DIR="$(mktemp -d "$RUNNER_TEMP/r377-native-XXXXXXXX")/target"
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
proof/sandtable-native lifetime::r377_actual_vegetative_graph_square_paths_and_neighbor_replacement --exact --nocapture --test-threads=1 >proof/native.log 2>&1 || { tail -100 proof/native.log;exit 1; }
grep -Fq 'test result: ok. 1 passed; 0 failed' proof/native.log
grep -Fq 'R377_ACTUAL_VEGETATIVE_GRAPH squarePaths=32 realIntermediateReplacementNoProof=32 independentSameStampNoProof=32 samePhysicalIdentityAndRng=true' proof/native.log
cmp crate/Cargo.lock proof/Cargo.lock
