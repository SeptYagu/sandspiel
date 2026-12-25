from pathlib import Path
import sys,hashlib,json,collections,os
sha=lambda b:hashlib.sha256(b).hexdigest();read=lambda p:json.loads(p.read_bytes())
def seal(p):
 a={}
 for l in (p/'evidence.sha256').read_text().splitlines():
  h,n=l.split('  ./',1);assert n not in a and not Path(n).is_absolute()and '..'not in Path(n).parts and sha((p/n).read_bytes())==h;a[n]=h
 assert set(a)=={x.relative_to(p).as_posix()for x in p.rglob('*')if x.is_file()}-{'evidence.sha256'};return a
A,B,C=map(Path,sys.argv[1:]);ma,mb=seal(A),seal(B);a,b=read(A/'drought.json'),read(B/'drought.json');assert a['source']=='f07b68c2e1d9bbc10fb193e2148ec5ed0c1eb057' and b['source']=='7bf54175661eeaeaf5ec30178f5b7c223b7862e6';assert a['mode']=='old' and b['mode']=='new';assert (A/'exact-original-scenarios.rs').read_bytes()==(B/'exact-original-scenarios.rs').read_bytes();assert a['initialBudget']==b['initialBudget'] and a['start']==b['start']
summary={}
for v in (a,b):
 rows=v['rows'];assert len(rows)==3601 and len(v['dayStateHashes'])==4 and v['verifiedEveryEightTickMaterial'] and v['externalInputsAfterOpening']==0;assert all(row['tick']==v['start']+8*i and [row['totalW'],row['totalN']]==v['initialBudget'] for i,row in enumerate(rows));assert v['firstDayPeak']==max(r['plants']for r in rows[1:1201]) and v['afterThreeDays']==rows[-1]['plants'];assert v['wouldOriginalRatioPass']==(v['afterThreeDays']*2<v['firstDayPeak']);e=v['actualPaidLitterReceipts'];moves=[x for x in e if x['moved']];assert all(x['paidW']==x['paidN']==1 and x['moved']==x['oldWouldSeat'if v['mode']=='old'else'newWouldSeat']for x in e);scope=[x for x in e if x['oldWouldSeat']!=x['newWouldSeat']]
 summary[v['mode']]={'source':v['source'],'actualPeak':v['firstDayPeak'],'actualRemaining':v['afterThreeDays'],'originalDroughtRatioPass':v['wouldOriginalRatioPass'],'checkedAllEightTickBudgets':3601,'initialBudget':v['initialBudget'],'allMeasuredWaterPartitionExact':all(sum(x[k]for k in ('plantWater','seedWater','soilWater','organicWater','freeLiquid','steam','cloud','ice'))==x['totalW']for x in rows),'dayCheckpoints':[rows[i]for i in (0,1200,2400,3600)],'actualPaidLitterBirths':len(e),'actualSeats':len(moves),'actualScopeDifferenceCount':len(scope),'firstScopeDifferent':min(scope,key=lambda x:x['tick'],default=None),'actualMovesByFloor':dict(collections.Counter(x['floor']['species']for x in moves))}
# Do not erase the genuine prior failure: the diagnostic exact candidate should reproduce it.
assert a['wouldOriginalRatioPass'] and (b['firstDayPeak'],b['afterThreeDays'],b['wouldOriginalRatioPass'])==(69,37,False)
first=summary['new']['firstScopeDifferent'];linked=None
if first is not None:
 r=[x for x in a['actualPaidLitterReceipts']if (x['tick'],x['i'])==(first['tick'],first['i'])];assert len(r)==1;linked=r[0]
 for k in ('preSeed','preBed','source','bed','floor','floorBelow','sourceHeat','bedHeat','stamp','claims','lateralOpen','hazard','oldWouldSeat','newWouldSeat'):assert first[k]==linked[k]
 assert first['moved']!=linked['moved'];assert all(x==y for x,y in zip(a['rows'],b['rows']) if x['tick']<first['tick'])
C.write_text(json.dumps({'workflowHead':os.environ['GITHUB_SHA'],'actualDiagnosticOnly':True,'noDeployment':True,'originalFullNativeFailureRetained':True,'actualOldAndNew':summary,'firstActualChangedRootSeatPriorReceipt':linked},indent=2,sort_keys=True)+'\n')
