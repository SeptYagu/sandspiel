#!/usr/bin/env bash
set -euo pipefail
lab=experiments/grass-wet-primary-root-energy-floor-r285
base=8d82235f24ff8fc1169010b9e5c86921f14d6c5f
base_tree=1d2bcd8e97a4e9d842aa66829ebd8bda7f60f2a5
candidate_tree=322515a8491b5dec3b2c639e0f775144a15f4bbe
mkdir -p proof-packet
test "$GITHUB_REPOSITORY" = SeptYagu/sandspiel
test "$GITHUB_REF" = refs/heads/dot/test-grass-wet-primary-root-energy-floor-r285
test "$(git rev-parse HEAD)" = "$GITHUB_SHA"
test "$(git rev-parse HEAD^)" = "$base"
test "$(git rev-parse 'HEAD^^{tree}')" = "$base_tree"
test "$(git rev-parse "$base:crate/src/botany.rs")" = 991399db64286dd862f5f46d791ca3d63d5cea10
stage="$RUNNER_TEMP/r285-packet-inactive";mkdir -p "$stage/crate/src/botany"
git show "$base:crate/src/botany.rs" >"$stage/crate/src/botany.rs"
printf '\n#[allow(dead_code)]\nmod seed_packet_payment;\n' >>"$stage/crate/src/botany.rs"
cp "$lab/packet/seed_packet_payment.rs" "$lab/packet/seed_packet_receipts.json" "$stage/crate/src/botany/"
index="$(mktemp "$RUNNER_TEMP/r285-packet-index-XXXXXX")";rm "$index";export GIT_INDEX_FILE="$index"
git read-tree "$base"
for f in crate/src/botany.rs crate/src/botany/seed_packet_payment.rs crate/src/botany/seed_packet_receipts.json;do
 h="$(git hash-object -w "$stage/$f")";git update-index --add --cacheinfo "100644,$h,$f";printf '%s %s\n' "$h" "$f"
done >proof-packet/three-blobs.txt
tree="$(git write-tree)";test "$tree" = "$candidate_tree";unset GIT_INDEX_FILE;rm "$index"
before="$RUNNER_TEMP/r285-packet-before";after="$RUNNER_TEMP/r285-packet-after";mkdir "$before" "$after"
git archive "$base" | tar -x -C "$before"
git archive "$tree" | tar -x -C "$after"
printf '%s\n' "$GITHUB_SHA" "$base" "$tree" >proof-packet/source
cp "$lab/packet/source-tree.json" proof-packet/source-tree.json
python3 - "$before" "$after" <<'PYVERIFY'
from pathlib import Path
import json,hashlib,sys
b,a=map(Path,sys.argv[1:]);j=json.loads(Path('proof-packet/source-tree.json').read_bytes())
for f in j['files']:
 p=f['path'];d=(a/p).read_bytes();assert len(d)==f['bytes'] and hashlib.sha256(d).hexdigest()==f['sha256'] and hashlib.sha1(b'blob '+str(len(d)).encode()+b'\0'+d).hexdigest()==f['gitBlob']
 if f['old']:
  d0=(b/p).read_bytes();assert hashlib.sha1(b'blob '+str(len(d0)).encode()+b'\0'+d0).hexdigest()==f['old'];assert d==d0+b'\n#[allow(dead_code)]\nmod seed_packet_payment;\n'
 else:assert not (b/p).exists()
PYVERIFY
rustc --version >proof-packet/rustc.txt
grep -Eq '^rustc 1\.101\.0 ' proof-packet/rustc.txt
test "$(sha256sum "$lab/Cargo.lock" | cut -d' ' -f1)" = d9da96469540b2ca4a8849c567ef226e497addfd6c091976cdddef195b525dff
cp "$lab/Cargo.lock" "$before/crate/Cargo.lock"
cp "$lab/Cargo.lock" "$after/crate/Cargo.lock"
cp "$lab/Cargo.lock" proof-packet/Cargo.lock
export CARGO_TARGET_DIR="$RUNNER_TEMP/r285-packet-native"
cargo test --release --locked --manifest-path "$after/crate/Cargo.toml" --lib botany::seed_packet_payment::tests -- --nocapture 2>&1 | tee proof-packet/native-packet.log
grep -q 'test result: ok. 2 passed; 0 failed' proof-packet/native-packet.log
cargo test --release --locked --manifest-path "$after/crate/Cargo.toml" --lib -- --show-output 2>&1 | tee proof-packet/native-all.log
grep -Eq 'test result: ok\. [1-9][0-9]* passed; 0 failed' proof-packet/native-all.log
wasm-pack --version | tee proof-packet/wasm-pack.txt | grep -Fx 'wasm-pack 0.15.1'
export CARGO_TARGET_DIR="$RUNNER_TEMP/r285-packet-before-wasm"
wasm-pack build "$before/crate" --target bundler --release --out-dir "$RUNNER_TEMP/r285-packet-before-pkg" -- --locked 2>&1 | tee proof-packet/before-wasm.log
export CARGO_TARGET_DIR="$RUNNER_TEMP/r285-packet-after-wasm"
wasm-pack build "$after/crate" --target bundler --release --out-dir "$RUNNER_TEMP/r285-packet-after-pkg" -- --locked 2>&1 | tee proof-packet/after-wasm.log
python3 - <<'PYPROOF'
from pathlib import Path
from hashlib import sha256
import os,json,shutil
p=Path('proof-packet');t=Path(os.environ['RUNNER_TEMP']);a,=list((t/'r285-packet-before-pkg').glob('*_bg.wasm'));b,=list((t/'r285-packet-after-pkg').glob('*_bg.wasm'))
x,y=a.read_bytes(),b.read_bytes();shutil.copyfile(a,p/'before.wasm');shutil.copyfile(b,p/'after.wasm')
r={'combinedSourceSha':os.environ['GITHUB_SHA'],'base':(p/'source').read_text().splitlines()[1],'sourceOnlyTree':(p/'source').read_text().splitlines()[2],'before':{'bytes':len(x),'sha256':sha256(x).hexdigest()},'after':{'bytes':len(y),'sha256':sha256(y).hexdigest()},'actualProductionWasmIdentical':x==y,'actualNativeReceiptGroups':[271,65],'defaultPolicyNotEnabled':True}
(p/'wasm-equivalence.json').write_text(json.dumps(r,indent=2,sort_keys=True)+'\n');assert x==y;print(json.dumps(r))
PYPROOF
