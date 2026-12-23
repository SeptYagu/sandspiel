import json,os,sys
from pathlib import Path

root=Path(sys.argv[1])
out=Path(sys.argv[2])
cases=("g300-s","w300-u","g450-a","w450-w","f0-g-s","f0-g-a")
guard_names=("real-live-same-owner","young","unrelated-coarse-age","dry-soil","frozen-soil","wall","still-rooted")
source=(root/'r192-guard/source').read_bytes()
assert source.splitlines()[0].decode()==os.environ["GITHUB_SHA"]
guard=json.loads((root/'r192-guard/guard.json').read_bytes())
assert guard["nativeObserverOnly"] and guard["paidCloneRng"] in range(1,129)
assert tuple(x["case"] for x in guard["cases"])==guard_names
for k,g in enumerate(guard["cases"]):
    off,on=g["arms"]
    assert not off["enabled"] and on["enabled"]
    assert off["stockWandN"]==on["stockWandN"]
    assert len(g["stockStateBeforeAfter"])==2 and len(set(g["stockStateBeforeAfter"]))==2
    assert off["funnel"]==[0]*5 and not off["rows"]
    assert on["funnel"][0]==int(k!=6) and on["funnel"][-1]==int(k==0) and len(on["rows"])==int(k==0)
summary=[]
for n in cases:
    def read(mode):
        p=root/f"r192-world-{n}-{mode}"
        assert (p/'source').read_bytes()==source
        deck=json.loads((p/"native.json").read_bytes())
        assert deck["case"]==n and deck["arm"]==mode and deck["normalAge"]
        return deck
    off,on=read("off"),read("on")
    diff={"arm","funnel","stages","litterWandNAtPossibleRoute","actuallyDetachedExistingTissues","trackedExistingOwners"}
    assert {k:v for k,v in off.items() if k not in diff}=={k:v for k,v in on.items() if k not in diff},"observer changed native state"
    for k in diff-{"arm"}:
        assert all(v==0 for v in off[k])
    day=on["days"]
    assert len(day)==50 and [x["day"] for x in day]==list(range(50))
    assert all(len(x["state"])==64 and x["wn"]==day[0]["wn"] and sum(x["water"])==x["wn"][0] and sum(x["minerals"])==x["wn"][1] for x in day)
    cases_f0=n.startswith("f0-")
    assert on["founderFixture"]==cases_f0
    if cases_f0:
        assert len(on["roster"])==100 and on["roster"]==[x[0] for x in on["actualStockFounderRows"]]
    parents={i:(b,f,p) for i,b,f,p in on["trackedExistingOwners"]}
    f=on["funnel"];st=on["stages"];rows=on["actuallyDetachedExistingTissues"]
    assert f==sorted(f,reverse=True) and f[0]==sum(st) and f[1]==st[1]+st[2] and f[4]==len(rows)
    assert len(rows)==len({(x["tick"],x["i"]) for x in rows})
    assert parents.keys()=={x["id"] for x in rows}
    h=on["opening"].get("height",on["opening"]["n"])
    credited=[]
    for x in rows:
        i,r,j,ident,tick=(x[k] for k in ("i","r","j","id","tick"))
        c,rootcell,soil,l=(x[k] for k in ("source","root","soil","actualLitter"))
        assert c["species"]==rootcell["species"]=="Plant" and soil["species"]=="Soil" and l["species"]=="Organic"
        assert soil["ra"]>0 and soil["rb"]>0 and c["ra"]>=12 and rootcell["ra"]>0
        assert x["stage"] in (1,2) and all(3<=x[k]<=42 for k in ("bedTemperature","landTemperature"))
        assert c["rb"]&15==x["w"] and (c["rb"]>>4)+1==x["n"] and l["ra"]==16*x["n"]+x["w"] and l["rb"]==0
        assert i//h==j//h and 2<=j-i<=6 and x["emptyPath"]==[[a,0] for a in range(i+1,j)]
        assert x["rootSupport"] and all(d in (r- h,r+h,r+1) and c2["species"] in ("Soil","Organic") for d,c2 in x["rootSupport"])
        born,finish,direct=parents[ident]
        assert x["age"]==tick-born and (finish is None or finish[0]>=tick)
        if day[0]["tick"]<tick<=day[42]["tick"] and (finish is None or finish[0]>tick):
            if not cases_f0 or direct:
                credited.append(x)
    assert on["litterWandNAtPossibleRoute"]==[sum(x[k] for x in rows) for k in ("w","n")]
    summary.append(dict(case=n,authenticStockStateMatches=50,funnel=f,stages=st,stockTrueOriginalSeeds=len(on["actualStockDirectSeeds"]),
        allPossibleOwners=len(parents),eligibleWindowTrueOwners=len({x["id"] for x in credited}),eligibleWindowActualPieces=len(credited),
        eligibleDay42LitterWandN=[sum(x[k] for x in credited) for k in ("w","n")],
        actualAllRecordedPotentialLitterWandN=on["litterWandNAtPossibleRoute"]))
ordinary=lambda k:any(s["case"].startswith(k) and s["eligibleWindowActualPieces"]>=4 and s["eligibleWindowTrueOwners"]>=2 for s in summary)
founder=any(s["case"].startswith("f0-") and s["eligibleWindowActualPieces"]>=30 and s["eligibleWindowTrueOwners"]>=15 for s in summary)
gos=ordinary(("g300","w300")) and ordinary(("g450","w450")) and founder
classification="R192_EXPOSURE_SUPPORTS_CAUSAL_TEST_ONLY" if gos else "R192_ACTUAL_STOCK_DETACHMENT_CAPACITY_TOO_NARROW"
result=dict(classification=classification,nativeObserverOnly=True,noNewSeedClaims=True,noGameBehaviourChanged=True,rows=summary)
out.write_text(json.dumps(result,indent=2,sort_keys=True)+"\n")
print(json.dumps(result,sort_keys=True))
