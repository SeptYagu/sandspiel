#!/usr/bin/env bash
set -euo pipefail
lab=.r318-proof/experiments/mite-all-generation-food-r318
src=5cb81060dec156b9c3192f00fdd579b1a1d6621c
tree=826e480b79b182483c8b572a928661675d4957f6
mkdir -p proof
test "$GITHUB_REPOSITORY" = SeptYagu/sandspiel;test "$GITHUB_REF" = refs/heads/dot/test-visible-seed-own-water-r292
test "$(git rev-parse HEAD)" = "$src";test "$(git rev-parse 'HEAD^{tree}')" = "$tree"
test "$(git -C .r318-proof rev-parse HEAD)" = "$GITHUB_SHA";test -z "$(git diff --name-only)"
printf '%s\n' "$GITHUB_SHA" "$src" "$tree" >proof/source
(cd old-build && sha256sum --strict --check evidence.sha256)
test "$(sha256sum old-build/evidence.sha256|cut -d' ' -f1)" = 8d7a194edfa51a1272f04509913fae5197943c6d22c4f74e25fd1fd24e0cda77
test "$(head -1 old-build/source)" = 8d0ee7c0cb76b328d956937e78e9f3b52950b5c6
test "$(sed -n '2p' old-build/source)" = "$src";test "$(sed -n '3p' old-build/source)" = "$tree"
test "$(sha256sum old-build/sandtable-native|cut -d' ' -f1)" = 1236da6fbe5981c9d21f7101b90f6a40b5ac96becd70c7fd68bd6bef322cff6b
grep -Fq 'test result: ok. 201 passed; 0 failed; 23 ignored;' old-build/native-full.log
cp old-build/Cargo.lock crate/Cargo.lock;cp crate/Cargo.lock proof/Cargo.lock
rustc --version | tee proof/rustc.txt;cmp proof/rustc.txt old-build/rustc.txt
# Recreate the entire prior exact instrument and match the real original tracked
# diff plus both untracked observers archived by the actual prior CI compilation.
python3 "$lab/../mite-metabolic-demand-r315/instrument.py" crate/src "$lab/../mite-metabolic-demand-r315"
git diff -- crate/src >proof/prior-exact-transform.diff;cmp proof/prior-exact-transform.diff old-build/test-only-instrument.diff
cmp crate/src/fauna/mite_window_observation.rs old-build/mite_window_observation.rs
cmp crate/src/lifetime/mite_founder_window_diagnosis.rs old-build/mite_founder_window_diagnosis.rs
for n in fauna.rs botany.rs shared_bed.rs lifetime.rs;do sha256sum "crate/src/$n";done >proof/prior-transformed-sources.sha256
python3 "$lab/instrument.py" crate/src "$lab" --already-transformed
tail -3 proof/prior-transformed-sources.sha256 | sha256sum --strict --check -
python3 - <<'PY2'
from pathlib import Path
import hashlib
q=Path('crate/src/fauna.rs').read_bytes();line=b'    mite_window_observation::r318_litter_availability(u,i,x,y,mature,t);\n';assert q.count(line)==1;assert hashlib.sha256(q.replace(line,b'')).hexdigest()==Path('proof/prior-transformed-sources.sha256').read_text().splitlines()[0].split()[0]
p=Path('crate/src/lifetime/mite_founder_window_diagnosis.rs');q=Path('old-build/mite_founder_window_diagnosis.rs');assert p.read_text().replace(',"actualAllMiteMealReceipts":screen.all_mite_meals,"actualMineralOnlyAdjacentLitterAvailability":fauna::mite_window_observation::r318_litter_report(screen)','',1)==q.read_text()
PY2
git diff -- crate/src >proof/test-only-instrument.diff
cp crate/src/fauna/mite_window_observation.rs crate/src/lifetime/mite_founder_window_diagnosis.rs proof/
export CARGO_TARGET_DIR="$(mktemp -d "$RUNNER_TEMP/mite-all-meal-XXXXXXXX")/target"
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
cp "$bin" proof/sandtable-native;sha256sum proof/sandtable-native | cut -d' ' -f1 >proof/binary.sha256;cmp crate/Cargo.lock proof/Cargo.lock
# Prior 201 unchanged native tests are retained, not run again. Newly active
# observer must be independently tested against the exact original neutral world.
(cd old-grass && sha256sum --strict --check evidence.sha256)
test "$(sha256sum old-grass/evidence.sha256|cut -d' ' -f1)" = 50f267490070c5cc7155f671a05bbdfcf4124d74aa9db55f90c271ec7ef46b6e
test "$(sha256sum old-grass/opening.json|cut -d' ' -f1)" = 3d4c4ed4f795aa52871c23f8d00f9b617a774a7d6fde43794b76d23c2683dd6f
cp old-grass/opening.json proof/neutral-opening.json
export MITE_F0_WORLD="$PWD/proof/neutral-opening.json"
proof/sandtable-native lifetime::mite_founder_window_diagnosis::actual_founder_window_observation_is_neutral --exact --ignored --nocapture --test-threads=1 >proof/neutral.log 2>&1 || { tail -120 proof/neutral.log;exit 1; }
grep -Fq 'test result: ok. 1 passed; 0 failed' proof/neutral.log
grep -Fx 'MITE_WINDOW_NEUTRAL ad697a95eed60f05d5f69c3014c42c9cc5f7a56df527170bb57d77440d0c6006 real_windows=400' proof/neutral.log >proof/actual-neutral-receipt.txt
grep -Fx 'MITE_WINDOW_NEUTRAL ad697a95eed60f05d5f69c3014c42c9cc5f7a56df527170bb57d77440d0c6006 real_windows=400' old-grass/neutral.log >proof/old-neutral-receipt.txt
cmp proof/actual-neutral-receipt.txt proof/old-neutral-receipt.txt
sha256sum old-build/evidence.sha256 old-build/native-full.log old-grass/evidence.sha256 >proof/historical-evidence.sha256
