#!/usr/bin/env bash
set -euo pipefail
lab=.r321-proof/experiments/fungal-litter-daughter-r321
oldlab=.r321-proof/experiments/whole-seed-pocket-r316
src=e614268410156524599eac1d78f204b9e817d289
tree=1ee5e966ff4c34e70884cc944ecb43ce88589757
mkdir -p proof
test "$GITHUB_REPOSITORY" = SeptYagu/sandspiel;test "$GITHUB_REF" = refs/heads/dot/test-visible-seed-own-water-r292
test "$(git rev-parse HEAD)" = "$src";test "$(git rev-parse 'HEAD^{tree}')" = "$tree"
test "$(git -C .r321-proof rev-parse HEAD)" = "$GITHUB_SHA";test "$(git -C .r321-proof rev-parse HEAD^)" = 92d54f5ac9d574aeb9379919735f42f4d7d942c9;test -z "$(git diff --name-only)"
printf '%s\n' "$GITHUB_SHA" "$src" "$tree" >proof/source
for row in \
 '5ac1add7877c4a4396921fcf79612f8ff25e566f crate/Cargo.toml' \
 '28eb8e2a7c4b2f9fff2b55ad94d6393591e25407 crate/src/lib.rs' \
 'e2b9e105d1fc0e4801ba9c43b71336e6cfeb5309 crate/src/species.rs' \
 '42a6e3e1c1093708a7b7bac5e0a485023cbd2f82 crate/src/shared_bed.rs' \
 '7db64f242ab86fe99ab4f25fad1bfa9be9e28801 crate/src/lifetime.rs' \
 '884f0bcba3d7c3d544c904dbe7b55b98d7259e63 crate/src/fauna.rs' \
 '36cf8e9682bab5b266a531232598f9e45f186be4 crate/src/botany.rs';do
 read -r h p <<< "$row";test "$(git hash-object "$p")" = "$h"
done
orig=.prior210/experiments/stock-hundred-planted-field-r210
test "$(git -C .prior210 rev-parse HEAD)" = 682eb0e396ea8cbeb9fe4e0112adeb4a33de9a97
test "$(git hash-object "$orig/observe.patch")" = b58db4b583477a0cbc2d7c73707fd21125eae8f7
test "$(git hash-object "$orig/native.rs")" = c1f5d6fa382d6b1b19d597e76004a73e4bea8e16
(cd prior && sha256sum --strict --check evidence.sha256)
test "$(sha256sum prior/evidence.sha256|cut -d' ' -f1)" = 391bf100ce2aa071678c0daf2ae93bef473b5fd677682b8f3ef953222d3d9e6c
test "$(head -1 prior/source)" = b03cd193792a561db0993b77c28a6aea4dc3b314
test "$(sed -n '2p' prior/source)" = "$src";test "$(sed -n '3p' prior/source)" = "$tree"
test "$(sha256sum prior/sandtable-native|cut -d' ' -f1)" = b197e4a033437044ba537c2e05083d8e540e15ca538a608d174b77fc97fd028c
test "$(sha256sum prior/Cargo.lock|cut -d' ' -f1)" = c7a2ba89d39d6dbcae7c84d3338554f8f1a0dba7e05ab94288f90f8b4058da88
cp prior/Cargo.lock crate/Cargo.lock;cp crate/Cargo.lock proof/Cargo.lock
rustc --version >proof/rustc.txt;cmp proof/rustc.txt prior/rustc.txt
git apply --check "$orig/observe.patch";git apply "$orig/observe.patch"
git apply --check "$oldlab/overlay.patch";git apply "$oldlab/overlay.patch"
cp "$oldlab/observer.rs" crate/src/lifetime/stock_hundred_planted_r210.rs
git diff -- crate/src >proof/actual-original-r316b-overlay.diff
cmp proof/actual-original-r316b-overlay.diff prior/actual-research-only-overlay.diff
cmp crate/src/shared_bed.rs prior/actual-shared-bed.rs
cmp crate/src/lifetime/stock_hundred_planted_r210.rs prior/actual-native-field-observer.rs
test "$(sha256sum crate/src/species.rs|cut -d' ' -f1)" = a81372031537ddb6150e023394b9c932c51e1c0a03a4df3462115e22669cc1e1
git apply --check "$lab/overlay.patch";git apply "$lab/overlay.patch"
git diff -- crate/src >proof/actual-original-corrected-fungal-overlay.diff
cp crate/src/botany.rs proof/actual-botany.rs
(cd old-failure && sha256sum --strict --check evidence.sha256)
test "$(sha256sum old-failure/evidence.sha256|cut -d' ' -f1)" = 29012e06fda4d147abdb64328bb483b0798e08fb66239a93ee11ea7ae03fc83f
test "$(head -1 old-failure/source)" = 92d54f5ac9d574aeb9379919735f42f4d7d942c9
cmp crate/src/shared_bed.rs old-failure/actual-shared-bed.rs
cmp crate/src/lifetime/stock_hundred_planted_r210.rs old-failure/actual-native-field-observer.rs
python3 - <<'PYTEST'
from pathlib import Path
old=Path('old-failure/actual-botany.rs').read_text();new=Path('proof/actual-botany.rs').read_text()
cut='#[cfg(test)]\nmod r321_fungal_litter_daughter_guard'
assert old.split(cut)[0]==new.split(cut)[0]
before='let age=match mode{1=>1,2=>13,_=>3};s.u.restore_simulation_ticks(age*lifecycle::TICKS_PER_PHASE);'
after='''let age=match mode{1=>1,2=>20,_=>3};s.u.restore_simulation_ticks(age*lifecycle::TICKS_PER_PHASE);
        assert!(match mode{
            1=>matches!(lifecycle::stage_at(&s.u,i),Stage::Young),
            2=>matches!(lifecycle::stage_at(&s.u,i),Stage::Old),
            _=>matches!(lifecycle::stage_at(&s.u,i),Stage::Mature),
        },"actual native lifecycle fixture mode {} age {}",mode,age);'''
assert old.count(before)==1 and old.replace(before,after)==new
print('Only explicitly old fungus fixture and direct actual stage assertion corrected; previous physical candidate source byte-identical.')
PYTEST
# Pure actual field observations added before the first ever field execution;
# prove exact old physical fauna and corrected field observer by patch reversal.
test "$(sha256sum crate/src/fauna.rs|cut -d' ' -f1)" = da9add8c68c79ccefb468fc8a70ba14b4d5a32c365cd3eee2634d4eabab3f5e4
test "$(sha256sum crate/src/lifetime/stock_hundred_planted_r210.rs|cut -d' ' -f1)" = 11f9b9706a382ab79861138762ca3bed15c3c9b624ee63bc56479351e0c7a901
git apply --check "$lab/passive-observer.patch";git apply "$lab/passive-observer.patch"
test "$(sha256sum crate/src/fauna.rs|cut -d' ' -f1)" = ec17824368b1b6e0f66c2a439cccfd9b8878af24d817c427cb5f0c2a84935787
test "$(sha256sum crate/src/lifetime/stock_hundred_planted_r210.rs|cut -d' ' -f1)" = 64dae612ec4b9ab172b15d182d17a70739e4ded4ddce79f7033281fe2e3d6aba
python3 - <<'PYPASS'
from pathlib import Path
x=Path('crate/src/fauna.rs').read_text()
a='    #[cfg(test)]\n    let r321_fungal_meal=crate::lifetime::stock_hundred_planted_r210::r321_fungal_meal_before(u,i,j);\n'
b='    #[cfg(test)]\n    crate::lifetime::stock_hundred_planted_r210::r321_fungal_meal_after(u,i,j,r321_fungal_meal);\n'
import hashlib
assert x.count(a)==x.count(b)==1
assert hashlib.sha256(x.replace(a,'').replace(b,'').encode()).hexdigest()=='da9add8c68c79ccefb468fc8a70ba14b4d5a32c365cd3eee2634d4eabab3f5e4'
print('Fauna shipping/actual physical code projection identical; only cfg(test) passive before/after the existing real meal.')
PYPASS
git diff -- crate/src >proof/actual-research-only-overlay.diff
cp crate/src/fauna.rs proof/actual-fungal-observer-fauna.rs
cp crate/src/lifetime/stock_hundred_planted_r210.rs proof/actual-native-field-observer.rs
cp crate/src/shared_bed.rs proof/actual-shared-bed.rs
export CARGO_TARGET_DIR="$(mktemp -d "$RUNNER_TEMP/fungal-brood-XXXXXXXX")/target"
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
proof/sandtable-native --show-output --test-threads=1 >proof/native-full.log 2>&1 || { tail -160 proof/native-full.log;exit 1; }
grep -E '^test result: ok\.[ ]+[0-9]+ passed; 0 failed;' proof/native-full.log
python3 - <<'PY'
import re
def passed(p):return set(re.findall(r'^test (\S+) \.\.\. ok$',open(p).read(),re.M))
old=passed('prior/native-full.log');new=passed('proof/native-full.log')
newtests={'botany::r321_fungal_litter_daughter_guard::r321_real_mature_paid_litter_daughters_are_distinct_not_vegetative_renaming'}
assert len(old)==202 and old<=new and new-old==newtests,(len(old),len(new),sorted(old-new),sorted(new-old))
print('All',len(old),'previous real native tests plus',len(newtests),'genuine fungal independent paid litter daughter test; previous physical seed controls unchanged.')
PY
grep -Fq 'R321_ACTUAL_FUNGAL_LITTER_DAUGHTER pairs=768 independent=' proof/native-full.log
cmp crate/Cargo.lock proof/Cargo.lock
