"""Compare valid native evidence; do not equate a green run with acceptance."""
import json,re,sys
from pathlib import Path
R,O=map(Path,sys.argv[1:3])
D=9600
M=("stock","crown","litter")
C=("f0-spring","f0-autumn","m300-grass","m450-wetland")


def read(p,key):
    t=re.compile(r"^(?:test [a-zA-Z0-9_:]+ \.\.\. )?"+key+r" (\{.*\})$")
    a,=[json.loads(m.group(1)) for l in p.read_text().splitlines() if (m:=t.fullmatch(l))]
    return a


def guards():
    p=R/"r89-litter-guard"
    old=read(p/"native.log","R78_NATIVE")
    c=read(p/"occupancy-guard.log","R84_NATIVE")
    g=read(p/"litter-guard.log","R88_NATIVE")
    assert old==dict(stockSingleSeed=1,oldRealTinyBirths=8,fixedRealTinyBirths=4,sameNativePass=9672,
             actualBlockedLiveLowerHead=1,rootedLivingOwnerRetained=True,oneHeadControlSame=True,
             onePhaseLaterSame=True,disabledStateEqual=True,worldMaterialClosed=True)
    assert (c["oldPhysicalOccupancy"],c["oldActualFocalTerminalBirths"],c["newActualFocalTerminalBirths"],
            c["earlierRealBirthTick"],c["nextRealTerminalTick"],c["retainedNativeGrain"])==(1,1,0,9672,10440,3)
    assert all(c[k] is True for k in ("actualDepartureNoGhost","exactWhenOffBeforeOpportunity","physicalMotionBeforeContrastExact",
                                    "sameOwnerRootAndLowerTissuePreserved","waterAndMineralsClosed"))
    assert all(g[k] is True for k in ("unsupportedLiveLitterExactNoAttempt","drySupportedOrganicExact",
                                     "usualSoilPhysicalAndRngUnchanged","worldWaterAndMineralsClosed"))
    whole=g["existingStockWholeOrganicPayment"]
    assert (whole["realWholeSeed"],whole["realNewPlant"],whole["realGermTick"],whole["paidOrganicWater"],whole["paidOrganicN"])==(1,2,9680,1,1)
    a=g["twoActualTinySupportedPayments"]
    assert [x["seedRng"] for x in a]==[53021,73973]
    for x in a:
        assert (x["realPhysicalSeed"],x["realNewPlant"],x["realGermTick"],x["paidOrganicWater"],
                x["paidOrganicN"],x["sameIndependentRootAfter320"])==(3,5,9680,1,1,True)
    return g


def ledger(p,h,start,arm,d):
    q=json.loads(p.read_text())
    assert (q["height"],q["startTick"])==(h,start)
    old={}; flags={}; seen=set(); roots={}
    for seed,soil,at,n,w in q["readySupportedLitter"]:
        assert min(seed,soil)>=0 and (seed,soil) not in old and 0<soil%h<h-1 and start<=at<=start+44*D
        assert n>0 and w>0
        old[seed,soil]=(at,n,w)
    for at,seed,child,bed,n,w in q["paidLitterFlags"]:
        assert seed not in flags and (bed,at) not in seen and seed<child and n>0 and w>0 and 0<bed%h<h-1
        assert old.get((seed,bed),(at+1,0,0))[0]<=at
        seen.add((bed,at));flags[seed]=(child,at,bed-1,n,w)
    for seed,child,at,i,j,n0,n1,w0,w1 in q["actualOrganicDebits"]:
        assert seed not in roots and flags.get(seed)==(child,at,i,n0,w0) and j==i+1 and 0<j%h<h-1
        assert n0-n1==w0-w1==1
        roots[seed]=child
    assert set(roots)==set(flags)
    eligible=set(q["eligiblePaidSeedIDs"])
    assert len(eligible)==len(q["eligiblePaidSeedIDs"]) and eligible<=roots.keys() and len(eligible)<=d[44]["germinated"]
    for key,daily in (("eligibleLitterOneDayRoots","rooted1"),("eligibleLitterSevenDayEdible","smallEdible7")):
        x=q[key]
        assert len({c for c,_ in x})==len(x)<=d[44][daily]
        assert all(s in eligible and roots[s]==c for c,s in x)
    if arm=="stock":
        assert not old
    if arm!="litter":
        assert not roots
    return dict(actualReadySeedLitterObservations=len(old),actualReadyDistinctLitter=len({j for _,j in old}),
                paidTrueSupportedLitterGerms=len(roots),eligibleLitterPaid=len(eligible),
                actualLitterRooted1=len(q["eligibleLitterOneDayRoots"]),actualLitterEdible7=len(q["eligibleLitterSevenDayEdible"]))


def lane(case,arm):
    p=R/f"r89-litter-{case}-{arm}"
    q=read(p/"native.log","R89_DAYS")
    n=100 if case.startswith("f0") else 0
    h=17 if n else (300 if case.startswith("m300") else 450)
    start=(21 if case in ("f0-autumn","m450-wetland") else 1)*D
    d=q["days"]
    assert (q["case"],q["arm"],q["normalAge"],q["founders"])==(case,arm,True,n)
    assert [a["d"] for a in d]==list(range(45))
    assert len(q["cohortTicks"])==len(q["founderBirths"])==len({i for i,_ in q["founderBirths"]})==n
    assert all(type(e) is int and 0<=e<=36*D for e in q["cohortTicks"])
    assert not n or sum(b for _,b in q["founderBirths"])==d[44]["seeds"]
    assert all(a["closed"]==[q["initialWN"][0],4*q["initialWN"][1]] for a in d)
    assert all(re.fullmatch("[a-f0-9]{64}",q[k]) for k in ("initial","last"))
    if arm=="stock":
        assert all(e["packedRealAbove"]==e["small"]["realBirths"]==e["small"]["germination"]==e["small"]["actualEaten"]==0 for e in d)
    j={k:d[44][k] for k in ("seeds","germinated","rooted1","edible7","smallEdible7","miteNew")}
    j.update(earlyFoliage=sum(x["food"] for x in d[1:8]),lateFoliage=sum(x["food"] for x in d[15:36]),
             lateFungi=sum(x["fungi"] for x in d[15:36]),lateMiteDays=sum(x["mites"] for x in d[15:36]),
             founderLivingTicks=sum(q["cohortTicks"]),earlyFounderDeaths=sum(t<=3*D for t in q["cohortTicks"]),
             foundersReachingTen=sum(b>=10 for _,b in q["founderBirths"]))
    weeks=[]
    for lo,hi in ((15,21),(22,28),(29,35)):
        x=[a-b for a,b in zip(d[hi]["standardMeals"],d[lo-1]["standardMeals"])]
        tiny=d[hi]["small"]["actualEaten"]-d[lo-1]["small"]["actualEaten"]
        assert len(x)==4 and min(x)>=0 and tiny>=0
        weeks.append(dict(week=[lo,hi],grass=x[0],wholeSeed=x[1],fungus=x[2],other=x[3],
                          tinySeed=tiny,nominalSeedMealProxy=30*x[1]+7*tiny))
    return q,j,weeks,ledger(p/"litter-payments.json",h,start,arm,d)


def near(a,b):
    return b*5>=a*4 or a-b<=1


def gaps(a,b,wa,wb):
    z=[k for k in a if k not in ("edible7","smallEdible7","earlyFounderDeaths","foundersReachingTen") and not near(a[k],b[k])]
    if b["edible7"]<a["edible7"]:
        z.append("edible7")
    if b["earlyFounderDeaths"]>a["earlyFounderDeaths"]+5:
        z.append("earlyFounderDeaths")
    for x,y in zip(wa,wb):
        for k in ("grass","fungus","nominalSeedMealProxy"):
            if not near(x[k],y[k]):
                z.append(f"{k}-{x['week'][0]}")
    return z


def evaluate(case):
    q,metrics,weeks,s=zip(*(lane(case,arm) for arm in M))
    for b in q[1:]:
        for k in ("initial","initialWN"):
            assert q[0][k]==b[k]
        assert q[0]["days"][0]==b["days"][0] and [i for i,_ in q[0]["founderBirths"]]==[i for i,_ in b["founderBirths"]]
    a,b,c=metrics
    f=q[0]["founders"]==100
    opportunity=s[1]["actualReadyDistinctLitter"]>=3 and s[2]["eligibleLitterPaid"]>=3 and s[2]["actualLitterEdible7"]>=1
    maintained=(f and c["seeds"]>=1000 and c["smallEdible7"]>=1) or (not f and c["edible7"]>b["edible7"])
    return dict(case=case,f0=f,modes=M,metrics=metrics,weeklyTyped=weeks,litterPhysical=s,
                stockRegressions=gaps(a,c,weeks[0],weeks[2]),crownRegressions=gaps(b,c,weeks[1],weeks[2]),
                actualSupportedLitterQuality=opportunity,requiredBiology=maintained,
                exactAbsolute1000=f and c["seeds"]>=1000,netTrueSeeds=c["seeds"]-a["seeds"])


def main():
    proof=guards()
    allcases=list(map(evaluate,C))
    ok=all(c["actualSupportedLitterQuality"] and c["requiredBiology"] and not c["stockRegressions"] and
           not c["crownRegressions"] for c in allcases)
    tag="R89_SUPPORTED_LITTER_AND_FOOD_ADMITTED_FOR_HOLDOUTS" if ok else "R89_SUPPORTED_LITTER_ECOLOGY_NOT_ADMITTED"
    v=dict(label=tag,admittedForExpandedValidation=ok,physicalGuard=proof,release=False,cases=allcases)
    O.write_text(json.dumps(v,indent=2,sort_keys=True)+"\n")
    print(tag)
    for a in allcases:
        print(json.dumps(a,sort_keys=True))


if __name__=="__main__":
    main()
