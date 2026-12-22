from pathlib import Path
import json,re,sys
s=Path(sys.argv[1]).read_text()
assert s.count("test result: ok. 1 passed; 0 failed;")==1
line,=re.findall(r"(?m)^(?:test [a-zA-Z0-9_:]+ \.\.\. )?R109_GUARD (\{[^\n]+\})$",s)
p=json.loads(line)
assert p["onlyIsolatedFixtures"] and p["notOrdinaryEcologyOrRelease"]
old=p["replayedOldFloatingBed"]
assert old["sameStockBirth"]==1 and old["supportMoved"] and old["originalGrassDetached"]==2 and old["actualMeals"]==0
assert [z["day"] for z in p["positive"]]==[3,3,13,13]
assert len({(z["day"],z["seed"]) for z in p["positive"]})==4
for z in p["positive"]:
    old,=z["stock"];a,b=z["test"];assert old[1]==a[1] and a[0]!=b[0] and a[1]!=b[1]
    assert old[2:]==[35,1,0] and a[2:]==[18,1,0] and b[2:]==[17,1,0]
    assert z["sameRngAtBrood"] and z["otherCellsEqual"] and [z["energyPaid"],z["energyLoss"]]==[36,1]
    assert z["stockParentAfter"]==[60,2,1] and z["testParentAfter"]==[60,1,0]
    for q,children in zip(z["closelyTrackedOrdinaryGrowth"],([old],[a,b])):
        assert q["wn"]==z["wn"] and q["until"]==z["tick"]+2416
        assert [m[0] for m in q["mature"]]==[m[0] for m in children]
        assert len(q["meals"])==len(children)
        assert all(z["tick"]<t<=q["until"] and 20<=e1-e0<=30 and i!=j and food in {11, 18, 19, 25, 28} and food_e>=0 for t,e0,e1,i,j,food,food_e in q["meals"])
assert [q["scenario"] for q in p["negative"]]==["short_n","short_w","one_room","room_without_support","room_too_cold","young","offphase","predator"]
assert [q["stockBirths"] for q in p["negative"]]==[1,1,1,1,1,0,0,1]
assert all(q["sameBytesAndLineage"] for q in p["negative"])
dest=json.dumps(p,sort_keys=True,indent=2)+"\n"
Path(sys.argv[2]).write_text(dest)
print("R109_GUARD_VALIDATED: four actual two-body microcases, eight negative outcomes, no ordinary ecology claim")
