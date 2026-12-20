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
    assert all(route[k]=="0" for k in ("old_side","nursery_reserve","nursery_donor","extra_terminal","batch_paid"))
    heads=rows("GRASS10_HEADS",1)[0]
    assert heads["old"]==route["terminal"] and heads["extra"]=="0"
    assert route["root_light_paid"]==gate["root_light_birth"]
    if arm=="control":
        assert route["root_light_paid"]=="0" and all(int(v)==0 for v in gate.values())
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
    habitat={k:int(v) for k,v in rows("GRASS10_HABITAT",1)[0].items()}
    habitat_daily=[{k:int(v) for k,v in d.items()} for d in rows("GRASS10_HABITAT_DAY",37)]
    assert [d["day"] for d in habitat_daily]==list(range(1,38))
    assert all(0<=d["seed_crowded"]<=d["seeds_grid"] and 0<=d["seed_on_viable_bed"]<=d["seeds_grid"]
        and 0<=d["mite_young"]<=d["mite_alive"] for d in habitat_daily)
    assert habitat["mite_young_samples"]<=habitat["mite_samples"]
    assert habitat["seed_crowded_samples"]<=habitat["seed_samples"] and habitat["seed_bed_samples"]<=habitat["seed_samples"]
    assert habitat["mite_engine_food_hits"]==habitat_daily[-1]["engine_food_hits"]
    assert habitat["mite_f1_day"]<=int(food["mite_F1"])
    assert habitat["rerouted"]<=int(route["root_light_paid"])
    if arm!="dispersal": assert habitat["rerouted"]==0
    meta=(artifact_dir/"meta.txt").read_text().splitlines()
    assert meta[:3]==[os.environ["GITHUB_SHA"],arm,str(case)]
    assert len(meta)>=6 and re.fullmatch(r"[0-9a-f]{64}  crate/Cargo.lock",meta[3])
    return dict(seed=n,roots=r,food={k:int(v) for k,v in food.items()},gates=gate,routes=route,
        heads={k:int(v) for k,v in heads.items()},floors=floors,gaps=gaps,daily=daily,habitat=habitat,habitat_daily=habitat_daily,
        anchor=[ids,meta[3:6],*[done[k] for k in ("rng","water","mineral")]])
# Guard availability and demography independently of changing animal abundance.
def exposure_access(z,base):
    n=z["habitat"]["mite_samples"];d=base["habitat"]["mite_samples"]
    if d==0:return True
    if n==0:return False
    bites=z["food"]["mite_meals"]*d>=base["food"]["mite_meals"]*n
    finds=z["habitat"]["mite_engine_food_hits"]*d>=base["habitat"]["mite_engine_food_hits"]*n
    return bites or finds
def ratios(x):
    h=x["habitat"]; n=h["mite_samples"]; m=h["seed_samples"]
    return dict(bites_per_mite_sample=x["food"]["mite_meals"]/n if n else None,
        engine_food_hits_per_mite_sample=h["mite_engine_food_hits"]/n if n else None,
        near_seed_crowding=h["seed_crowded_samples"]/m if m else None,
        seed_bed_contact=h["seed_bed_samples"]/m if m else None)
report=[]
for case in (0,1,4,5):
    b,r,c=(read(a,case) for a in ("control","root-light","dispersal"))
    assert b.pop("anchor")==r.pop("anchor")==c.pop("anchor")
    assert (b["seed"],b["roots"])=={0:(348,74),1:(385,55),4:(336,10),5:(410,36)}[case]
    assert (r["seed"],r["roots"],int(r["routes"]["root_light_paid"]))=={
        0:(905,68,774),1:(1018,41,874),4:(771,37,635),5:(945,88,789)}[case]
    avail=("live_grass_samples","high_energy_leaf_samples","live_food_days","F1_bed_contact_samples")
    surv=("mite_founder_ticks","mite_f1_day")
    if case in (4,5):
        assert b["food"]["mite_meals"]=={4:3568,5:3976}[case]
        assert r["food"]["mite_meals"]=={4:2826,5:3891}[case]
    # The public arm is the safety floor; report R6 retreat separately.
    def availability_ok(x,ref):
        return all(x["food"][k]>=ref["food"][k] for k in avail) and all(
            x["floors"][k]>=ref["floors"][k] for k in ref["floors"]) and all(
            x["gaps"][k]<=ref["gaps"][k] for k in ref["gaps"])
    alive_ok=case not in (4,5) or (
        all(c["habitat"][k]>=b["habitat"][k] for k in surv) and c["food"]["mite_F1"]>=b["food"]["mite_F1"])
    report.append(dict(case=case,baseline=b,r6=r,candidate=c,ratios={"baseline":ratios(b),"r6":ratios(r),"candidate":ratios(c)},
        delta_vs_r6=c["seed"]-r["seed"],roots_vs_r6=c["roots"]-r["roots"],paid_grains=int(c["routes"]["root_light_paid"]),
        preferred_grains=c["habitat"]["rerouted"],target=c["seed"]>=1000,
        roots_ok=c["roots"]>=max(1,b["roots"],r["roots"]),availability_r6=case not in (4,5) or availability_ok(c,r),
        availability_live=case not in (4,5) or availability_ok(c,b),mite_survival=alive_ok,
        access_live=case not in (4,5) or exposure_access(c,b)))
print(json.dumps(report,indent=2))
guards=("roots_ok","availability_live","mite_survival","access_live")
if not all(all(x[k] for k in guards) for x in report):
    print("RECEIPT_CLASS=VALID_ROOT_FOOD_SURVIVAL_OR_REAL_ACCESS_REGRESSION")
    sys.exit(3)
if all(x["target"] for x in report) and any(x["preferred_grains"]>0 for x in report):
    print("RECEIPT_CLASS=NATIVE_PANELS_GOAL_ROOT_AND_FOOD_PASS_NOT_RELEASE")
elif all(x["delta_vs_r6"]>=0 for x in report) and any(
        x["preferred_grains"]>0 and (x["delta_vs_r6"]>0 or x["roots_vs_r6"]>0) for x in report):
    print("RECEIPT_CLASS=VALID_PARTIAL_IMPROVEMENT_TARGET_NOT_MET")
    sys.exit(2)
else:
    print("RECEIPT_CLASS=VALID_NO_CONSISTENT_POSITIVE_DISPERSAL_GAIN")
    sys.exit(4)
