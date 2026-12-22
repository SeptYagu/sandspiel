import json,re,sys
from pathlib import Path
t=Path(sys.argv[1]).read_text()
assert t.count("test result: ok. 1 passed; 0 failed;")==1
x,=re.findall(r"(?m)^(?:test [a-zA-Z0-9_:]+ \.\.\. )?R106_NATIVE (\{[^\n]+\})$",t)
r=json.loads(x)
assert r["simulationOnly"] is True and r["fieldOrRelease"] is False
assert [v["seed"] for v in r["positive"]]==[53021,73973]
for v in r["positive"]:
    assert v["opening"]==14416 and v["firstBite"]==[94,88] and v["stockEaten"] is True
    assert v["sameRootAt320"] is True and v["sameRngAtBite"] is True and v["notDay7OrOrdinaryAcceptance"] is True
    assert all(type(n) is int and n>0 for n in v["wn"]) and len(v["wn"])==2
    assert 14416<v["restoredOriginalEdible"]<=24016
    tick,i=v["actualSameOwnerNewLeaf"]
    assert 14416<tick<=24016 and 0<=i<34*24 and i!=15*24+13
want=[(35,64,"root"),(46,64,"root"),(40,55,"root"),(40,64,"rock"),(40,64,"frozen"),(40,64,"dry"),(40,64,"soil_heat")]
assert [(v["plantE"],v["miteE"],v["mode"]) for v in r["negative"]]==want
for v in r["negative"]:
    assert v["actualBothMeals"]==1 and v["same"] is True and v["originalStillAlive"]==(v["plantE"]>=46)
out=dict(classification="R106_CONTROLLED_TRUE_PRODUCER_RECOVERY_ONLY",scopeNoWholeEcologyInference=True,native=r)
Path(sys.argv[2]).write_text(json.dumps(out,sort_keys=True,indent=2)+"\n")
print(json.dumps(out,sort_keys=True))
