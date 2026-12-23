from pathlib import Path
import json,sys
src,dst=(Path(x) for x in sys.argv[1:])
layouts={"g300-s":300,"w300-a":300,"g450-a":450,"g450-w":450,"g300-q":300,"w450-q":450}
assert {p.name for p in src.iterdir()}=={f"r186-world-{a}-{b}" for a in layouts for b in ("off","on")}
DAY=9600
def protected(a):
    """Same real enrolled original tree has an actual root, attached leaf, and steady grazeable vigor."""
    out={}
    for t in a["originalTrees"]:
        st=t["ownAge7"]
        if t["endpoints"][1]<=a["days"][28]["tick"] and st and st["sameTreeAlive"] and min(st["organs"])>0:
            out[t["endpoints"][0]]=t
    return out
def cohort_duration(a):
    s={t["originalFundedSeed"] for t in a["originalTrees"]}
    assert len(s)==len(a["originalTrees"])
    assert s<={t[0] for t in a["initialTreeSeeds"]}
    # Unestablished source seed remains zero in this fixed enrolled denominator.
    # Right-censor only above the common fixed 14-day duration.
    duration=0
    for t in a["originalTrees"]:
        _,born,term=t["endpoints"]
        # Late first establishment remains reported; counted outside this
        # fixed 28-day establishment endpoint, not imputed an early death.
        if born>a["days"][28]["tick"]:
            continue
        assert a["days"][-1]["tick"]>=born+14*DAY
        end=a["days"][-1]["tick"] if term is None else term[0]
        duration+=min(14*DAY,end-born)
        assert end>=born
        if t["ownAge7"]:
            assert 7*DAY<=t["ownAge7"]["nativeTick"]-born<8*DAY
    return duration
def late(a,i):
    return sum(r["actualCells"][i] for r in a["days"] if 29<=r["day"]<=42)
def meal(a,k,start,stop,key="actualTypedMeals"):
    return sum(v[k] for d,v in a["nativeTreatmentAndMeals"][key].items() if start<=int(d)<stop)
def badly(a,b):
    return (a-b)*5>a and a-b>1
rows={}
for label,size in layouts.items():
    a,b=[json.loads((src/f"r186-world-{label}-{arm}"/"native.json").read_bytes()) for arm in ("off","on")]
    assert (a["arm"],b["arm"])==("off","on") and a["case"]==b["case"]==label
    assert a["opening"]==b["opening"] and a["opening"]["n"]==size and a["opening"]["uncultivatedStock"]==label.endswith("-q")
    a0,b0=a["nativeTreatmentAndMeals"],b["nativeTreatmentAndMeals"]
    assert a["days"][0]==b["days"][0]
    assert a0["firstOpportunity"]==b0["firstOpportunity"]
    assert not a0["paidByActualOwner"] and a0["crossFamilyPayments"]==a0["alreadyEndedPayments"]==0
    assert a["normalAge"] and b["normalAge"]
    assert a["budget"]==b["budget"] and len(a["days"])==len(b["days"])==43
    assert [t[0:2] for t in a["initialTreeSeeds"]]==[t[0:2] for t in b["initialTreeSeeds"]]
    for r in a["days"]+b["days"]:
        assert sum(r["water"])==a["budget"][0] and sum(r["mineral"])==a["budget"][1]
    pay=b0["paidByActualOwner"]
    if not pay:
        assert a["days"]==b["days"] and a["originalTrees"]==b["originalTrees"]
        assert a["initialTreeSeeds"]==b["initialTreeSeeds"] and a0==b0
    bad=[]
    if b0["crossFamilyPayments"] or b0["alreadyEndedPayments"]:
        bad.append("non-owner-or-already-ended-energy")
    for k,w in pay.items():
        d=w["firstPayment"];assert str(d["owner"])==k and d["paidMaintenance"]==1 and d["realRootEnergyAfter"]==1
        assert d["realStemBefore"]["ra"]-d["realStemAfter"]["ra"]==1 and 4<=d["realStemBefore"]["ra"]<=5
        assert d["realRoot"]["ra"]==1 and d["realStemBefore"]["rb"]==d["realStemAfter"]["rb"] and d["donor"]+1==d["root"]
        if w["actualSameTreeLaterPhoto"] is not None:
            p=w["actualSameTreeLaterPhoto"];assert d["owner"]==p["owner"] and p["tick"]-d["tick"]>=1200
    achieved=[protected(a),protected(b)]
    days=[cohort_duration(a),cohort_duration(b)]
    total=[sum(w["actualPaidCount"] for w in v["paidByActualOwner"].values()) for v in (a0,b0)]
    covered=[]
    for i,t in sorted(achieved[1].items()):
        if str(i) not in pay:continue
        h=pay[str(i)];first=h["firstPayment"];own=t["ownAge7"]
        if h["actualSameTreeLaterPhoto"] is not None and first["tick"]<own["nativeTick"]:
            if h["actualSameTreeLaterPhoto"]["tick"]<=own["nativeTick"]:covered.append(i)
    if len(achieved[1])<len(achieved[0]):bad.append("actual-7d-rooted-renewable-leaf")
    if a["initialTreeSeeds"] and badly(*days):bad.append("germ-to-14d-enrolled-restricted-duration")
    reproduced=[x["realGrassSeedsMiteBirthsPredatorBirthsOriginalTreeSeeds"] for x in (a,b)]
    for i,k in enumerate(("grass-seeds","mite-children","predator-children","actual-F0-tree-seeds")):
        if badly(reproduced[0][i],reproduced[1][i]):bad.append(k)
    material=[[late(v,i) for i in (3,4,5,6,7,8)] for v in (a,b)]
    for i,k in enumerate(("tree-leaf","grass-seed","grass-tissue","fungal","mite","predator")):
        if badly(material[0][i],material[1][i]):bad.append(f"late-{k}")
    food=[[meal(v,i,14,42) for i in range(6)] for v in (a,b)]
    energy=[[meal(v,i,14,42,"actualTypedEnergyGains") for i in range(6)] for v in (a,b)]
    for i,k in enumerate(("grass-leaf","grass-seed","fungus","tree-leaf","tree-seed","predator-mite")):
        if badly(food[0][i],food[1][i]):bad.append(f"actual-meal-{k}")
        if badly(energy[0][i],energy[1][i]):bad.append(f"actual-energy-{k}")
    gain=len(achieved[1])>len(achieved[0]) and days[1]>days[0] and bool(covered) and not bad
    rows[label]={"size":size,"uncultivated":label.endswith("-q"),"actualFundedOpeningSeeds":len(a["initialTreeSeeds"]),
      "trueGerminatedOriginalTrees":[len(a["originalTrees"]),len(b["originalTrees"])],
      "initialTreeSeedsEstablishingAfterFixedDay28":[sum(o["endpoints"][1]>z["days"][28]["tick"] for o in z["originalTrees"]) for z in (a,b)],
      "actual7dRootedAndRenewableLeaf":[len(x) for x in achieved],"atLeastOneLaterRealPaidPhotoAndOwnAge7":covered,
      "restricted14dDurationAcrossEveryEnrolledOriginalSeed":days,"trueEnergyPayments":total,
      "realGrassSeedsMiteBirthsPredatorBirthsOriginalTreeSeeds":reproduced,"lateActualSixCellSums":material,
      "realTypedFoodMeals":food,"realTypedFoodEnergy":energy,"actualFirstPairedOpportunity":a0["firstOpportunity"],
      "regression":bad,"candidateBenefit":gain}
qualified={v["size"] for v in rows.values() if v["candidateBenefit"]}=={300,450}
real_food=any(v["realTypedFoodMeals"][1][3]>0 for v in rows.values() if v["candidateBenefit"])
passes=qualified and real_food and not any(v["regression"] for v in rows.values())
out={"status":"R186_ORDINARY_RECOVERY_ADMITTED_FOR_FURTHER_VALIDATION" if passes else "R186_NO_STABLE_ORDINARY_RELEASE_CANDIDATE",
 "positiveBothSizes":qualified,"actualLateTreeLeafMealInBenefitCase":real_food,"noRegressionAmongAllCases":not any(v["regression"] for v in rows.values()),
 "noRelease":True,"notREPRO10":True,"notLIFE120":True,"cases":rows}
dst.write_text(json.dumps(out,indent=2,sort_keys=True)+"\n");print(out["status"])
