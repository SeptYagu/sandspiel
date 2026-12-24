from pathlib import Path
import hashlib,json
out=Path('proof');old=Path('old');geom=Path('geometry');cause=Path('cause')
head='456b08daa78b95e97ecd22ad8e086fd8ee14e8df';orig='6629b867044450bc7630dbc12277e7fe2697aec1';diagnostic='4d6cb55b8dd12b1209245ca949d467c348f0c01c'
def dg(b):return hashlib.sha256(b).hexdigest()
def seal(d,source,parent):
 for l in (d/'evidence.sha256').read_text().splitlines():
  h,n=l.split('  ./',1);assert (d/n).parent==d and dg((d/n).read_bytes())==h
 assert (d/'source').read_text().splitlines()[:2]==[source,parent]
def lines(path,tag):return [l.split(tag+' ',1)[1]for l in path.read_text().splitlines()if tag+' 'in l]
seal(old,head,orig);seal(geom,head,orig);seal(cause,diagnostic,'b8aa15a7b5a40d67770dd7a12ae2c9c56e985974')
k=json.loads((cause/'result.json').read_bytes());assert k['source']==diagnostic and k['strictNativeFailureReproduced'] and k['exactDailyRecordsBeforeFailure']==33 and len(k['newActualInvalidParentRegistrations'])==len(k['actualIndependentGrowSourceEvents'])==2
source=old/'remote.raw.log';assert dg(source.read_bytes())=='a5db43fbe94df41e28b2513b538b7c6c8e19c54704bc67c00b4b398cabfa670b'
origOpen,=lines(source,'WET_BANK_NATIVE_OPEN');assert dg(origOpen.encode())=='688da486bf1316f8dc1cfe0ab9bc73f0ce9e0df88a7ec57290b502b3ba5f0c0d';oo=json.loads(origOpen);assert oo['initialState']=='6ded63e4aa3c131180918ecc2fb075068406c56362021e1a76ee65640fff461f'
D=lines(source,'WET_BANK_NATIVE_DAY');assert len(D)==33 and dg(''.join(dg(x.encode())for x in D).encode())=='a1bd9790f3cf1263fae2bb9228b02811c1e39a06189fbdfdcccc1963372617df'
actual=out/'remote.raw.log';assert lines(actual,'WET_BANK_NATIVE_OPEN')==[origOpen]
days=lines(actual,'WET_BANK_NATIVE_DAY');assert days[:33]==D and len(days)==43
z=list(map(json.loads,days));assert [r['day']for r in z]==list(range(43));b=oo['nativeBudget'];assert all(r['budget']==b and sum(r['waterPhases'])==b[0]for r in z)
assert 'test result: ok. 1 passed; 0 failed;'in actual.read_text();assert 'test result: ok.'in (out/'full-tests.log').read_text() and 'test result: ok. 1 passed; 0 failed;'in (out/'guard.log').read_text()
r,=map(json.loads,lines(actual,'R272_TYPED_RESIDUAL_ORIGINS'));seen={x['id']:x for x in r};assert len(seen)==len(r)>=2
for x in r:
 s,o,p=x['seedRecord'],x['origin'],x['wholeParentAtEnd'];assert s['species']=='TreeSeed'and s['parent']is None and not s['arrival'] and s['residual_tree_origin']==o
 assert p['finish']==o['whole_finish'] and p['finish'][0]<s['birth'] and o['owner']<x['id'] and o['source_cell']['species']=='TreeLeaf'
 assert o['source_owner_parts'][0]>0 and (o['source_owner_parts'][1]==0 or o['source_owner_parts'][2]==0)
 if s['finish']and s['finish'][1]=='Germinated':assert len(x['children'])==1 and x['children'][0][1]==s['finish'][0]
 else:assert not x['children']
for before,g in zip(k['newActualInvalidParentRegistrations'],k['actualIndependentGrowSourceEvents']):
 x=seen[before['child']];s,o=x['seedRecord'],x['origin'];assert before['tick']==g['tick']==s['birth'] and before['parent']==g['parent']==o['owner']
 assert o['source']==g['source'] and o['destination']==g['destination']==before['destination'] and o['source_cell']==g['sourceCell'] and o['source_temperature']==g['sourceTemperature'] and o['source_birth_stamp']==g['sourceBirthStamp'] and o['source_owner_parts']==g['parentRecord']['parts'] and o['whole_finish']==g['parentRecord']['finish']
 if before['child']==322:assert s['finish']==[404032,'Germinated']
report={'source':(out/'source').read_text().splitlines()[0],'priorSource':head,'diagnosticSource':diagnostic,'case':'300-q2','arm':'remote','exactOpening':True,'exactPrefixDailyRecords':33,'wholeActualDays':42,'actualOriginalStrictAuditRepairedByDistinctOrigin':True,'originalTwoResidualBirthsExactlyMatched':True,'trueResidualOrigins':r,'wholeNativeClosed':json.loads(lines(actual,'WET_BANK_NATIVE_CLOSED')[0]),'actualDay12Root':z[12]['day4CohortActuallyRooted'],'actualDay12Edible':z[12]['day4CohortRootedEdible'],'actualDay35Seeds':z[35]['actualOpeningGrassDaughterSeeds'],'actualG2EdibleAge7Day42':z[42]['trueGrassG2Age7'],'actualLateMiteMeals':sum(z[35]['meals'][:5])-sum(z[14]['meals'][:5]),'noProductionPhysicsChange':True,'notGeneralEcologyAdmission':True}
(out/'result.json').write_text(json.dumps(report,sort_keys=True,indent=2)+'\n');print('exact original 33-day prefix; 42 actual days audited, original 2 residual origins match and all recorded distinct',len(r))
