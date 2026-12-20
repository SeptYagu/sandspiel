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
    cum=[0]+[int(x["F0_seeds"]) for x in rows("GRASS10_DAY",37)]
    assert n==cum[-1] and cum==sorted(cum)
    daily_plan=[b-a for a,b in zip(cum,cum[1:])]
    paths=[{k:int(v) for k,v in r.items()} for r in rows("GRASS10_PATH_DAY",37)]
    assert [d["day"] for d in paths]==list(range(1,38))
    assert all(d["branch"]+d["terminal"]+d["root_paid"]==cum[d["day"]] for d in paths)
    assert paths[-1]["branch"]==int(route["branch"]) and paths[-1]["terminal"]==int(route["terminal"])
    assert paths[-1]["root_paid"]==int(route["root_light_paid"])
    for k in ("branch","terminal","root_paid"):
        assert [r[k] for r in paths]==sorted(r[k] for r in paths)
    gate_daily=[{k:int(v) for k,v in z.items()} for z in rows("GRASS10_GATE_DAY",37)]
    assert [d["day"] for d in gate_daily]==list(range(1,38))
    keys=("cold_hot","dark","energy","water","mineral","landing","unrooted","root_paid")
    assert all([d[k] for d in gate_daily]==sorted(d[k] for d in gate_daily) for k in keys)
    assert all(gate_daily[-1][k]==int(gate[k]) for k in keys if k!="root_paid")
    assert all(a["root_paid"]==b["root_paid"] for a,b in zip(gate_daily,paths))
    slide={k:int(v) for k,v in rows("GRASS10_SLIDE",1)[0].items()}
    assert 0<=slide["rooted_day"]<=slide["germinated"]<=slide["unique_F0_seed"]<=n
    assert slide["late_first_slide"]<=slide["unique_F0_seed"]<=slide["moves_from_grass"]+slide["moves_from_seed"]
    assert all(v==0 for v in slide.values())
    retain={k:int(v) for k,v in rows("GRASS10_RETAIN",1)[0].items()}
    assert retain["rooted_qualified"]==r
    assert 0<=retain["cliff_bed"]<=retain["cliff_alive"]<=r
    assert all(retain["alive"+n]+retain["dead"+n]+retain["censored"+n]==r for n in ("3","7"))
    assert retain["alive7"]<=retain["alive3"]
    curve=dict(day1=cum[1],by_day7=cum[7],by_day14=cum[14],after7=n-cum[7],after14=n-cum[14],
        peak_day=max(daily_plan),peak_3d=max(sum(daily_plan[k:k+3]) for k in range(35)),
        late_active_days=sum(v>0 for v in daily_plan[7:]),daily=daily_plan,path_cumulative=paths,
        path_after14={k:paths[-1][k]-paths[13][k] for k in ("branch","terminal","root_paid")})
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
    if arm=="control": assert habitat["rerouted"]==0
    producer={key:int(v) for key,v in rows("GRASS11_PRODUCER",1)[0].items()}
    producer_day=[{k:int(v) for k,v in r.items()} for r in rows("GRASS11_PRODUCER_DAY",37)]
    assert [p["day"] for p in producer_day]==list(range(1,38))
    for k in ("water_taken","mineral_taken","new_blades"):
        y=[d[k] for d in producer_day]
        assert y==sorted(y) and y[-1]==producer[k]
    assert 0<=producer["F0_water"]<=producer["water_taken"]
    assert 0<=producer["F0_mineral"]<=producer["mineral_taken"]
    assert producer["recipient_ids"]<=producer["water_taken"]+producer["mineral_taken"]
    assert all(route[k]=="0" for k in ("root_light_paid","batch_paid","extra_terminal","nursery_reserve","nursery_donor","old_side"))
    if arm=="control":
        assert all(producer[k]==0 for k in ("water_taken","mineral_taken","F0_water","F0_mineral","recipient_ids"))
    if arm=="water-only":
        assert producer["mineral_taken"]==producer["F0_mineral"]==0
        assert all(p["mineral_taken"]==0 for p in producer_day)
    producer["blades_after14"]=producer_day[-1]["new_blades"]-producer_day[13]["new_blades"]
    meta=(artifact_dir/"meta.txt").read_text().splitlines()
    assert meta[:3]==[os.environ["GITHUB_SHA"],arm,str(case)]
    assert len(meta)>=6 and re.fullmatch(r"[0-9a-f]{64}  crate/Cargo.lock",meta[3])
    return dict(seed=n,roots=r,curve=curve,retain=retain,slide=slide,gate_daily=gate_daily,
        gate_after14={k:gate_daily[-1][k]-gate_daily[13][k] for k in keys},
        stock={k:int(v) for k,v in stock.items()},food={k:int(v) for k,v in food.items()},gates=gate,routes=route,
        heads={k:int(v) for k,v in heads.items()},floors=floors,gaps=gaps,daily=daily,habitat=habitat,habitat_daily=habitat_daily,producer=producer,producer_day=producer_day,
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
    b,r,c=(read(a,case) for a in ("control","litter","water-only"))
    assert b.pop("anchor")==r.pop("anchor")==c.pop("anchor")
    assert (b["seed"],b["roots"])=={0:(348,74),1:(385,55),4:(336,10),5:(410,36)}[case]
    old=r["producer"]
    assert (r["seed"],r["roots"],old["water_taken"],old["mineral_taken"])=={
        0:(357,71,132,39),1:(370,74,146,39),4:(437,18,64,149),5:(483,10,55,134)}[case]
    if case in (4,5):
        assert b["food"]["mite_meals"]=={4:3568,5:3976}[case]
        assert (r["food"]["mite_meals"],r["food"]["mite_F1"],r["habitat"]["mite_founder_ticks"],old["late_exposed_leaf_samples"])=={
            4:(4941,14,624000,1529),5:(5365,25,684000,408)}[case]
    p,q=b["producer"],c["producer"]
    mixed=case in (4,5)
    livefood=not mixed or (all(c["food"][k]>=b["food"][k] for k in ("live_grass_samples","high_energy_leaf_samples","live_food_days")) and all(
        c["gaps"][k]<=b["gaps"][k] for k in ("no_live_grass","no_mite_meals")))
    mites=not mixed or (
        c["food"]["mite_F1"]>=b["food"]["mite_F1"] and all(c["habitat"][k]>=b["habitat"][k] for k in ("mite_founder_ticks","mite_f1_day")))
    report.append(dict(case=case,baseline=b,litter=r,candidate=c,
        ratios={"baseline":ratios(b),"litter":ratios(r),"candidate":ratios(c)},
        seeds_delta=c["seed"]-b["seed"],actual_root_gain=c["roots"]-b["roots"],
        late_biomass_delta=q["blades_after14"]-p["blades_after14"],
        late_exposed_leaf_delta=q["late_exposed_leaf_samples"]-p["late_exposed_leaf_samples"],
        against_both=dict(seeds=c["seed"]-r["seed"],rooted_day=c["roots"]-r["roots"],
            late_blades=q["blades_after14"]-old["blades_after14"],
            late_exposed=q["late_exposed_leaf_samples"]-old["late_exposed_leaf_samples"],
            actual_mite_bites=c["food"]["mite_meals"]-r["food"]["mite_meals"],
            mite_F1=c["food"]["mite_F1"]-r["food"]["mite_F1"]),
        uptake=q["water_taken"]>0,target=c["seed"]>=1000,livefood=livefood,mites=mites,access=not mixed or exposure_access(c,b)))
print(json.dumps(report,indent=2))
def evidence(panel):
    return panel["uptake"] and panel["late_biomass_delta"]>0 and panel["late_exposed_leaf_delta"]>0
if not all(x["seeds_delta"]>=0 and x["actual_root_gain"]>=0 and x["livefood"] and
           x["mites"] and x["access"] and x["late_exposed_leaf_delta"]>=0 for x in report):
    print("RECEIPT_CLASS=VALID_WATER_ONLY_FOOD_PRODUCER_OR_UNCHANGED_WEB_REGRESSION")
    sys.exit(3)
if not any(evidence(x) for x in report if x["case"] in (0,1)) or not any(evidence(x) for x in report if x["case"] in (4,5)):
    print("RECEIPT_CLASS=VALID_NO_CROSS_HABITAT_WATER_ONLY_LATE_RENEWAL")
    sys.exit(4)
if all(x["target"] for x in report):
    print("RECEIPT_CLASS=NATIVE_WATER_ONLY_LATE_RENEWAL_AND_1000_SEEDS_NOT_RELEASE")
else:
    print("RECEIPT_CLASS=VALID_INDEPENDENT_WATER_ONLY_RENEWAL_BELOW_1000_NOT_RELEASE")
    sys.exit(2)
