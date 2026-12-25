#!/usr/bin/env bash
set -euo pipefail
lab=.r325-proof/experiments/optional-paid-fungal-r325
src=26dbb6e1b7664ad53bda84ccddbb37ea78d86c88
tree=7ddec4b1f0d2b08586db08db2508aea3efcfafde
original_src=fe87ae05f3628958dc3c56ad44ca286dbdfa5196
original_tree=e62d28d5f2cced167b6e0d7a88b068929eec96d6
base=12d2434678dbd2cefd65f52856a7c9ed2c05b459
original=3f8db55d619482f8e69188149e12787257a1c5e3
mkdir -p proof-on-semantic
test "$GITHUB_REPOSITORY" = SeptYagu/sandspiel
test "$GITHUB_REF" = refs/heads/dot/test-visible-seed-own-water-r292
test "$(git rev-parse HEAD)" = "$src"
test "$(git rev-parse HEAD^)" = "$base"
test "$(git rev-parse 'HEAD^{tree}')" = "$tree"
test "$(git -C .r325-proof rev-parse HEAD)" = "$GITHUB_SHA"
test "$(git -C .r325-proof rev-parse HEAD^)" = "$original"
test -z "$(git diff --name-only)"
test "$(git hash-object crate/Cargo.toml)" = 986acd98805d0e0824ee3124ac06531e256c40c5
test "$(git hash-object crate/src/botany.rs)" = 236900e953b72c26dba4600c33edc993f0211d03
printf '%s\n' "$GITHUB_SHA" "$src" "$tree" "$base" "$original" "$original_src" "$original_tree" >proof-on-semantic/source
(cd prior-original-on && sha256sum --strict --check evidence.sha256)
(cd prior-public-source && sha256sum --strict --check evidence.sha256)
test "$(sha256sum prior-original-on/evidence.sha256|cut -d' ' -f1)" = ebd5871420ab9eae1a460a606da9f0db9385fd28da8b128b74ce080f7b1d011e
test "$(sha256sum prior-original-on/actual.wasm|cut -d' ' -f1)" = d203acff1ecc54f51b8ae0ef939d748877a67a86820eb2b69d9d4deba5d75c74
printf '%s\n' "$original" "$original_src" "$original_tree" "$base" on | diff - prior-original-on/source
test "$(git hash-object prior-original-on/botany.rs)" = f06f9ca5e05ed6952e0b253743bb7cc60be8e47b
cmp crate/Cargo.toml prior-original-on/Cargo.toml
cmp prior-original-on/Cargo.lock prior-public-source/Cargo.lock
cp prior-original-on/Cargo.lock crate/Cargo.lock
rustc --version >proof-on-semantic/rustc.txt
cmp proof-on-semantic/rustc.txt prior-original-on/rustc.txt
cp crate/Cargo.lock proof-on-semantic/Cargo.lock
cp crate/src/botany.rs crate/Cargo.toml proof-on-semantic/
# Exact shipping source is the original tested runtime, with only the two
# mode-specific lines within original cfg(test) mod and one new cfg(test) helper.
python3 - <<'PY2'
from pathlib import Path
import hashlib,json
old=Path('prior-original-on/botany.rs').read_text()
new=Path('crate/src/botany.rs').read_text()
helper=Path('.r325-proof/experiments/optional-paid-fungal-r325/on-dormancy-witness.rs').read_text()
a='    fn mycelium_preserves_colony_age_and_dormancy_does_not_rejuvenate() {\n        let mut samples=0;'
b='    fn mycelium_preserves_colony_age_and_dormancy_does_not_rejuvenate() {\n        #[cfg(feature="paid-fungal-litter-daughter")] { super::actual_paid_fungal_litter_option_dormancy_and_assigned_expiry(); } #[cfg(not(feature="paid-fungal-litter-daughter"))] { let mut samples=0;'
c='        assert!(samples>0);\n    }\n\n    #[test]\n    fn vegetative_shoots_share_the_parent_age_and_expired_cells_recycle()'
d='        assert!(samples>0); }\n    }\n\n    #[test]\n    fn vegetative_shoots_share_the_parent_age_and_expired_cells_recycle()'
assert old.count(a)==old.count(c)==1 and old.replace(a,b).replace(c,d)+helper==new
assert helper.index('#[cfg(all(test,feature="paid-fungal-litter-daughter"))]')<helper.index('fn actual_paid_fungal_litter_option_dormancy_and_assigned_expiry()')
assert old.count('\n')==new[:-len(helper)].count('\n')
lin=[i+1 for i,(x,y)in enumerate(zip(old.splitlines(),new.splitlines()))if x!=y]
assert lin==[942,967] and old.index('#[cfg(test)]\nmod tests')<old.index(a)<old.index(c)
v={'oldSource':'fe87ae05f3628958dc3c56ad44ca286dbdfa5196','newActualSource':'26dbb6e1b7664ad53bda84ccddbb37ea78d86c88','oldBotanySHA256':hashlib.sha256(old.encode()).hexdigest(),
 'newBotanySHA256':hashlib.sha256(new.encode()).hexdigest(),'actualChangedOldLinesInsideExistingCfgTestModule':lin,'existingRuntimeLinePositionsIdentical':True,
 'onlyModeSpecificOriginalTestAndNewCfgTestHelper':True,'cargoIdentical':True,'oldOFFOriginalAssertionsRetained':True}
Path('proof-on-semantic/runtime-projection.json').write_text(json.dumps(v,indent=2,sort_keys=True)+'\n')
PY2

# The sole intended-ON old test has actual inherited versus independent stamp mismatch.
# Preserve exact original receipts and 200 other passing tests; do not recompile old
# shipping WASM or rerun already successful 104 and 768+768 native/WASM controls.
python3 - <<'PY2'
from pathlib import Path
import re,json
d=Path('prior-original-on');p=Path('proof-on-semantic');s=(d/'native-full.log').read_text();n=int((d/'native-full-exit.txt').read_text())
old=Path('prior-public-source/native-ecology.log').read_text()
names=lambda x:set(re.findall(r'^test (\S+) \.\.\. ok$',x,re.M))
a,b=names(old),names(s)
new='botany::paid_fungal_litter_option_tests::actual_paid_fungal_litter_option_only_mature_real_independent_daughters'
failed='botany::tests::mycelium_preserves_colony_age_and_dormancy_does_not_rejuvenate'
fails=re.findall(r'^test (\S+) \.\.\. FAILED$',s,re.M)
assert n!=0 and len(a)==200 and fails==[failed] and b==a-{failed}|{new}
assert 'assertion `left == right` failed\n  left: 1\n right: 5' in s.replace('  right:', ' right:')
assert 'test result: FAILED. 200 passed; 1 failed; 21 ignored' in s
assert 'ACTUAL_PAID_FUNGAL_LITTER_OPTION cases=768 true_independent=[22, 0, 0, 0, 0, 0, 22, 0] vegetative=[0, 22, 22, 22, 0, 0, 0, 0] material_and_energy_closed=true' in s
x=json.loads((d/'actual-wasm-parity.json').read_text())
assert x['actualNativeWasmParity']==104 and x['actualBrushDebitsAndUndo']
assert x['actualRows']==(d/'native-parity.txt').read_text().splitlines()
y=json.loads((d/'actual-wasm-boundaries.json').read_text())
assert y['actualNativeFullEngineWasmEqual']==768 and y['actualABIMatches']
assert y['actualPaidIndependentByMode']==[25,0,0,0,0,0,25,0]
assert len(y['rows'])==768 and all(r['actualWholeStateEqual']==(not r['actualPaidIndependent'])for r in y['rows'])
v={'actualNativeOriginalExit':n,'actualOriginalFailedTests':fails,'actualOriginalNativePassing':len(b),
   'actualOriginalFailureRetained':True,'actualOriginalFailureMatureAssignedNewStamp':[1,5],
   'actualIntentionalOnlyMatureLitterIndependentAgeMismatch':True,'actualNativeWasmParity':104,
   'actualDirectOnNativeControls':768,'actualNoOtherOriginalTestsFailed':True}
(p/'original-outcome.json').write_text(json.dumps(v,indent=2,sort_keys=True)+'\n')
PY2
# Run the same actual old named test under both feature states on the
# exact new persisted source, not a temporary alternate harness.
export GITHUB_SHA="$src"
name=botany::tests::mycelium_preserves_colony_age_and_dormancy_does_not_rejuvenate
cargo test --release --locked --manifest-path crate/Cargo.toml --lib "$name" -- --exact --nocapture >proof-on-semantic/native-dormancy-off.log 2>&1 || { cat proof-on-semantic/native-dormancy-off.log;exit 1; }
grep -Fq 'test result: ok. 1 passed; 0 failed' proof-on-semantic/native-dormancy-off.log
cargo test --release --locked --manifest-path crate/Cargo.toml --lib --features paid-fungal-litter-daughter "$name" -- --exact --nocapture >proof-on-semantic/native-dormancy-on.log 2>&1 || { cat proof-on-semantic/native-dormancy-on.log;exit 1; }
grep -Fq 'test result: ok. 1 passed; 0 failed' proof-on-semantic/native-dormancy-on.log
test "$(git rev-parse HEAD)" = "$src"
test "$(git hash-object crate/src/botany.rs)" = 236900e953b72c26dba4600c33edc993f0211d03
test -z "$(git diff --name-only)"
cmp crate/Cargo.lock proof-on-semantic/Cargo.lock
python3 - <<'PY2'
from pathlib import Path
import json,re
p=Path('proof-on-semantic');s=(p/'native-dormancy-on.log').read_text()
matches=re.findall(r'R325B_ACTUAL_OPTION_DORMANCY_AND_ASSIGNED_EXPIRY cases=192 vegetative_same_age=(\d+) paid_independent_own_age=(\d+) material_closed=true',s)
assert len(matches)==1 and all(int(x)>0 for x in matches[0]);m=(None,*matches[0])
assert 'R325B_ACTUAL_OPTION_DORMANCY_AND_ASSIGNED_EXPIRY' not in (p/'native-dormancy-off.log').read_text()
v=json.loads((p/'original-outcome.json').read_text())
v.update(actualNewSource='26dbb6e1b7664ad53bda84ccddbb37ea78d86c88',actualTargetedOriginalNamedTestOFFPassed=True,actualTargetedOriginalNamedTestONPassed=True,
 actualSupplementalIntendedONSemanticsPassed=True,actualSupplementalContexts=192,actualVegetativeSameAgeCohorts=int(m[1]),
 actualIndependentOwnAgeCohorts=int(m[2]),actualRealAssignedExpiryDormancyAndMaterialClosed=True,actualModeSpecificTestPersistsInExactSource=True,
 actualNoOtherOriginalTestsRerun=True,oldOriginalCompleteSuiteAndWasmFromRuntimeIdenticalSource='fe87ae05f3628958dc3c56ad44ca286dbdfa5196')
(p/'native-outcome.json').write_text(json.dumps(v,indent=2,sort_keys=True)+'\n')
PY2
