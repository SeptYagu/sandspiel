"""Native game-mechanism matrix comparison, not proof of natural frequency."""
from pathlib import Path
import copy,json,sys
p=Path(sys.argv[1])
out=Path(sys.argv[2])
def load(arm):
    rows=(p/f"fungus-warm-fast-{arm}"/"run.log").read_text().splitlines()
    fields={}
    for prefix in ("FUNGUS_WARM_FAST_BOUNDARY","FUNGUS_WARM_FAST_RECOVERY"):
        fields[prefix]=[json.loads(r.split(" ",1)[1]) for r in rows if r.startswith(prefix+" ")]
    b=fields["FUNGUS_WARM_FAST_BOUNDARY"]
    rr,=fields["FUNGUS_WARM_FAST_RECOVERY"]
    assert [x["case"] for x in b]==list(range(12))
    return b,rr
a,x=load("stock");b,y=load("rest")
changes=[]
for old,new in zip(a,b):
    if old==new:
        assert old["case"] not in (0,5)
        continue
    assert old["case"] in (0,5)
    i=old["i"];c=copy.deepcopy(old)
    assert c["cells"][i][1]==19 and new["cells"][i][1]==20
    c["cells"][i][1]+=1
    assert c==new
    changes.append(old["case"])
assert changes==[0,5]
assert x["firstOriginalFeeding"] is None and x["arriveTick"]==y["arriveTick"]
assert x["finish"][1]=="Exhausted" and x["finish"][0]<x["arriveTick"]
assert y["paidBeforeContact"] and y["finish"] is None and y["arriveTick"]<y["firstOriginalFeeding"]
assert x["founderOriginal"]==y["founderOriginal"]
assert x["budget"]==y["budget"]
r=dict(status="MECHANISM_ONLY_ORIGINAL_FUNGUS_AMENDABLE_TO_REAL_LITTER",exactOneStepOnlyEnergy=changes,
       exactMandatoryPayAndNegativeCases=10,stock=x,treatment=y)
out.write_text(json.dumps(r,indent=2,sort_keys=True)+"\n")
print(json.dumps(r,sort_keys=True))
