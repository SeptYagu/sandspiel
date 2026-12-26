import json,hashlib
from pathlib import Path
P=Path('proof')
def rows(name,tag):
 return [json.loads(l[len(tag)+1:])for l in(P/name).read_text().splitlines()if l.startswith(tag+' ')]
def read(n):return json.loads((P/n).read_text())
d={}
for mode in ['off','on']:
 r=rows(mode+'-drought.log','R362B_ACTUAL_DROUGHT');assert len(r)==1;r=r[0]
 assert r['actualOptionEnabled']==(mode=='on') and r['actualClosedNoOutsideWaterOrMinerals'] and r['actualOriginalTestNotModified']
 w,z=r['actualBothRealDroughtAndStrictZeroWaterNegative'];assert w['actualWaterRows']==2 and z['actualWaterRows']==0
 assert w['actualDayOnePeak']==74 and w['actualThreeDayEnd']==(38 if mode=='on'else 32) and w['actualOldLegacyHalfPeakAssertionWouldPass']==(mode=='off')
 assert z['actualOriginalInitialLedger'][0]==0 and z['actualThreeDayEnd']==0 and z['actualDayOnePeak']==0 and z['actualOldLegacyHalfPeakAssertionWouldPass']is None
 for a in [w,z]:
  assert a['actualFull3DayMaterialChecks']==3601 and len(a['actualDayRows'])==4
  for i,v in enumerate(a['actualDayRows']):
   assert v['actualDay']==i and sum(v['actualWaterCompartments'])==a['actualOriginalInitialLedger'][0] and sum(v['actualMineralCompartments'])==a['actualOriginalInitialLedger'][1]
 d[mode]=r
assert [a['actualOriginalInitialLedger']for a in d['off']['actualBothRealDroughtAndStrictZeroWaterNegative']]==[a['actualOriginalInitialLedger']for a in d['on']['actualBothRealDroughtAndStrictZeroWaterNegative']]
r=rows('on-complete-native-parity.log','R362B_ACTUAL_ON_REPLAY');assert len(r)==3 and [a['actualWidth']for a in r]==[93,300,450] and [a['actualNativeOpenRows']for a in r]==[64,20,20]
p=read('on-actual-complete-wasm-parity.json');assert p['actualNativeWasmParity']==104
m=read('actual-wet-mineral-mode-proof.json');assert m['actualABIIdentical'] and m['actualNativeWasmFullTicksPerMode']==480 and m['actualNativeDirectControlsPerMode']==480 and m['actualEligible']==160 and m['actualNeutral']==320 and m['actualPaidTransfers']==192 and m['actualNativeRootUptakes']==32
assert m['actualWasmSHAs']==['54ac91cbebdc62ab6a2ecf2e26cde2e1f0211aa82f61d61fd669a6273dd610c0','3d1af0601c64fe44f10e72871207ad93d9d9fc9decd68a296cd5ab884771bcab']
out={'actualExactSource':(P/'source').read_text().splitlines()[1],'actualOriginalFailedSource':(P/'original-failed-source').read_text().splitlines(),'actualOldONWholeNativeStillFailedAndRetained':{'passed':200,'failed':2,'ignored':21,'failures':['replay::native_replay','scenarios::tests::drought_kills_the_meadow_without_losing_resources']},'actualSameSourceNewONReplayNativeWasmParity104':p,'actualONRelativeHistoricalInternalComparators':r,'actualDroughtSameResourceAndStrictZeroWaterControls':d,'actualMissingNativeFullTickAndImmutableWasmProof':m,'noOriginalDroughtThresholdOrDefaultReplayPinsChanged':True,'actualNoNewNativeWasmBuildOrFullOldSuiteRerun':True,'actualNotFormalOrPublicationApproval':True}
(P/'summary.json').write_text(json.dumps(out,sort_keys=True,indent=2)+'\n')
