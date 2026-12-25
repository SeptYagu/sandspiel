#!/usr/bin/env bash
set -euo pipefail
lab=.r325-proof/experiments/optional-paid-fungal-r325
src=fe87ae05f3628958dc3c56ad44ca286dbdfa5196
tree=e62d28d5f2cced167b6e0d7a88b068929eec96d6
base=12d2434678dbd2cefd65f52856a7c9ed2c05b459
mkdir -p proof-on
test "$GITHUB_REPOSITORY" = SeptYagu/sandspiel;test "$GITHUB_REF" = refs/heads/dot/test-visible-seed-own-water-r292
test "$(git rev-parse HEAD)" = "$src";test "$(git rev-parse HEAD^)" = "$base";test "$(git rev-parse 'HEAD^{tree}')" = "$tree"
test "$(git -C .r325-proof rev-parse HEAD)" = "$GITHUB_SHA";test -z "$(git diff --name-only)"
printf '%s\n' "$GITHUB_SHA" "$src" "$tree" "$base" on >proof-on/source
printf '%s\n' crate/Cargo.toml crate/src/botany.rs | diff - <(git diff --name-only HEAD^ HEAD | LC_ALL=C sort)
test "$(git hash-object crate/Cargo.toml)" = 986acd98805d0e0824ee3124ac06531e256c40c5
test "$(git hash-object crate/src/botany.rs)" = f06f9ca5e05ed6952e0b253743bb7cc60be8e47b
test "$(git hash-object .github/workflows/uz801-release.yml)" = 26267c49aa72e5fab9d9df69f7fe6de040e46ea1
(cd prior-public-source && sha256sum --strict --check evidence.sha256)
test "$(sha256sum prior-public-source/Cargo.lock|cut -d' ' -f1)" = c7a2ba89d39d6dbcae7c84d3338554f8f1a0dba7e05ab94288f90f8b4058da88
cp prior-public-source/Cargo.lock crate/Cargo.lock
cp crate/Cargo.lock crate/Cargo.toml crate/src/botany.rs proof-on/
rustc --version >proof-on/rustc.txt;cmp proof-on/rustc.txt prior-public-source/rustc.txt
wasm-pack --version >proof-on/wasm-pack.txt;cmp proof-on/wasm-pack.txt prior-public-source/wasm-pack.txt
export GITHUB_SHA="$src"
# Exact intentional-ON shipping source before any diagnostic test append.
wasm-pack build ./crate --target bundler --release --out-dir "$RUNNER_TEMP/r325-on" -- --features paid-fungal-litter-daughter >proof-on/wasm-build.log 2>&1
shopt -s nullglob
w=("$RUNNER_TEMP"/r325-on/*_bg.wasm);test "${#w[@]}" = 1
cp "${w[0]}" proof-on/actual.wasm
cmp crate/Cargo.lock proof-on/Cargo.lock;test -z "$(git diff --name-only)"
set +e
cargo test --release --locked --manifest-path crate/Cargo.toml --lib --features paid-fungal-litter-daughter -- --show-output --test-threads=1 >proof-on/native-full.log 2>&1
native_code=$?
set -e
printf '%s\n' "$native_code" >proof-on/native-full-exit.txt
grep -Fq 'test botany::paid_fungal_litter_option_tests::actual_paid_fungal_litter_option_only_mature_real_independent_daughters ... ok' proof-on/native-full.log
grep -Fxq 'ACTUAL_PAID_FUNGAL_LITTER_OPTION cases=768 true_independent=[22, 0, 0, 0, 0, 0, 22, 0] vegetative=[0, 22, 22, 22, 0, 0, 0, 0] material_and_energy_closed=true' proof-on/native-full.log
grep '^ENGINE_PARITY ' proof-on/native-full.log >proof-on/original-parity.txt
# A deliberate alternate mode may change a historical fixed default replay hash.
# Never erase that original result. Only fill genuinely missing intentional-ON
# parity sizes, with the same engine and actual separate native/WASM proof.
python3 - <<'PY'
from pathlib import Path
import collections,json
p=Path('proof-on');rows=(p/'original-parity.txt').read_text().splitlines();c=collections.Counter(int(x.split()[1])for x in rows)
cases=[(93,79,0,512),(300,300,30,160),(450,450,12,160)];missing=[]
for w,h,day,steps in cases:
 assert c[w] in (0,steps//8),(w,c[w])
 if c[w]==0:missing.append((w,h,day,steps))
assert set(c)<=set(x[0]for x in cases)
(p/'actual-parity-missing.json').write_text(json.dumps({'oldCounts':dict(c),'unrunSizes':missing},indent=2)+'\n')
if missing:
 rust='\n#[test]\nfn r325_actual_feature_missing_native_parity(){\n'
 for w,h,d,n in missing:rust+=f'    assert_eq!(replay({w},{h},{d},{n},false,true,true).len(),{n//8});\n'
 rust+='}\n'
 Path('crate/src/replay.rs').open('a').write(rust)
PY
if ! git diff --quiet -- crate/src/replay.rs;then
 git diff -- crate/src/replay.rs >proof-on/test-only-parity-append.diff
 cargo test --release --locked --manifest-path crate/Cargo.toml --lib --features paid-fungal-litter-daughter replay::r325_actual_feature_missing_native_parity -- --exact --nocapture >proof-on/native-missing.log 2>&1 || { cat proof-on/native-missing.log;exit 1; }
 grep -Fq 'test result: ok. 1 passed; 0 failed' proof-on/native-missing.log
 grep '^ENGINE_PARITY ' proof-on/native-missing.log >proof-on/supplemental-parity.txt
 git restore crate/src/replay.rs
else
 : >proof-on/supplemental-parity.txt
fi
test -z "$(git diff --name-only)"
python3 - <<'PY'
from pathlib import Path
p=Path('proof-on');a=(p/'original-parity.txt').read_text().splitlines()+(p/'supplemental-parity.txt').read_text().splitlines()
rows=[]
for w,n in [(93,64),(300,20),(450,20)]:
 b=[x for x in a if x.startswith(f'ENGINE_PARITY {w} ')];assert len(b)==n and [int(x.split()[2])for x in b]==list(range(8,n*8+1,8));rows+=b
assert len(rows)==len(a)==104
(p/'native-parity.txt').write_text('\n'.join(rows)+'\n')
PY
node "$lab/on-parity.cjs" proof-on/actual.wasm proof-on/native-parity.txt >proof-on/actual-wasm-parity.json
old=(old-public-dist/*.module.wasm);test "${#old[@]}" = 1
cat "$lab/native-engine-witness.rs" >>crate/src/botany.rs
cargo test --release --locked --manifest-path crate/Cargo.toml --lib --features paid-fungal-litter-daughter botany::actual_paid_fungal_full_engine_native_witness -- --exact --nocapture >proof-on/native-full-engine.log 2>&1 || { cat proof-on/native-full-engine.log;exit 1; }
grep -Fq 'test result: ok. 1 passed; 0 failed' proof-on/native-full-engine.log
git restore crate/src/botany.rs
node "$lab/actual-wasm-boundaries.cjs" "${old[0]}" proof-on/actual.wasm on proof-on/native-full-engine.log >proof-on/actual-wasm-boundaries.json
test "$(git rev-parse HEAD)" = "$src";cmp crate/Cargo.lock proof-on/Cargo.lock;test -z "$(git diff --name-only)"
python3 - <<'PY'
from pathlib import Path
import re,json
p=Path('proof-on');s=(p/'native-full.log').read_text();n=int((p/'native-full-exit.txt').read_text())
old=Path('prior-public-source/native-ecology.log').read_text()
names=lambda x:set(re.findall(r'^test (\S+) \.\.\. ok$',x,re.M))
a,b=names(old),names(s);new='botany::paid_fungal_litter_option_tests::actual_paid_fungal_litter_option_only_mature_real_independent_daughters'
assert len(a)==200 and new in b
fails=re.findall(r'^test (\S+) \.\.\. FAILED$',s,re.M)
if n==0:assert not fails and b==a|{new}
else:
 assert fails==['replay::native_replay'] and b==(a-{fails[0]})|{new},(n,fails,sorted(a-b),sorted(b-a))
 # Fixed historical default replay assertion may intentionally differ on ON;
 # actual complete native-to-WASM parity and direct controls are separate.
v={'actualNativeOriginalExit':n,'actualOriginalFailedTests':fails,'actualOriginalNativePassing':len(b),
   'actualIntentionalOnlyDefaultReplayMismatch':bool(fails),'actualNativeWasmParity':104,
   'actualDirectOnNativeControls':768,'actualNoOtherOriginalTestsFailed':True}
(p/'native-outcome.json').write_text(json.dumps(v,indent=2,sort_keys=True)+'\n')
PY
