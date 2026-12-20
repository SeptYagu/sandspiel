"""Interpret complete matched receipts, fail closed, no game execution."""
import hashlib, json, os, re, sys
from fractions import Fraction
from statistics import median
from pathlib import Path
STRATA=("early_unstocked_meadow","early_mixed_edge","late_unstocked_meadow","late_mixed_edge")
WINDOWS={"early":(1,14),"late":(15,37),"final_week":(31,37)}
def initial_rng(case):
    return int.from_bytes(hashlib.sha256(f"sand-grass-r16-basal-v1:case:{case:02}".encode()).digest()[:4],"big")

def read(root,arm,case):
    lane=root/f"grass16-{arm}-{case//4}"
    artifact_dir=lane/str(case)
    raw=(artifact_dir/"full.log").read_bytes()
    text=raw.decode()
    lane_meta=(lane/"lane.txt").read_text().splitlines()
    assert lane_meta[:3]==[os.environ["GITHUB_SHA"],arm,str(case//4)] and len(lane_meta)==6
    if arm=="basal":
        assert re.search(r"^test result: ok\. 3 passed; 0 failed;",(lane/"basal.log").read_text(),re.M)

    def rows(tag,n):
        r=[dict(x.split("=",1) for x in s.split()[1:] if "=" in x) for s in text.splitlines() if s.startswith(tag+" ")]
        assert len(r)==n and all(x.pop("case")==str(case) for x in r),(arm,case,tag,len(r))
        return r
    assert re.search(r"^test result: ok\. 1 passed; 0 failed;",text,re.M)
    cfg=rows("GRASS13_CONFIG",1)[0]
    mixed=case//4%2==1
    assert cfg==dict(initial_rng=str(initial_rng(case)),start_day=str(10 if case>=8 else 0),mixed=str(int(mixed)))
    parent=rows("GRASS10_PARENT",100); ids=sorted({int(x["id"]) for x in parent});assert len(ids)==100
    founder_day=rows("GRASS10_DAY",37)
    day=rows("GRASS10_FOOD_DAY",37)
    assert [int(x["day"]) for x in founder_day]==[int(x["day"]) for x in day]==list(range(1,38))
    done,route,gate,food,stock=[rows("GRASS10_"+tag,1)[0] for tag in ("DONE","PATH","GATE","FOOD","STOCK")]
    n=int(done["seeds"]);r=int(done["sampled_rooted_day"])
    assert done["founders"]=="100" and stock["F0_censored"]=="0"
    assert done["rng"]==cfg["initial_rng"] and done["pass"]==str(n>=1000).lower()
    assert sum(int(x["seeds"]) for x in parent)==sum(map(int,route.values()))==n
    assert r<=int(done["F1_plants"])<=n
    cum=[0]+[int(x["F0_seeds"]) for x in founder_day]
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
    assert int(food["mite_founders"])==(10 if mixed else 0)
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
    assert all(producer[k]==0 for k in ("water_taken","mineral_taken","F0_water","F0_mineral","recipient_ids"))
    assert all(p["water_taken"]==p["mineral_taken"]==0 for p in producer_day)
    producer["blades_after14"]=producer_day[-1]["new_blades"]-producer_day[13]["new_blades"]
    meta=(artifact_dir/"meta.txt").read_text().splitlines()
    assert meta[:3]==[os.environ["GITHUB_SHA"],arm,str(case)]
    assert len(meta)==7 and re.fullmatch(r"[0-9a-f]{64}  crate/Cargo.lock",meta[3])
    assert meta[3:6]==lane_meta[3:6]
    assert meta[6]==hashlib.sha256(raw).hexdigest()+"  full.log"
    sampling=[{k:int(v) for k,v in z.items()} for z in rows("GRASS13_DAY",37)]
    assert [d["day"] for d in sampling]==list(range(1,38))
    assert sum(int(d["living_mites"]) for d in day)<=habitat["mite_samples"]
    for i,d in enumerate(sampling):
        assert 0<=d["quarters_with_leaf"]<=4 and 0<=d["quarters_with_mite"]<=4
        assert d["rooted_leaf_quarters"]>=producer_day[i]["exposed_rooted_leaf"]
        assert d["mite_quarters"]>=daily[i]["living_mites"]
        assert (d["quarters_with_leaf"]==0)==(d["rooted_leaf_quarters"]==0)
        assert (d["quarters_with_mite"]==0)==(d["mite_quarters"]==0)
        assert 0<=d["rooted_leaf_mite_quarters"]<=d["rooted_leaf_quarters"]
        if d["mite_quarters"]==0: assert d["rooted_leaf_mite_quarters"]==0
        d["bites"]=daily[i]["meals_today"]
    assert sum(d["mite_quarters"] for d in sampling)==habitat["mite_samples"]
    assert sum(d["rooted_leaf_quarters"] for d in sampling[14:])==producer["late_exposed_leaf_samples"]
    basal={k:int(v) for k,v in rows("GRASS16_BASAL",1)[0].items()}
    basal_day=[{k:int(v) for k,v in a.items()} for a in rows("GRASS16_DAY",37)]
    assert [d["day"] for d in basal_day]==list(range(1,38))
    for k in ("offers","first","second","F1_orderly_root7"):
        ys=[d[k] for d in basal_day]
        assert ys==sorted(ys) and ys[-1]==basal[k]
    assert basal["F1_orderly_root7"]<=min(r,basal["F1_early_contact"])<=int(done["F1_plants"])
    assert 0<=basal["F1_pre_root1_detached"]<=basal["F1_detached"]<=int(done["F1_plants"])
    assert 0<=basal["F1_receiver_root7"]<=basal["F1_receiver_root1"]<=min(basal["F1_receivers"],r)
    assert basal["F1_receiver_root7"]<=basal["F1_orderly_root7"]
    assert 0<=basal["F1_receivers"]<=min(basal["actual_owners"],int(done["F1_plants"]))
    assert 0<=basal["actual_owners"]<=basal["first"]+basal["second"]
    for q in basal_day:
        assert 0<=q["first"]+q["second"]<=q["offers"]
        assert 0<=q["bare_moist_soil"]<=q["moist_soil"]
        if arm=="control": assert q["first"]==q["second"]==0
        if arm=="basal": assert q["first"]+q["second"]==q["offers"]
    return dict(seed=n,roots=r,config=cfg,sampling=sampling,basal=basal,basal_day=basal_day,curve=curve,retain=retain,slide=slide,gate_daily=gate_daily,
        gate_after14={k:gate_daily[-1][k]-gate_daily[13][k] for k in keys},
        stock={k:int(v) for k,v in stock.items()},food={k:int(v) for k,v in food.items()},gates=gate,routes=route,
        heads={k:int(v) for k,v in heads.items()},floors=floors,gaps=gaps,daily=daily,habitat=habitat,habitat_daily=habitat_daily,producer=producer,producer_day=producer_day,
        anchor=[ids,meta[3:6],*[done[k] for k in ("rng","water","mineral")]])

def subset(x,start,end):
    return x["sampling"][start-1:end]

def ratio(n,d):
    return n/d if d else None

def longest(flags):
    best=streak=0
    for f in flags:
        streak=streak+1 if f else 0
        best=max(best,streak)
    return best

def window_metrics(x,start,end):
    s=subset(x,start,end)
    total={k:sum(z[k] for z in s) for k in (
        "rooted_leaf_quarters","mite_quarters","quarters_with_leaf","quarters_with_mite","rooted_leaf_mite_quarters","bites")}
    days=end-start+1
    counts=x["producer_day"]
    new_tissue=counts[end-1]["new_blades"]-(counts[start-2]["new_blades"] if start>1 else 0)
    return dict(**total, days=days, foliage_per_calendar_quarter=ratio(total["rooted_leaf_quarters"],4*days),
        bites_per_calendar_day=ratio(total["bites"],days),
        bites_per_observed_mite_quarter=ratio(total["bites"],total["mite_quarters"]),
        leaf_per_quarter_when_mites_present=ratio(total["rooted_leaf_mite_quarters"],total["quarters_with_mite"]),
        no_leaf_days=longest(d["quarters_with_leaf"]==0 for d in s),
        no_bites_days_with_sampled_mites=longest(d["quarters_with_mite"]>0 and d["bites"]==0 for d in s),
        mite_active_days=sum(d["quarters_with_mite"]>0 for d in s),
        new_grass_tissue=new_tissue)

def fractional_delta(candidate,baseline):
    return Fraction(candidate-baseline,baseline) if baseline else None

def comparison_window(b,c,start,end):
    u,v=subset(b,start,end),subset(c,start,end)
    shared_days=[(a,z) for a,z in zip(u,v) if a["mite_quarters"] and z["mite_quarters"]]
    # Same calendar days in both arms, but exposure differs; a noisy ratio alone is not a gate.
    n0=sum(a["mite_quarters"] for a,z in shared_days); n1=sum(z["mite_quarters"] for a,z in shared_days)
    b0=sum(a["bites"] for a,z in shared_days); b1=sum(z["bites"] for a,z in shared_days)
    return dict(common_active_days=[a["day"] for a,z in shared_days],
        active_only_control=[a["day"] for a,z in zip(u,v) if a["mite_quarters"] and not z["mite_quarters"]],
        active_only_basal=[z["day"] for a,z in zip(u,v) if z["mite_quarters"] and not a["mite_quarters"]],
        control_numerator=b0,control_denominator=n0,basal_numerator=b1,basal_denominator=n1,
        control_bites_per_observed_mite_quarter=ratio(b0,n0),basal_bites_per_observed_mite_quarter=ratio(b1,n1),
        control_no_bites_days_on_paired_calendar=longest((a["mite_quarters"] or z["mite_quarters"]) and a["bites"]==0 for a,z in zip(u,v)),
        basal_no_bites_days_on_paired_calendar=longest((a["mite_quarters"] or z["mite_quarters"]) and z["bites"]==0 for a,z in zip(u,v)))

def material_loss(c,b,absolute,percent):
    return b-c>absolute and (b-c)*100>percent*b

def material_gain(c,b,absolute,percent):
    return c-b>=absolute and (c-b)*100>=percent*b

def evaluate(b,c,case):
    wb={label:window_metrics(b,*days) for label,days in WINDOWS.items()}
    wc={label:window_metrics(c,*days) for label,days in WINDOWS.items()}
    cross={label:comparison_window(b,c,*days) for label,days in WINDOWS.items()}
    b_l,c_l=wb["late"],wc["late"]
    l=cross["late"]
    mixed=case//4%2==1
    b0,b1,n0,n1=[l[k] for k in ("control_numerator","basal_numerator","control_denominator","basal_denominator")]
    worse_rate=(len(l["common_active_days"])>=4 and b0>=20 and n0*n1>0 and 100*b1*n0<85*b0*n1)
    risks=[]
    # F0 counts, durable F1 cohorts and fixed calendar producer food do not use animal abundance as denominator.
    for name,x,y,absolute,percent in [
        ("F0_true_seed_yield",c["seed"],b["seed"],10,10),
        ("F1_independent_day_rooting",c["roots"],b["roots"],2,20),
        ("F1_qualified_still_alive_at_day37",c["food"]["F1_rooted_still_alive"],b["food"]["F1_rooted_still_alive"],2,20),
        ("F1_seven_sampled_days_rooted",c["basal"]["F1_orderly_root7"],b["basal"]["F1_orderly_root7"],2,20),
        ("late_exposed_rooted_grass",c_l["rooted_leaf_quarters"],b_l["rooted_leaf_quarters"],12,15)
    ]:
        if material_loss(x,y,absolute,percent): risks.append(name)
    if c_l["no_leaf_days"]>b_l["no_leaf_days"]+2: risks.append("late_calendar_forage_gap")
    if mixed:
        for name,x,y,absolute,percent in [
            ("original_mite_founder_life_ticks",c["habitat"]["mite_founder_ticks"],b["habitat"]["mite_founder_ticks"],0,10),
            ("true_mite_F1_births",c["food"]["mite_F1"],b["food"]["mite_F1"],2,20),
            ("true_mite_F1_alive_for_a_day",c["habitat"]["mite_f1_day"],b["habitat"]["mite_f1_day"],2,20)
        ]:
            if material_loss(x,y,absolute,percent): risks.append(name)
        # Counter of actual all-mite feeds, not a grass-only or founder-only count.
        # Require corroboration by matched-calendar opportunity rate or observed coverage/gap, not one noisy proxy.
        if material_loss(c_l["bites"],b_l["bites"],12,15) and (
            worse_rate or material_loss(c_l["quarters_with_mite"],b_l["quarters_with_mite"],8,20)
            or l["basal_no_bites_days_on_paired_calendar"]>l["control_no_bites_days_on_paired_calendar"]+2
        ):
            risks.append("late_real_mite_bites_with_access_loss")
    renewal=(
        c["basal"]["F1_receiver_root7"]>0
        and material_gain(c["basal"]["F1_orderly_root7"],b["basal"]["F1_orderly_root7"],2,10)
        and (material_gain(c_l["rooted_leaf_quarters"],b_l["rooted_leaf_quarters"],12,10)
             or material_gain(c["food"]["F1_rooted_still_alive"],b["food"]["F1_rooted_still_alive"],2,10)))
    soil_windows={}
    for label,(lo,hi) in WINDOWS.items():
        soil_windows[label]={
            k:{m:sum(q[m] for q in z["basal_day"][lo-1:hi]) for m in ("moist_soil","bare_moist_soil")}
            for k,z in (("control",b),("basal",c))}
    return dict(case=case,stratum=STRATA[case//4],min_material_retention_7={
            "control_observed":b["retain"]["alive7"]+b["retain"]["dead7"],
            "candidate_observed":c["retain"]["alive7"]+c["retain"]["dead7"]},
        windows={"control":wb,"basal":wc,"paired_calendar":cross},
        actual_placement=c["basal"]["first"]+c["basal"]["second"],
        actual_F1_seven_day_owners=c["basal"]["F1_receiver_root7"],soil_windows=soil_windows,
        material_risks=risks,credible_basal_successor_renewal=renewal,seed_final_target=c["seed"]>=1000,
        control=b,basal=c)

def consistency(g):
    specs={
        "late_exposed_rooted_grass":lambda r:(r["windows"]["basal"]["late"]["rooted_leaf_quarters"],r["windows"]["control"]["late"]["rooted_leaf_quarters"]),
        "F1_independent_day_rooting":lambda r:(r["basal"]["roots"],r["control"]["roots"]),
        "true_F0_seeds":lambda r:(r["basal"]["seed"],r["control"]["seed"]),
        "F1_seven_sampled_days_rooted":lambda r:(r["basal"]["basal"]["F1_orderly_root7"],r["control"]["basal"]["F1_orderly_root7"])}
    if g[0]["case"]//4%2==1:
        for name,key,table in (("true_mite_F1_births","mite_F1","food"),("true_mite_F1_alive_for_a_day","mite_f1_day","habitat"),
                               ("original_mite_founder_life_ticks","mite_founder_ticks","habitat")):
            specs[name]=(lambda r,k=key,t=table:(r["basal"][t][k],r["control"][t][k]))
    out={}
    for name,calc in specs.items():
        values=[calc(r) for r in g]
        ds=[fractional_delta(c,b) for c,b in values]
        r=[x for x in ds if x is not None]
        n=sum(c<b for c,b in values)
        med=median(r) if r else None
        out[name]=dict(wins=sum(c>b for c,b in values),ties=sum(c==b for c,b in values),losses=n,
            median_fractional_delta=float(med) if med is not None else None,
            consistent_material_decline=n>=3 and med is not None and med<=Fraction(-1,10))
    return out

def main(root,result):
    new={initial_rng(i) for i in range(16)}
    prev={int.from_bytes(hashlib.sha256(f"sand-grass-{label}-v1:case:{i:02}".encode()).digest()[:4],"big")
          for label in ("r12-holdout","r14-crown","r15-organic") for i in range(16)}
    assert len(new)==16 and not new.intersection(prev|{0,16,73,191})
    groups=[];cases=[]
    for s,name in enumerate(STRATA):
        g=[]
        for case in range(s*4,s*4+4):
            a,b=read(root,"control",case),read(root,"basal",case)
            assert a.pop("anchor")==b.pop("anchor")
            g.append(evaluate(a,b,case))
        rep=consistency(g)
        no_material_safety_concern=(not any(r["material_risks"] for r in g)
            and not any(x["consistent_material_decline"] for x in rep.values()))
        credible=sum(r["credible_basal_successor_renewal"] for r in g)
        groups.append(dict(stratum=name,case_ids=[r["case"] for r in g],material_case_risks={r["case"]:r["material_risks"] for r in g if r["material_risks"]},
            consistency=rep,credible_late_renewal_cases=credible,no_material_safety_concern=no_material_safety_concern,
            qualifying_scope_signal=no_material_safety_concern and credible>=3))
        cases.extend(g)
    if all(r["qualifying_scope_signal"] for r in groups):
        label=("NATIVE_BROAD_BASAL_RENEWAL_AND_1000_PER_GRASS_COHORT_NOT_RELEASE" if
              all(r["seed_final_target"] for r in cases) else "NATIVE_BROAD_BASAL_RENEWAL_BELOW_1000_NOT_RELEASE")
    elif any(r["qualifying_scope_signal"] for r in groups):
        label="NATIVE_SCOPE_SPECIFIC_BASAL_RENEWAL_ONLY_NO_DEFAULT_RELEASE"
    elif any(not r["no_material_safety_concern"] for r in groups):
        label="VALID_BASAL_MATERIAL_PRODUCER_OR_UNCHANGED_WEB_REGRESSION"
    else:
        label="VALID_BASAL_NO_REPLICATED_SUCCESSOR_RENEWAL"
    result.write_text(json.dumps(dict(result=label,groups=groups,cases=cases),indent=2)+"\n")
    for r in cases:
        a,b=r["control"],r["basal"]
        wb=r["windows"]["control"];wc=r["windows"]["basal"]; acc=r["windows"]["paired_calendar"]["late"]
        print(f'{r["case"]:02} {r["stratum"]} F0 seeds {a["seed"]}->{b["seed"]} roots {a["roots"]}->{b["roots"]} '
              f'still-alive roots {a["food"]["F1_rooted_still_alive"]}->{b["food"]["F1_rooted_still_alive"]} '
              f'first/second own foot {b["basal"]["first"]}/{b["basal"]["second"]}, true direct F1 rooted7 {a["basal"]["F1_orderly_root7"]}->{b["basal"]["F1_orderly_root7"]}, '
              f'actual rooted7 F1 with new footing {r["actual_F1_seven_day_owners"]}, late exposed {wb["late"]["rooted_leaf_quarters"]}->{wc["late"]["rooted_leaf_quarters"]} '
              f'early/late/final-week bites {tuple(wb[z]["bites"] for z in WINDOWS)}->{tuple(wc[z]["bites"] for z in WINDOWS)} '
              f'late paired bites/exposure {acc["control_numerator"]}/{acc["control_denominator"]}->{acc["basal_numerator"]}/{acc["basal_denominator"]} '
              f'original mites ticks {a["habitat"]["mite_founder_ticks"]}->{b["habitat"]["mite_founder_ticks"]} '
              f'actual mite F1 {a["food"]["mite_F1"]}->{b["food"]["mite_F1"]} material risks {r["material_risks"]}')
    for r in groups:
        print(f'{r["stratum"]}: {r["credible_late_renewal_cases"]}/4 credible renewal, safety={r["no_material_safety_concern"]}, scope={r["qualifying_scope_signal"]}')
    print("RECEIPT_CLASS="+label)
    # Valid negative or narrow evidence is distinguishable from an incomplete run, never rollout permission.
    if label.startswith("VALID_"): return 3
    if label=="NATIVE_SCOPE_SPECIFIC_BASAL_RENEWAL_ONLY_NO_DEFAULT_RELEASE": return 2
    return 0

if __name__=="__main__":
    try:
        sys.exit(main(Path(sys.argv[1]),Path(sys.argv[2])))
    except (AssertionError,KeyError,ValueError,IndexError,FileNotFoundError) as error:
        print("RECEIPT_CLASS=INVALID_OR_INCOMPLETE_HELD_OUT_EVIDENCE",repr(error))
        raise
