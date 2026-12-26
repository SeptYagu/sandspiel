from pathlib import Path
import hashlib,json,os,re
P=Path('proof');O=Path('old');h=lambda b:hashlib.sha256(b).hexdigest()
a=json.loads((O/'actual-wasm-boundaries.json').read_text());d=json.loads((O/'actual-default-equivalence.json').read_text());o=json.loads((O/'actual-original-mode-outcomes.json').read_text())
assert a['actualABIAllIdentical']and a['actualEachModeFullNativeWasmEqual']==960 and a['actualEachModeDirectNativeContexts']==960 and a['actualEnergyTransferOnlyAndMaterialBirthRNGHeatSame']
assert [h((P/(m+'.wasm')).read_bytes())for m in ('off','fungal','fungal-extra')]==a['actualAllThreeWasmSHAs']
assert d['allNonCustomNonDataSectionsExactlyEqual']and d['changedDataBytes']==20 and len(d['mappedLocations'])==20 and d['onlyExactMappedBotanyRustDiagnosticLineNumbersDiffer']
assert o['off']['actualFullNativeExit']==0 and o['off']['actualOriginalNativePassCount']==200 and o['fungal']['actualFullNativeExit']==0 and o['fungal']['actualOriginalNativePassCount']==201
assert o['fungal-extra']['actualOriginalNativePassCount']==201 and o['fungal-extra']['actualFailedTests']==['botany::paid_fungal_litter_option_tests::actual_extra_parent_energy_boundary_preserves_real_daughter_lineage']
assert all(v['actualOriginalCrossEngineExit']==0 and not v['actualMissingOldNames']for v in o.values())
log=(P/'corrected-native-target.log').read_text();assert 'test result: ok. 1 passed; 0 failed'in log
r=[l for l in log.splitlines()if l.startswith('R349_ACTUAL_EXTRA_FUNGAL_PARENT_ENERGY_BOUNDARY')];assert len(r)==1
z={'actualExactFinalSource':(P/'source').read_text().splitlines()[1],'actualResearchWorkflowHead':os.environ['GITHUB_SHA'],'actualOriginalModeBuildArtifact':17892055498,'actualOriginalFailedCountTestPreserved':True,'actualFinalThreeWasmExactlySameAsPreviouslySealedAllModePhysics':a['actualAllThreeWasmSHAs'],'actualCorrectedOnlyNativeBoundaryTestResult':r[0],'actualPriorOriginalAllModesAndCrossEngineProofRetained':True,'actualExistingNativeNamesRemainingPassesNotRepeated':True,'noProductOrPublish':True}
(P/'summary.json').write_text(json.dumps(z,indent=2,sort_keys=True)+'\n')
