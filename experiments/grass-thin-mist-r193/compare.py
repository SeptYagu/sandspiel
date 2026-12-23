import json,os,sys
from pathlib import Path
r=Path(sys.argv[1]);out=Path(sys.argv[2]);cases=("g300-s","w300-a","w450-u","g450-w")
source=(r/"r193-guard/source").read_bytes();assert source.splitlines()[0].decode()==os.environ["GITHUB_SHA"]
guard=json.loads((r/"r193-guard/guard.json").read_bytes())
assert guard["observationOnly"] and tuple(x["case"] for x in guard["cases"])==(
 "native-fine","bright-no-overhead","dense-native-fine","old-brush-cloud","actually-dark","no-real-own-water","no-physical-vapor-exit")
for g in guard["cases"]:
    a,b=g["rows"]
    for k in a.keys()-{"observe","evidence"}:assert a[k]==b[k]
    assert len(g["identicalStockHashes"])==2 and all(len(x)==64 for x in g["identicalStockHashes"])
    assert a["evidence"]["marginalActualOpticsEntries"]==0 and not a["evidence"]["owners"]
    assert b["evidence"]["allMateriallyEligibleOldLightBlocks"]==int(g["case"]=="native-fine")
    assert b["actualCloud"]["species"]=="Cloud"
    assert bool(b["actualCloud"]["rb"]&128)==(g["case"]!="old-brush-cloud")
    on_leaf=b["sameOwnerPhysicalWaterBefore"];on_tissue=b["sameOwnerPhysicalWaterAfter"]
    assert len(on_leaf)==1 and len(on_tissue)>=1
    i,w=on_leaf[0]
    assert w==b["actualLeafBefore"]["rb"]&15
    assert dict(on_tissue)[i]==b["actualLeafAfter"]["rb"]&15
    assert w-sum(q[1] for q in on_tissue)==int(g["case"]=="bright-no-overhead")
    if g["case"]=="native-fine":
        assert b["evidence"]["actualSteamToSparseWarmMist"]==1
        x=b["evidence"]["owners"][0]["first"]
        assert x["actualStockLight"]<35<=x["opticalProbeNotApplied"] and x["trueHeldWater"]>0
rows=[]
for case in cases:
    def read(arm):
        p=r/f"r193-world-{case}-{arm}"
        assert (p/"source").read_bytes()==source
        x=json.loads((p/"native.json").read_bytes())
        assert x["opening"]==json.loads((p/"opening.json").read_bytes())
        assert (x["case"],x["arm"],x["normalAge"])==(case,arm,True)
        return x
    a,b=read("off"),read("on")
    assert {k:v for k,v in a.items() if k not in {"arm","opticsObservation"}}=={k:v for k,v in b.items() if k not in {"arm","opticsObservation"}}
    assert not any(a["opticsObservation"].values())
    days=b["days"];o=b["opticsObservation"]
    assert [x["day"] for x in days]==list(range(22))
    assert all(len(x["state"])==64 and x["wn"]==days[0]["wn"] and sum(x["water"])==x["wn"][0] and sum(x["minerals"])==x["wn"][1] for x in days)
    assert o["allMateriallyEligibleOldLightBlocks"]==sum(q["samePlantShots"] for q in o["owners"])<=o["marginalActualOpticsEntries"]
    assert len(o["owners"])==len({x["id"] for x in o["owners"]})
    found={x[0] for x in b["actualOriginalPlants"]}
    early=[];early_repeated=[];loss=[]
    for q in o["owners"]:
        f=q["first"];tick=f["tick"]
        assert f["id"]==q["id"] and f["actualStockLight"]<35<=f["opticalProbeNotApplied"]
        assert f["fineMistCellsThroughColumn"] and f["lastPhysicalMist"] is not None and f["trueHeldWater"]>0
        assert 3<=f["temperature"]<=42 and 1<=f["prospectiveBrightUpkeepNotApplied"]<=76
        assert f["physicalBefore"]["species"]=="Plant" and f["i"]!=f["trueEmptyVent"]
        p=q["days"];assert p and p[0][1]==tick and len(p)==len({x[0] for x in p})
        assert all((x[1]-f["birth"])//9600==x[0] and tick<=x[1]<=q["last"] for x in p)
        if q["firstFollowingActualPaid"]:
            assert q["firstFollowingActualPaid"][0]>tick
        end=q["nativeActualEnd"]
        if end:assert end[0]>=tick
        if tick<=days[14]["tick"]:
            early.append(q)
            if sum(at<=days[14]["tick"] for _,at in p)>=2:
                early_repeated.append(q)
                if end and end[1]=="Exhausted" and end[0]<=tick+7*9600:
                    loss.append(q)
    eligible=len(early_repeated)>=3 and len(loss)>=1
    rows.append(dict(case=case,eligible=eligible,unchangedStockFullStates=22,authenticSparseMistVisits=o["nativeSparseWarmMistPostVisits"],
       actualCondensations=o["actualSteamToSparseWarmMist"],opticalObservations=o["marginalActualOpticsEntries"],
       potentialPaidLeafWindowsNotExecuted=o["allMateriallyEligibleOldLightBlocks"],occurringActualStockOwners=len(o["owners"]),
       earlyOwners=len(early),earlyOriginalOwners=sum(x["id"] in found for x in early),
       earlyRepeatedDistinctOwners=len(early_repeated),repeatedClosedNativeExhaustionWithinSeven=len(loss),
       earlyActualFollowingPaidOwners=sum(x["firstFollowingActualPaid"] is not None for x in early),
       actualSeedsFromOriginalOpenedParents=len(b["actualStockDirectSeeds"])))
accepted=all(any(q["eligible"] and n in q["case"] for q in rows) for n in ("300","450"))
summary=dict(classification="R193_ACTUAL_MIST_EXPOSURE_JUSTIFIES_CAUSAL_TEST_ONLY" if accepted else "R193_ACTUAL_MIST_BOTTLENECK_TOO_SCARCE",
             stockObservationOnly=True,newFoodOrSeedsNotClaimed=True,rows=rows)
out.write_text(json.dumps(summary,indent=2,sort_keys=True)+"\n")
print(json.dumps(summary,sort_keys=True))
