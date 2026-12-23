from pathlib import Path
import json,sys
source,result=(Path(z) for z in sys.argv[1:])
layouts={"g300-s":300,"w300-a":300,"w450-u":450,"g450-w":450,"w300-h":300,"g450-h":450}
assert {p.name for p in source.iterdir()}=={f"r184-world-{label}-{arm}" for label in layouts for arm in ("off","on")}
rows={}
for label,size in layouts.items():
    quiet,seen=[json.loads((source/f"r184-world-{label}-{arm}"/"native.json").read_bytes()) for arm in ("off","on")]
    assert (quiet["arm"],seen["arm"])==("off","on") and quiet["case"]==seen["case"]==label
    assert quiet["windowTicks"]==seen["windowTicks"]==32
    for q in ("opening","days","budget","initialTreeSeeds","realOriginalPlantedDescendants"):
        assert quiet[q]==seen[q],(label,q,"observer perturbed native stock")
    assert quiet["opening"]["n"]==size and len(quiet["days"])==22
    for r in quiet["days"]:
        assert len(r["digest"])==64
        assert sum(r["water"])==quiet["budget"][0] and sum(r["mineral"])==quiet["budget"][1]
    assert quiet["wholeOwnerReach"]=={"owners":[],"crossCollarStampsExcluded":0}
    q=seen["wholeOwnerReach"]; parents={eid[0]:eid for eid,*_ in seen["realOriginalPlantedDescendants"]}
    ordered=sorted(q["owners"],key=lambda z:z["owner"])
    assert len({z["owner"] for z in ordered})==len(ordered) and set(z["owner"] for z in ordered)<=set(parents)
    yes=[];early=[]; obs=[0,0,0]; cycles=[0,0]
    for z in ordered:
        pid=z["owner"]
        assert (z["birth"],z["wholeEnd"])==tuple(parents[pid][1:3])
        counts=z["quickStockPaidPersistentCensored"]
        assert len(counts)==3 and all(type(x) is int and x>=0 for x in counts) and sum(counts)==z["probeCount"]
        obs=[a+b for a,b in zip(obs,counts)]
        assert len(z["firstEach"])==3
        for status,(n,f) in enumerate(zip(counts,z["firstEach"])):
            assert (f is not None)==(n>0)
            if f is None:continue
            assert f["tick"]-z["birth"]==f["age"]>=0
            g=f["geometry"]
            assert g["donor"]==g["gap"]+1 and g["collar"]==g["root"]-1
            assert g["actualGapW"]==0 and g["actualDonorW"]>=2 and g["actualRootW"]<=1
            assert min(g["gapDegrees"],g["donorDegrees"])>0
            if status==0:
                assert f["tick"]<=f["paidAtOrAfter"]<=f["tick"]+32
            if status==1:
                assert f["paidAtOrAfter"] is None
                assert f["tick"]+32<=quiet["days"][-1]["tick"]
                assert z["wholeEnd"] is None or z["wholeEnd"][0]>f["tick"]+32
            if status==2:
                assert f["tick"]+32>quiet["days"][-1]["tick"] or z["wholeEnd"] is not None and z["wholeEnd"][0]<=f["tick"]+32
            cycles[int(g["stockCapillaryCycle"])]+=1
        bits=z["dryLinkedUnpaidDays"]; phases=z["dryLinkedUnpaidPhases"]
        assert bits==sorted(set(bits)) and phases==sorted(set(phases))
        assert {e//8 for e in phases}==set(bits) and len(phases)<=counts[1]
        specific=[x for x in z["firstTwoDryLinkedUnpaidDays"] if x is not None]
        assert len(specific)==min(2,len(bits))
        assert [f["age"]//9600 for f in specific]==bits[:2]
        for f in specific:
            assert f["paidAtOrAfter"] is None
            assert max(f["tick"]-32,0)<=f["dryOpenAtWithin"]<=f["tick"]+32
        if len(bits)>=2:
            yes.append(pid)
            if z["wholeEnd"] and z["wholeEnd"][1]=="Exhausted" and z["wholeEnd"][0]-z["birth"]<7*9600:
                early.append(pid)
    hit=len(yes)>=2 and bool(early)
    rows[label]={"size":size,"heldOut":label.endswith("-h"),"realEnrolledStartingTreeSeeds":len(quiet["initialTreeSeeds"]),
      "realGerminatedTrees":len(parents),"completeStockParityDays":22,
      "actualProbeQuickStockPaidPersistentCensored":obs,"ownersWithAnyMatchedLiteralProbe":sum(z["probeCount"]>0 for z in ordered),
      "ownersWithActualDirectWaterPayment":sum(z["paidTicks"]>0 for z in ordered),
      "ownersWithActualDryLitOpenLeaf":sum(z["dryOpenTicks"]>0 for z in ordered),
      "distinctYoungOwnersWithAtLeastTwoOwnDryLinkedPersistentDays":yes,"thoseEarlyWholeExhausted":early,
      "firstWitnessesByStockCapillaryParityOddEven":cycles,"crossCollarStampsExcluded":q["crossCollarStampsExcluded"],"qualifies":hit}
admit={v["size"] for v in rows.values() if v["qualifies"]}=={300,450}
v={"status":"R184_TWO_SIZE_STOCK_WINDOWS_WITNESSED_NOT_CAUSAL" if admit else "R184_NO_BROAD_PERSISTENT_STOCK_WATER_WINDOW",
  "allOriginalStatesSame":True,"originalRulesOnly":True,"full32TickSameOwnerFollowUp":True,
  "preDeclaredBothSizesQualified":admit,"rowByFreshStockRecipe":rows}
result.write_text(json.dumps(v,indent=2,sort_keys=True)+"\n")
print(v["status"])
