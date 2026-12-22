"""Fail on corrupted evidence; classify a valid screen without a release claim."""
from collections import defaultdict
from pathlib import Path
import json
import re
import sys

ROOT = Path(sys.argv[1])
OUT = Path(sys.argv[2])
MODES = ("stock", "compact", "ledge")
CASES = ("f0-spring", "f0-autumn", "m300-grass", "m450-wetland")
DAY = 9600


def native_log(directory, name, tag):
    regex = re.compile(r"^(?:test [a-zA-Z0-9_:]+ \.\.\. )?" + tag + r" (\{.*\})$")
    out, = [json.loads(m.group(1)) for row in (directory / name).read_text().splitlines()
            if (m := regex.fullmatch(row))]
    return out


def near(old, new):
    return new * 5 >= old * 4 or old - new <= 1


def metrics(row):
    d = row["days"]
    z = {k: d[44][k] for k in ("seeds", "germinated", "rooted1", "edible7", "smallEdible7", "miteNew")}
    z.update(earlyFoliage=sum(x["food"] for x in d[1:8]),
             lateFoliage=sum(x["food"] for x in d[15:36]),
             lateFungi=sum(x["fungi"] for x in d[15:36]),
             lateMiteDays=sum(x["mites"] for x in d[15:36]),
             founderLivingTicks=sum(row["cohortTicks"]),
             earlyFounderDeaths=sum(x <= 3 * DAY for x in row["cohortTicks"]))
    return z


def meals(row):
    d = row["days"]
    weeks = []
    for lo, hi in ((15, 21), (22, 28), (29, 35)):
        x = [a - b for a, b in zip(d[hi]["standardMeals"], d[lo - 1]["standardMeals"])]
        tiny = d[hi]["small"]["actualEaten"] - d[lo - 1]["small"]["actualEaten"]
        assert len(x) == 4 and min(x) >= 0 and tiny >= 0
        weeks.append(dict(week=[lo, hi], grass=x[0], classicSeed=x[1], fungus=x[2], other=x[3],
                          tinySeed=tiny, nominalSeedMealProxy=30*x[1]+7*tiny))
    return weeks


def open_lane(case, arm):
    folder = ROOT / f"r83-ledge-{case}-{arm}"
    row = native_log(folder, "native.log", "R83_DAYS")
    counts = row["founderBirths"]
    n = 100 if case.startswith("f0") else 0
    assert (row["case"], row["arm"], row["normalAge"], row["founders"]) == (case, arm, True, n)
    assert len(row["cohortTicks"]) == len(counts) == n == len({i for i, _ in counts})
    assert all(type(x) is int and 0 <= x <= 36 * DAY for x in row["cohortTicks"])
    assert all(type(x) is int and x >= 0 for _, x in counts)
    assert not n or sum(x for _, x in counts) == row["days"][44]["seeds"]
    assert [x["d"] for x in row["days"]] == list(range(45))
    for key in ("initial", "last"):
        assert re.fullmatch("[0-9a-f]{64}", row[key])
    assert all(d["closed"] == [row["initialWN"][0], 4 * row["initialWN"][1]] for d in row["days"])
    assert all(a["packedRealAbove"] <= b["packedRealAbove"] for a, b in zip(row["days"], row["days"][1:]))
    if arm == "stock":
        assert all(d["packedRealAbove"] == d["small"]["realBirths"] == d["small"]["germination"]
                   == d["small"]["actualEaten"] == 0 for d in row["days"])
    proof = json.loads((folder / "physical-routes.json").read_text())
    assert set(proof) == {"lateral", "firstActualDrop", "paidGermsAfterRoute", "eligibleSeedIDs", "eligibleEdible7AfterRoute"}
    if arm != "ledge":
        assert not any(proof.values())
    h = 17 if n else (300 if case.startswith("m300") else 450)
    return row, route_counts(proof, row, h)


def route_counts(proof, row, h):
    lateral = defaultdict(list)
    seen = set()
    for tick, seed, src, dest, target in proof["lateral"]:
        assert (tick, seed) not in seen
        seen.add((tick, seed))
        assert src[1] == dest[1] == target[1] - 1 and src[1] % 2 == 1
        assert abs(src[0] - dest[0]) == 1 and 2 <= abs(src[0] - target[0]) <= 3
        assert (src[0] < dest[0]) == (src[0] < target[0])
        lateral[seed].append((tick, target))
    crossed = {}
    for seed, tick, src, dst in proof["firstActualDrop"]:
        assert seed in lateral and seed not in crossed
        assert src[1] + 1 == dst[1] and abs(src[0] - dst[0]) <= 1
        latest = max((s, p) for s, p in lateral[seed] if s < tick)
        assert latest[1] == dst and tick - latest[0] <= 24
        crossed[seed] = tick
    germ = {}
    for seed, child, tick, above, soil, n0, n1, w0, w1 in proof["paidGermsAfterRoute"]:
        assert seed in crossed and seed not in germ and seed < child and crossed[seed] < tick
        assert above % h + 1 < h and soil == above+1 and n0 - n1 == w0 - w1 == 1
        germ[seed] = child
    eligible = proof["eligibleSeedIDs"]
    assert len(set(eligible)) == len(eligible) and set(eligible) <= set(germ)
    assert len(eligible) <= row["days"][44]["germinated"]
    edible = proof["eligibleEdible7AfterRoute"]
    assert len({child for child, _ in edible}) == len(edible)
    assert all(seed in eligible and germ.get(seed) == child for child, seed in edible)
    assert len(edible) <= row["days"][44]["smallEdible7"]
    return dict(actualLateral=len(seen), uniqueGrains=len(lateral),
                actualApertureDrops=len(crossed), allPaidGermsAfterRoute=len(germ),
                eligiblePaidGermsAfterRoute=len(eligible), eligibleEdible7AfterRoute=len(edible))


def no_regression(old, new, old_meals, new_meals):
    checks = [k for k, x in old.items()
              if k not in ("edible7", "smallEdible7", "earlyFounderDeaths") and not near(x, new[k])]
    if new["edible7"] < old["edible7"]:
        checks.append("edible7")
    if new["earlyFounderDeaths"] > old["earlyFounderDeaths"] + 5:
        checks.append("earlyFounderDeaths")
    for x, y in zip(old_meals, new_meals):
        for k in ("grass", "fungus", "nominalSeedMealProxy"):
            if not near(x[k], y[k]):
                checks.append(f"{k}-{x['week'][0]}")
    return checks


def evaluate(case):
    data, routes = zip(*(open_lane(case, arm) for arm in MODES))
    old, compact, ledge = data
    for other in (compact, ledge):
        assert (old["initial"], old["initialWN"], old["days"][0]) == (other["initial"], other["initialWN"], other["days"][0])
        assert [q for q, _ in old["founderBirths"]] == [q for q, _ in other["founderBirths"]]
    m = list(map(metrics, data))
    f = list(map(meals, data))
    stock_fails = no_regression(m[0], m[2], f[0], f[2])
    compact_fails = no_regression(m[1], m[2], f[1], f[2])
    concrete = routes[2]
    f0 = old["founders"] == 100
    gain = m[2]["seeds"] - m[0]["seeds"]
    return dict(case=case, f0=f0, modes=MODES, metrics=m, routeCounts=concrete, weeklyTyped=f,
                stockRegressions=stock_fails, compactRegressions=compact_fails, actualNetSeeds=gain,
                founderCriterion=f0 and gain >= max(15, (m[0]["seeds"]+9)//10) and m[2]["smallEdible7"] > 0,
                treatmentF0Over1000=f0 and m[2]["seeds"] >= 1000,
                earlyRealFoliage=[[x["food"] for x in row["days"][:8]] for row in data])


def main():
    g = ROOT / "r83-ledge-guard"
    stock = native_log(g, "native.log", "R78_NATIVE")
    prior = native_log(g, "route-guard.log", "R82_NATIVE")
    assert stock == dict(stockSingleSeed=1, oldRealTinyBirths=8, fixedRealTinyBirths=4, sameNativePass=9672,
                         actualBlockedLiveLowerHead=1, rootedLivingOwnerRetained=True, oneHeadControlSame=True,
                         onePhaseLaterSame=True, disabledStateEqual=True, worldMaterialClosed=True)
    assert all(prior[k] is True for k in ("ordinaryOpenPathUnchanged", "extendedSealedShelfUnchanged",
                                         "realSameSeedAndMatterClosed", "noDoubleRollPerPass"))
    assert [(i["seed"], i["openingColumn"], i["firstActualGermTick"])
            for i in prior["mirroredActualPaidRoutes"]] == [(53021,5,9736),(73973,1,9712)]
    assert all(r["aliveDirectRoot320"] is True and r["legacySameSeedGermAtThatClock"] is False
               and r["realN"] == r["realW"] == 1 for r in prior["mirroredActualPaidRoutes"])
    items = [evaluate(c) for c in CASES]
    maps = [i for i in items if not i["f0"]]
    ordinary_scope = (all(i["routeCounts"]["eligiblePaidGermsAfterRoute"] >= 3
                          and i["routeCounts"]["eligibleEdible7AfterRoute"] >= 1 for i in maps)
                      and any(i["metrics"][2]["edible7"] > i["metrics"][1]["edible7"] for i in maps))
    good = (ordinary_scope and all(i["founderCriterion"] for i in items if i["f0"])
            and all(not (i["stockRegressions"] or i["compactRegressions"]) for i in items))
    label = "R83_ROUTE_AND_ORDINARY_FOOD_ADMITTED_FOR_EXPANSION" if good else "R83_PHYSICAL_LEDGE_ECOLOGY_NOT_ADMITTED"
    result = dict(label=label, adequateOrdinaryRoute=ordinary_scope,
                  admittedForExpandedValidation=good, release=False, physicalGuard=prior, cases=items)
    OUT.write_text(json.dumps(result, sort_keys=True, indent=2)+"\n")
    print(label)
    for i in items:
        print(json.dumps(i, sort_keys=True))


if __name__ == "__main__":
    main()
