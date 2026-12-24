from pathlib import Path
import hashlib,json,sys
out=Path('proof');old=Path('old');geom=Path('geometry')
head='456b08daa78b95e97ecd22ad8e086fd8ee14e8df';orig='6629b867044450bc7630dbc12277e7fe2697aec1'
def dg(b):return hashlib.sha256(b).hexdigest()
def seal(d):
 for l in (d/'evidence.sha256').read_text().splitlines():
  h,n=l.split('  ./',1);assert (d/n).parent==d and dg((d/n).read_bytes())==h
 assert (d/'source').read_text().splitlines()[:2]==[head,orig]
def lines(path,tag):return [l.split(tag+' ',1)[1]for l in path.read_text().splitlines()if tag+' 'in l]
seal(old);seal(geom)
source=old/'remote.raw.log';assert dg(source.read_bytes())=='a5db43fbe94df41e28b2513b538b7c6c8e19c54704bc67c00b4b398cabfa670b'
origOpen,=lines(source,'WET_BANK_NATIVE_OPEN');assert dg(origOpen.encode())=='688da486bf1316f8dc1cfe0ab9bc73f0ce9e0df88a7ec57290b502b3ba5f0c0d';oo=json.loads(origOpen);assert oo['initialState']=='6ded63e4aa3c131180918ecc2fb075068406c56362021e1a76ee65640fff461f'
D=lines(source,'WET_BANK_NATIVE_DAY');assert len(D)==33 and dg(''.join(dg(x.encode())for x in D).encode())=='a1bd9790f3cf1263fae2bb9228b02811c1e39a06189fbdfdcccc1963372617df'
actual=out/'diagnostic.raw.log';assert lines(actual,'WET_BANK_NATIVE_OPEN')==[origOpen] and lines(actual,'WET_BANK_NATIVE_DAY')==D
text=actual.read_text();assert 'R271 strict parent lineage tick' in text and 'test result: FAILED. 0 passed; 1 failed;'in text
reg=list(map(json.loads,lines(actual,'R271_REGISTER')));grow=list(map(json.loads,lines(actual,'R271_INDEPENDENT_GROW')));assert reg
for r in reg:
 p=r['parentRecord'];assert r['parent']<r['child'] and (p['birth']>r['tick'] or p['finish']is not None and p['finish'][0]<r['tick']);assert r['tick']>oo['start']+32*9600 and r['tick']<=oo['start']+33*9600
for g in grow:assert any(r['tick']==g['tick']and r['parent']==g['parent']and r['destination']==g['destination']and r['childRole']==g['childRole']for r in reg)
r={'source':(out/'source').read_text().splitlines()[0],'priorSource':head,'priorRun':51571088616,'case':'300-q2','arm':'remote','exactOpening':True,'exactDailyRecordsBeforeFailure':len(D),'strictNativeFailureReproduced':True,'newActualInvalidParentRegistrations':reg,'actualIndependentGrowSourceEvents':grow,'notValidatedEcology':True,'noPhysicsChange':True}
(out/'result.json').write_text(json.dumps(r,sort_keys=True,indent=2)+'\n');print('Strict original failure reproduced, 33 actual daily records exact; actual invalid parent registrations',len(reg),'physical independent grow source events',len(grow))
