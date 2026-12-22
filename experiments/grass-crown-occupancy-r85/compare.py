"""Reproducible three-arm real normal grass comparison. A pass is not release."""
from pathlib import Path
from collections import Counter
import json
import re
import sys

ROOT, OUT = map(Path, sys.argv[1:3])
DAY = 9600
MODES = ("stock", "compact", "occupancy")
CASES = ("f0-spring", "f0-autumn", "m300-grass", "m450-wetland")


def marker(p, tag):
    rx = re.compile(r"^(?:test [a-zA-Z0-9_:]+ \.\.\. )?" + tag + r" (\{.*\})$")
    result, = [json.loads(m.group(1)) for line in p.read_text().splitlines()
               if (m := rx.fullmatch(line))]
    return result


def near(old, new):
    return 5*new >= 4*old or old-new <= 1


def metrics(row):
    d = row["days"]
    z = {k: d[44][k] for k in ("seeds", "germinated", "rooted1", "edible7", "smallEdible7", "miteNew")}
    z.update(earlyFoliage=sum(x["food"] for x in d[1:8]),
             lateFoliage=sum(x["food"] for x in d[15:36]),
             lateFungi=sum(x["fungi"] for x in d[15:36]),
             lateMiteDays=sum(x["mites"] for x in d[15:36]),
             founderLivingTicks=sum(row["cohortTicks"]),
             earlyFounderDeaths=sum(x <= 3*DAY for x in row["cohortTicks"]),
             foundersReachingTen=sum(b >= 10 for _, b in row["founderBirths"]))
    return z


def meals(row):
    d = row["days"]
    observed = []
    for lo, hi in ((15,21), (22,28), (29,35)):
        x = [a-b for a,b in zip(d[hi]["standardMeals"],d[lo-1]["standardMeals"])]
        tiny = d[hi]["small"]["actualEaten"]-d[lo-1]["small"]["actualEaten"]
        assert len(x) == 4 and min(x) >= 0 and tiny >= 0
        observed.append(dict(week=[lo,hi],grass=x[0],classicSeed=x[1],fungus=x[2],other=x[3],
                             tinySeed=tiny,nominalSeedMealProxy=30*x[1]+7*tiny))
    return observed


def occupancy(p, arm, expected_height, expected_start):
    raw = json.loads(p.read_text())
    rows, retained = raw["events"],raw["samePatchRootedEdibleAtDaily"]
    h, start = raw["upperHeight"],raw["startTick"]
    assert (h,start)==(expected_height,expected_start)
    if arm == "stock":
        assert not rows and not retained
    elif arm == "compact":
        assert not retained
    unique = {}
    parent_hits = Counter()
    grain_origins = Counter()
    for at,i,seed,born,n,focus,mother,blocked in rows:
        assert start <= born < at <= start+44*DAY and at % 8 == 0 and born % 8 == 0
        assert min(i,seed,focus,mother) >= 0 and i % h + 2 < h
        assert 1<=n<=4 and (at,i) not in unique and seed>mother
        assert blocked is (arm=="occupancy")
        unique[(at,i)] = (seed,focus)
        parent_hits[focus]+=1
        grain_origins["sameParent" if focus==mother else "differentParent"]+=1
    same = set()
    kept_parent = set()
    for at,i,seed,focus,day in retained:
        assert arm=="occupancy" and unique[(at,i)] == (seed,focus) and (at,i) not in same
        assert 1<=day<=44 and start+(day-1)*DAY<at<=start+day*DAY
        same.add((at,i))
        kept_parent.add(focus)
    return dict(realOlderOccupancyEvents=len(unique),distinctFocalGrass=len(parent_hits),
                oldestSameParent=grain_origins["sameParent"],olderDifferentParent=grain_origins["differentParent"],
                blockedActualConsultations=len(unique) if arm=="occupancy" else 0,
                exactFocalPatchStillRootedEdible=len(same),retainedFocalOwners=len(kept_parent))


def open_lane(case, arm):
    directory=ROOT/f"r85-crown-{case}-{arm}"
    d=marker(directory/"native.log","R85_DAYS")
    n=100 if case.startswith("f0") else 0
    h=17 if n else (300 if case.startswith("m300") else 450)
    start=(21 if case in ("f0-autumn","m450-wetland") else 1)*DAY
    assert (d["case"],d["arm"],d["normalAge"],d["founders"])==(case,arm,True,n)
    ids=d["founderBirths"]
    assert len(ids)==len({i for i,_ in ids})==len(d["cohortTicks"])==n
    assert all(type(x) is int and 0<=x<=36*DAY for x in d["cohortTicks"])
    assert all(type(b) is int and b>=0 for _,b in ids)
    assert not n or sum(b for _,b in ids)==d["days"][44]["seeds"]
    assert [a["d"] for a in d["days"]]==list(range(45))
    assert all(a["closed"]==[d["initialWN"][0],4*d["initialWN"][1]] for a in d["days"])
    assert re.fullmatch("[0-9a-f]{64}",d["initial"]) and re.fullmatch("[0-9a-f]{64}",d["last"])
    if arm=="stock":
        assert all(a["packedRealAbove"]==a["small"]["realBirths"]==a["small"]["actualEaten"]==a["small"]["germination"]==0
                   for a in d["days"])
    assert all(x["packedRealAbove"]<=y["packedRealAbove"] for x,y in zip(d["days"],d["days"][1:]))
    return d,occupancy(directory/"focal-occupancy.json",arm,h,start)


def guard_criteria():
    p=ROOT/"r85-crown-guard"
    old=marker(p/"native.log","R78_NATIVE")
    proof=marker(p/"occupancy-guard.log","R84_NATIVE")
    assert old == dict(stockSingleSeed=1, oldRealTinyBirths=8, fixedRealTinyBirths=4, sameNativePass=9672,
                       actualBlockedLiveLowerHead=1, rootedLivingOwnerRetained=True, oneHeadControlSame=True,
                       onePhaseLaterSame=True, disabledStateEqual=True, worldMaterialClosed=True)
    assert (proof["earlierRealBirthTick"],proof["nextRealTerminalTick"],proof["oldPhysicalOccupancy"],
            proof["retainedNativeGrain"],proof["oldActualFocalTerminalBirths"],proof["newActualFocalTerminalBirths"],
            proof["allSameOwnerBirthsThatPass"])==(9672,10440,1,3,1,0,[1,0])
    assert all(proof[k] is True for k in ("actualDepartureNoGhost","exactWhenOffBeforeOpportunity","physicalMotionBeforeContrastExact",
                                         "sameOwnerRootAndLowerTissuePreserved","waterAndMineralsClosed"))
    return proof


def evaluate(case):
    data, events=zip(*(open_lane(case, arm) for arm in MODES))
    for other in data[1:]:
        assert (data[0]["initial"],data[0]["initialWN"],data[0]["days"][0])==(other["initial"],other["initialWN"],other["days"][0])
        assert [i for i,_ in data[0]["founderBirths"]]==[i for i,_ in other["founderBirths"]]
    a,b,c=map(metrics,data)
    f=list(map(meals,data))
    bad=[k for k in a if k not in ("edible7","smallEdible7","earlyFounderDeaths","foundersReachingTen") and not near(a[k],c[k])]
    if c["edible7"]<a["edible7"]:
        bad.append("edible7")
    if c["earlyFounderDeaths"]>a["earlyFounderDeaths"]+5:
        bad.append("earlyFounderDeaths")
    for x,y in zip(f[0],f[2]):
        for k in ("grass","fungus","nominalSeedMealProxy"):
            if not near(x[k],y[k]):
                bad.append(f"{k}-{x['week'][0]}")
    amount=c["seeds"]-a["seeds"]
    f0=data[0]["founders"]==100
    return dict(case=case, modes=MODES,f0=f0, metrics=[a,b,c], weeklyTyped=f, occupancy=events,
                regressionsVsPublic=bad, netTrueSeedGain=amount,
                founderCriterion=f0 and amount>=max(15,(a["seeds"]+9)//10) and c["smallEdible7"]>0,
                actualFieldOccupancyCriterion=events[1]["realOlderOccupancyEvents"]>=3 and events[2]["retainedFocalOwners"]>=3,
                lateFoliageGainVsCompact=c["lateFoliage"]-b["lateFoliage"],
                actualF0Reached1000=f0 and c["seeds"]>=1000)


def main():
    proof=guard_criteria()
    items=list(map(evaluate,CASES))
    f0=[i for i in items if i["f0"]]
    maps=[i for i in items if not i["f0"]]
    good=(all(not i["regressionsVsPublic"] and i["actualFieldOccupancyCriterion"] for i in items)
          and all(i["founderCriterion"] for i in f0)
          and any(i["lateFoliageGainVsCompact"]>0 for i in f0)
          and any(i["lateFoliageGainVsCompact"]>0 for i in maps))
    verdict="R85_CROWN_AND_FOOD_ADMITTED_FOR_EXPANSION" if good else "R85_CROWN_OCCUPANCY_NOT_ADMITTED"
    result=dict(label=verdict,admittedForExpandedValidation=good, release=False, physicalGuard=proof,cases=items)
    OUT.write_text(json.dumps(result, sort_keys=True, indent=2)+"\n")
    print(verdict)
    for i in items:
        print(json.dumps(i, sort_keys=True))


if __name__=="__main__":
    main()
