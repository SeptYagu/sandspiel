import json,re,sys
from pathlib import Path
p=Path(sys.argv[1]).read_text()
assert p.count("test result: ok. 1 passed; 0 failed;")==1
raw,=re.findall(r"(?m)^(?:test [a-zA-Z0-9_:]+ \.\.\. )?R122_NATIVE (\{[^\n]+\})$",p)
x=json.loads(raw)
assert x["actualFiniteDryNoNewSeed"] is True and x["actualZeroMineralNoNewSeed"] is True
assert x["notLargeMapOrRelease"] is True and x["fixedCohortNotCountedAsEcology"] is True
assert x["genuineMineralDeniedEvents"]>0 and x["normalPrior"]["fullSquareControlPaidOriginal"] is True
a,b=x["retainedAndFed"]
assert [a["rng"],b["rng"]]==[53021,73973] and a["nativeAdultBite"] is None and b["nativeAdultBite"][2]>0
for r in [a,b]:
    assert r["coarsePromotion"] is False and r["atSevenRooted"] is True
    assert r["initialPaidSeed"]!=r["sameSmallAdult"] and r["sameSmallAdult"]!=r["trueIndependentChild"][1]
    assert all(i[1]==r["sameSmallAdult"] for i in r["physicalBorn"])
    assert len({s[2] for s in r["physicalBorn"]})==len(r["physicalBorn"])
    assert r["trueIndependentChild"][0] in {s[2] for s in r["physicalBorn"]}
z={"status":"R122_NATIVE_FULL_SMALL_CYCLE_MECHANISM_ONLY","raw":x,"actualLargeMapNotRun":True,"publication":False}
Path(sys.argv[2]).write_text(json.dumps(z,sort_keys=True,indent=2)+"\n")
print(z["status"])
