from pathlib import Path
import json,sys
src,out=map(Path,sys.argv[1:]);data=json.loads(src.read_bytes())
assert data["experimentalOnly"] is True
a,b,c,d,e=data["actualNativeOwnedBody"]
assert [x["arm"] for x in (a,b,c,d,e)]==["stock","owned-root","no-soil-mineral-left","moved-ground","normal-expiry-control-clock"]
assert len({x["sameParent"] for x in (a,b,c,d,e)})==1
id=a["sameParent"]
assert len({x["originalStamp"] for x in (a,b,c,d,e)})==1 and a["originalStamp"]>0
assert all(x["birth"]==0 and x["actualMiteWholeMeal"]==a["actualMiteWholeMeal"] for x in (a,b,c,d,e))
assert a["actualMiteWholeMeal"][0]==30
assert a["parentFinishImmediatelyAfterGrazing"]==[0,"Eaten"]
assert all(x["parentFinishImmediatelyAfterGrazing"] is None for x in (b,c,d,e))
assert a["actualWn"]==b["actualWn"]==e["actualWn"] and d["actualMoveBudget"]==[a["actualWn"][0]+1,a["actualWn"][1]]
assert not a["ownedRootPayments"]
for v in (b,c,d,e):
 assert len(v["ownedRootPayments"])==1
 t,owner,anchor,n0,n1,w0,w1,e0,e1=v["ownedRootPayments"][0]
 assert t==0 and owner==id and n0-n1==w0-w1==1 and e0-e1==30
 assert all(r[1]==id and r[2]==anchor-1 and r[3]==a["originalStamp"] and r[4]-r[5]==1 and r[6]-r[7]==1 and r[8]-r[9]==18 for r in v["physicalReemergence"])
assert all(not x["physicalReemergence"] for x in (a,c,d,e))
assert d["final"] is not None and d["final"][1]=="Detached"
assert e["final"] is not None and e["final"][1]=="Expired" and e["normalAgeClockBoundaryOnly"] is True
assert not d["waitingPhysicalDebris"] and not e["waitingPhysicalDebris"]
rec=b["physicalReemergence"];early=b["sameIdRealNewTissue"];wet=b["laterSameIdExposedEdible"]
positive=(len(rec)==1 and early and early[:3]==[rec[0][0],rec[0][2],id] and early[3]==18 and wet
 and wet[0]>=early[0]+1200 and wet[2]==id and wet[3]>=46 and not b["waitingPhysicalDebris"])
status="R145_ACTUAL_BASAL_ROOT_SAME_ID_FOOD_RECOVERY_NOT_FIELD" if positive else "R145_BASAL_ROOT_RECOVERY_NOT_ADMITTED"
out.write_text(json.dumps(dict(status=status,scientificGuardOnly=True,notFieldOrRelease=True,actual=data),sort_keys=True,indent=2)+"\n")
print(status);sys.exit(0 if positive else 2)
