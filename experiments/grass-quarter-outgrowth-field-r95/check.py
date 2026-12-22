import json
import re
import sys
from pathlib import Path

s = Path(sys.argv[1]).read_text()
assert s.count("test result: ok. 1 passed; 0 failed;")==1
m = re.findall(r"(?m)^(?:test [a-zA-Z0-9_:]+ \.\.\. )?R92_NATIVE (\{[^\n]+\})$",s)
assert len(m)==1
r=json.loads(m[0])
assert r["dryNegativeNoGrowth"] is True
assert r["sameNormalAgeAndNoDuplicate"] is True
assert r["additionalPhysicalSeedBirthsAtPromotion"]==0
assert len(r["crowded"])==len(r["solo"])==2
assert [g["rng"] for g in r["solo"]]==[53021,73973]
assert [g["rng"] for g in r["crowded"]]==[53021,73973]
for c in r["crowded"]:
    assert c["coexistingAt320"]==2 and c["actualWholeAdultAtCrowdedSite"] is False
    assert c["endTicks"]-c["beforeTicks"]==320
    assert c["unchangedPublicStockControlBodyCount"]==4
    assert len(set(c["seedIDsOriginal"]))==4 and c["support"]=="Soil"
    rows=c["twoSeparateOwnedRooted"]
    assert len(rows)==len(set(x[0] for x in rows))==len(set(x[1] for x in rows))==2
    for seed,root,tick,position,bed,w0,w1,n in rows:
        assert seed in c["seedIDsOriginal"] and root not in c["seedIDsOriginal"]
        assert tick>9672 and bed==position+1
        assert w0==w1+1 and n>=0
for c in r["solo"]:
    root,seed,created,adult,position,bed,n0,n1,stamp=c["actualOneLineagePromotion"]
    assert root!=seed and adult>created>9672 and bed==position+1 and n0==n1+1
    assert c["ageStampRetained"] is True and c["coarseElderCountedAsNewBirth"] is False
    assert len(c["actualSolarWDebits"])==2
    assert c["trace320Tick"]-adult==320 and c["fullSquareControlPaidOriginal"] is True
    for rid,clock,site,outlet,w0,w1,e in c["actualSolarWDebits"]:
        assert rid==root and created<clock<=adult and site==position and outlet<position and w0==w1+1
assert any(x["day7ActualRootedVigorous"] is True for x in r["solo"])
result=dict(classification="R92_NATIVE_ROOTED_QUARTER_FEASIBILITY_ONLY",native=r)
Path(sys.argv[2]).write_text(json.dumps(result,sort_keys=True,indent=2)+"\n")
print(json.dumps(result,sort_keys=True))
