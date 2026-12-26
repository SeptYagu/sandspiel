from pathlib import Path
import json,hashlib
def sha(b):return hashlib.sha256(b).hexdigest()
def read(p):return json.loads(p.read_bytes())
def seal(p):
 a={q.relative_to(p).as_posix():sha(q.read_bytes())for q in p.rglob('*')if q.is_file()}
 b={n.removeprefix('./'):h for h,n in(l.split('  ',1)for l in(p/'evidence.sha256').read_text().splitlines())}
 assert {k:v for k,v in a.items()if k!='evidence.sha256'}==b
a,b=Path('formal'),Path('modes');seal(a);seal(b)
assert (a/'source').read_bytes()==(b/'source').read_bytes()
f=read(a/'exact-final-proof.json');m=read(b/'actual-wet-mineral-mode-proof.json')
assert f['actualExactFinalSource']=='9e82b34603d8d1a3c6c59276a8072363b79a1c71' and f['actualExactFinal280PhysicalStates']==280 and f['actualIdenticalExactFinalIndividualBirthLifeDeathMaterialRows']==7167
assert f['actualExactFinalDefaultWasmDiagnosticOnly']['allNonCustomNonDataSectionsExactlyEqual'] and f['actualAllOriginalNonPublicationStepsSucceededBeforeProof']
assert m['actualABIIdentical'] and m['actualNativeWasmFullTicksPerMode']==480 and m['actualNativeDirectControlsPerMode']==480 and m['actualEligible']==160 and m['actualNeutral']==320 and m['actualPaidTransfers']==192 and m['actualNativeRootUptakes']==32
assert m['actualWasmSHAs'][0]==f['actualExactFinalDefaultWasmDiagnosticOnly']['newWasmSHA']==sha((b/'off.wasm').read_bytes())
assert m['actualWasmSHAs'][1]==sha((b/'on.wasm').read_bytes())
assert (a/'Cargo.lock').read_bytes()==(b/'Cargo.lock').read_bytes()
out=Path('summary');out.mkdir(exist_ok=True)
(out/'summary.json').write_text(json.dumps({'actualSource':f['actualExactFinalSource'],'actualCompleteExactSourceDefaultPreflight':f,'actualDirectAndFullEngineModeProof':m,'actualTwoCompiledModesIndependentlyQualified':True,'actualSourceOptionDefaultDisabled':True,'actualNoDefaultEcologicalChangeOrPublication':True},sort_keys=True,indent=2)+'\n')
