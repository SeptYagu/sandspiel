"""Interpret complete matched receipts, fail closed, no game execution."""
import json, os, re, sys
from pathlib import Path
root=Path(sys.argv[1]); arm=sys.argv[2] if len(sys.argv)>2 else "nursery"
assert arm in ("nursery","donor")
def read(arm,case):
    d=root/f"grass10-{arm}-{case}"
    text=(d/"full.log").read_text()
    def rows(tag,n):
        r=[dict(x.split("=",1) for x in s.split()[1:] if "=" in x) for s in text.splitlines() if s.startswith(tag+" ")]
        assert len(r)==n and all(x.pop("case")==str(case) for x in r),(arm,case,tag,len(r))
        return r
    assert re.search(r"^test result: ok\. 1 passed; 0 failed;",text,re.M)
    parent=rows("GRASS10_PARENT",100); ids=sorted({int(x["id"]) for x in parent});assert len(ids)==100
    for tag in ("GRASS10_DAY","GRASS10_FOOD_DAY"):
        day=rows(tag,37);assert [int(x["day"]) for x in day]==list(range(1,38))
    done,route,gate,food,stock=[rows("GRASS10_"+tag,1)[0] for tag in ("DONE","PATH","GATE","FOOD","STOCK")]
    n=int(done["seeds"]);r=int(done["sampled_rooted_day"])
    assert done["founders"]=="100" and stock["F0_censored"]=="0"
    assert sum(int(x["seeds"]) for x in parent)==sum(map(int,route.values()))==n
    assert r<=int(done["F1_plants"])<=n
    assert n==int(rows("GRASS10_DAY",37)[-1]["F0_seeds"])
    assert route["old_side"]=="0" and route["nursery_reserve"]==gate["reserve_birth"] and route["nursery_donor"]==gate["donor_birth"]
    if arm=="control": assert route["nursery_reserve"]=="0"
    if arm!="donor": assert route["nursery_donor"]=="0"
    assert int(food["mite_founders"])==(10 if case in (4,5) else 0)
    assert food["mite_meals"]==day[-1]["mite_meals"]
    meta=(d/"meta.txt").read_text().splitlines()
    assert meta[:3]==[os.environ["GITHUB_SHA"],arm,str(case)]
    assert len(meta)>=6 and re.fullmatch(r"[0-9a-f]{64}  crate/Cargo.lock",meta[3])
    return dict(seed=n,roots=r,food={k:int(v) for k,v in food.items()},gates=gate,routes=route,
        anchor=[ids,meta[3:6],*[done[k] for k in ("rng","water","mineral")]])
report=[]
for case in (0,1,4,5):
    b,c=(read(a,case) for a in ("control",arm))
    assert b.pop("anchor")==c.pop("anchor")
    if case in (0,1):
        assert (b["seed"],b["roots"])=={0:(348,74),1:(385,55)}[case]
    keys=("live_grass_samples","high_energy_leaf_samples","live_food_days","F1_bed_contact_samples","mite_meals")
    report.append(dict(case=case,baseline=b,candidate=c,delta=c["seed"]-b["seed"],
        target=c["seed"]>=1000, roots_ok=c["roots"]>=max(1,b["roots"]),
        food_ok=case not in (4,5) or all(c["food"][k]>=b["food"][k] for k in keys)))
print(json.dumps(report,indent=2))
if not all(x["roots_ok"] and x["food_ok"] for x in report):
    print("RECEIPT_CLASS=VALID_ROOT_OR_LIVE_FOOD_REGRESSION")
    sys.exit(3)
if all(x["target"] for x in report):
    print("RECEIPT_CLASS=NATIVE_PANELS_GOAL_ROOT_AND_FOOD_PASS_NOT_RELEASE")
elif all(x["delta"]>=0 for x in report) and any(x["delta"]>0 for x in report):
    print("RECEIPT_CLASS=VALID_PARTIAL_IMPROVEMENT_TARGET_NOT_MET")
    sys.exit(2)
else:
    print("RECEIPT_CLASS=VALID_NO_CONSISTENT_POSITIVE_F0_GAIN")
    sys.exit(4)
