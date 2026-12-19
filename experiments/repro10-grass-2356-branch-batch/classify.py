"""Interpret complete matched receipts, fail closed, no game execution."""
import json, os, re, sys
from pathlib import Path
root=Path(sys.argv[1])
def read(arm,case):
    artifact_dir=root/f"grass10-{arm}-{case}"
    text=(artifact_dir/"full.log").read_text()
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
    assert route["nursery_donor"]=="0" and route["nursery_reserve"]=="0"
    heads=rows("GRASS10_HEADS",1)[0]
    assert heads["old"]==route["terminal"] and heads["extra"]==route["extra_terminal"]
    assert int(heads["old_own_anchor"])<=int(heads["old"])
    assert int(heads["extra_own_anchor"])<=int(heads["extra"])
    assert int(heads["old_last"])<=int(heads["old"]) and int(heads["extra_last"])<=int(heads["extra"])
    assert heads["extra"]=="0"
    assert int(route["batch_paid"])<=2*int(route["branch"])
    if arm=="control": assert route["batch_paid"]=="0"
    else:
        opportunities=sum(int(gate[k]) for k in ("energy","mineral","landing","reserve_birth"))
        assert opportunities==int(route["branch"])
        assert int(gate["reserve_birth"])<=int(route["batch_paid"])<=2*int(gate["reserve_birth"])
    daily=[{k:int(v) for k,v in d.items()} for d in day]
    def longest(flags):
        best=run=0
        for flag in flags:
            run=run+1 if flag else 0
            best=max(run,best)
        return best
    prev=0
    for d in daily:
        d["meals_today"]=d["mite_meals"]-prev
        assert d["meals_today"]>=0
        prev=d["mite_meals"]
    living=[d for d in daily if d["living_mites"]>0]
    floors={k:min((d[k] for d in living),default=0) for k in ("live_grass","high_energy_leaf","F1_bed_contact")}
    gaps=dict(no_live_grass=longest(d["living_mites"]>0 and d["live_grass"]==0 for d in daily),
        no_high_energy=longest(d["living_mites"]>0 and d["high_energy_leaf"]==0 for d in daily),
        no_mite_meals=longest(d["living_mites"]>0 and d["meals_today"]==0 for d in daily))
    assert int(food["mite_founders"])==(10 if case in (4,5) else 0)
    assert food["mite_meals"]==day[-1]["mite_meals"]
    meta=(artifact_dir/"meta.txt").read_text().splitlines()
    assert meta[:3]==[os.environ["GITHUB_SHA"],arm,str(case)]
    assert len(meta)>=6 and re.fullmatch(r"[0-9a-f]{64}  crate/Cargo.lock",meta[3])
    return dict(seed=n,roots=r,food={k:int(v) for k,v in food.items()},gates=gate,routes=route,
        heads={k:int(v) for k,v in heads.items()},floors=floors,gaps=gaps,daily=daily,
        anchor=[ids,meta[3:6],*[done[k] for k in ("rng","water","mineral")]])
report=[]
for case in (0,1,4,5):
    b,c=(read(a,case) for a in ("control","batch"))
    assert b.pop("anchor")==c.pop("anchor")
    assert (b["seed"],b["roots"])=={0:(348,74),1:(385,55),4:(336,10),5:(410,36)}[case]
    if case in (4,5):
        assert b["food"]["mite_meals"]=={4:3568,5:3976}[case]
    keys=("live_grass_samples","high_energy_leaf_samples","live_food_days","F1_bed_contact_samples","mite_meals")
    report.append(dict(case=case,baseline=b,candidate=c,delta=c["seed"]-b["seed"],
        target=c["seed"]>=1000, paid_grains=int(c["routes"]["batch_paid"]), roots_ok=c["roots"]>=max(1,b["roots"]),
        same_parent_ok=c["heads"]["extra_last"]==0 and c["heads"]["extra"]==c["heads"]["extra_own_anchor"],
        food_ok=case not in (4,5) or (all(c["food"][k]>=b["food"][k] for k in keys) and
            all(c["floors"][k]>=b["floors"][k] for k in b["floors"]) and
            all(c["gaps"][k]<=b["gaps"][k] for k in b["gaps"]))))
print(json.dumps(report,indent=2))
if not all(x["same_parent_ok"] for x in report):
    print("RECEIPT_CLASS=VALID_EXTRA_TERMINAL_WITHOUT_SAME_PARENT_ANCHOR_OR_LAST_TISSUE")
    sys.exit(5)
if not all(x["roots_ok"] and x["food_ok"] for x in report):
    print("RECEIPT_CLASS=VALID_ROOT_OR_LIVE_FOOD_REGRESSION")
    sys.exit(3)
if all(x["target"] for x in report) and any(x["paid_grains"] for x in report):
    print("RECEIPT_CLASS=NATIVE_PANELS_GOAL_ROOT_AND_FOOD_PASS_NOT_RELEASE")
elif all(x["delta"]>=0 for x in report) and any(x["delta"]>0 and x["paid_grains"]>0 for x in report):
    print("RECEIPT_CLASS=VALID_PARTIAL_IMPROVEMENT_TARGET_NOT_MET")
    sys.exit(2)
else:
    print("RECEIPT_CLASS=VALID_NO_CONSISTENT_POSITIVE_F0_GAIN")
    sys.exit(4)
