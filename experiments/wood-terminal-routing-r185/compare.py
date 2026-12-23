from pathlib import Path
import json,sys,collections
source,result=(Path(z) for z in sys.argv[1:])
layout={"g300-s":300,"w300-h":300,"g450-w":450,"g450-h":450}
assert {p.name for p in source.iterdir()}=={f"r185-world-{a}-{b}" for a in layout for b in ("off","on")}
choices=("actualLocalQuantizationWindow","actualEnergyElsewhere","actualConnectedDepletionAfterEarlierPaidPhoto")
maps={}
for label,size in layout.items():
    a,b=[json.loads((source/f"r185-world-{label}-{arm}"/"native.json").read_bytes()) for arm in ("off","on")]
    assert a["case"]==b["case"]==label and (a["arm"],b["arm"])==("off","on")
    for k in ("opening","days","budget","initialTreeSeeds","realOriginalPlantedDescendants","nativeEarlyCutoff"):
        assert a[k]==b[k],(label,k,"observer must leave all stock fields unchanged")
    assert a["nativeEarlyCutoff"]==7*9600 and a["opening"]["n"]==size and len(a["days"])==22
    assert a["terminalOrganAudit"]=={"firstWholeEnds":{},"laterResidualLossesByRole":[0,0,0],"actualStockPositiveTransfersToSameFamilyE1":0}
    for row in a["days"]:
        assert len(row["digest"])==64 and sum(row["water"])==a["budget"][0] and sum(row["mineral"])==a["budget"][1]
    descendants={r[0][0]:r[0] for r in b["realOriginalPlantedDescendants"]}
    observed=b["terminalOrganAudit"]["firstWholeEnds"]
    early_stock={i for i,(_,born,e) in descendants.items() if e is not None and e[0]-born<7*9600 and e[1]=="Exhausted"}
    seen=set();role=collections.Counter(); bins={k:[] for k in choices};whole_causes=collections.Counter()
    for key,w in observed.items():
        id=int(key);assert id in descendants and id==w["owner"] and id not in seen;seen.add(id)
        _,born,e=descendants[id];assert e==[w["tick"],w["cause"]] and born==w["born"]
        assert 0<=w["tick"]-born<7*9600
        k=w["lastRole"];j={"TreeRoot":1,"TreeStem":2}[k];whole_causes[w["cause"]]+=1
        assert w["realOriginalParts"][j]==1 and w["realConnectedRootsStemsLeaves"][j-1]==1
        res=w["connectedEWaterNAndOtherE8Cells"]
        assert res[0]>=w["finalNativeCell"]["ra"] and all(x>=0 for x in res)
        if w["cause"]=="Exhausted":
            assert id in early_stock and w["finalNativeCell"]["ra"]<=1
            role[k]+=1
            for c in choices:
                if w[c]:bins[c].append(id)
            if w["actualLocalQuantizationWindow"]:
                assert w["finalNativeCell"]["ra"]==1 and 2<=w["degrees"]<=44 and w["realRootSoilOrLitterTouches"]>0
                assert w["actualSamePassStockZeroTransferEdges"]
                for when,donor,have,other,paid in w["actualSamePassStockZeroTransferEdges"]:
                    assert when==w["tick"] and donor!=w["i"] and have==1 and 4<=other<=5 and paid==0
            if w["actualEnergyElsewhere"]:
                assert w["closestOwnConnectedE8Cell"] is not None and w["realRootSoilOrLitterTouches"]>0
                dist,neighbor,donor=w["closestOwnConnectedE8Cell"];assert neighbor!=w["i"] and dist>=1 and donor["ra"]>=8
            if w["actualConnectedDepletionAfterEarlierPaidPhoto"]:
                assert res[0]<=8 and res[1]==0 and w["recentLastTruePaidPhoto"][0]<=w["tick"]
    omitted=sorted(early_stock-seen)
    maps[label]={"size":size,"expectedEnrolledSeeds":len(a["initialTreeSeeds"]),"realGerminatedTrees":len(descendants),
      "actualPrior7dWholeExhausted":len(early_stock),"exhaustedOutsideThisInstrument":omitted,
      "actualObservedLastRoleIfExhausted":dict(role),"actualObservedEarlyTerminalReason":dict(whole_causes),
      "byRealOwner":bins,"laterResidualLossesByRole":b["terminalOrganAudit"]["laterResidualLossesByRole"],
      "actualStockPositiveTransfersToSameFamilyE1":b["terminalOrganAudit"]["actualStockPositiveTransfersToSameFamilyE1"]}
broad=[k for k in choices if {v["size"] for v in maps.values() if len(v["byRealOwner"][k])>=3}=={300,450}]
v={"status":"R185_BROAD_STOCK_END_CONDITION_NOT_CAUSAL" if broad else "R185_NO_BROAD_INSTRUMENTED_END_CONDITION",
   "qualifyingStockAssociations":broad,"maps":maps,"sameStockNoBehaviorChange":True,"causalIntervention":False,"noRelease":True}
result.write_text(json.dumps(v,indent=2,sort_keys=True)+"\n")
print(v["status"])
