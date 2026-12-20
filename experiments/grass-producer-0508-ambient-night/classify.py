"""Matched native evidence. Separate real release and exact REPRO-10 gates."""
from hashlib import sha256
from pathlib import Path
import json,os,re,sys
D=9600
SHA=os.environ["GITHUB_SHA"]
PANEL=json.loads(Path(__file__).with_name("night-panel.json").read_bytes())
PREFIX=("GRASS10_","GRASS11_","GRASS13_","GRASS17_","GRASS18_FOUNDER ","GRASS18_STATE ")
PERIODS=((22,28),(29,35))
def fields(x):return dict(re.findall(r"(\w+)=(\S+)",x))
def rows(l,k):return [fields(x) for x in l if x.startswith(k+" ")]
def jrows(l,k):return [json.loads(x[len(k)+1:]) for x in l if x.startswith(k+" ")]
def one(v):assert len(v)==1;return v[0]
def column(v,k):return [int(x[k]) for x in v]
def sun(tick):
    p=tick%D;m=min(p,D-p)
    full=(1600,2400,1600,800)[((tick+D//2)//D//10)%4]
    return 100 if m<=full else 0 if m>=full+800 else ((full+800-m)*100)//800

def read(raw,arm,g,case):
    base=raw/f"grass20-{arm}-{g}"/str(case)
    a=(base/"meta.txt").read_text().splitlines()
    b=(base/"full.log").read_bytes();txt=b.decode();l=txt.splitlines()
    assert len(a)==7 and a[:3]==[SHA,arm,str(case)] and a[-1]==sha256(b).hexdigest()+"  full.log"
    assert re.fullmatch(r"[0-9a-f]{64}  crate/Cargo.lock",a[3])
    result=one(re.findall(r"^test result: ok\. 1 passed; 0 failed; .*finished in (\d+\.\d+)s",txt,re.M))
    config=one(rows(l,"GRASS13_CONFIG"));start=int(config["start_day"]);mixed=int(config["mixed"])
    assert int(config["case"])==case and start==(10 if g>=2 else 0) and mixed==g%2
    if case>=16:assert int(config["initial_rng"])==PANEL["fresh_rng"][case-16]
    state=one([x for x in l if x.startswith("GRASS18_STATE ")])
    semantic=sha256(''.join(x+'\n' for x in l if x.startswith(PREFIX)).encode()).hexdigest()
    if arm=="v267" and case<16:
        reference=PANEL["world"][str(case)]
        assert (state,semantic)==(reference["state"],reference["semantic"]),("stock changed",case)
    end=one(rows(l,"GRASS10_DONE"));assert int(end["founders"])==100
    phys=rows(l,"GRASS18_FOUNDER")
    assert column(phys,"slot")==list(range(100)) and len(set(column(phys,"actual")))==100
    founder_state=re.findall(r"^GRASS10_PARENT case=\d+ id=(\d+) seeds=(\d+) finish=Some\(\((\d+), (\w+)\)\)$",txt,re.M)
    ids=set(column(phys,"actual"));assert [int(z[0]) for z in founder_state]==column(phys,"actual")
    assert sum(int(z[1]) for z in founder_state)==int(end["seeds"])
    life=sum(int(z[2])-D*start for z in founder_state)
    alive35=sum(int(z[2])>D*(start+35) for z in founder_state)
    assert all(D*start<=int(p[2])<=D*(start+37) for p in founder_state)
    paths=one(rows(l,"GRASS10_PATH"))
    assert sum(int(v) for k,v in paths.items() if k!="case")==int(end["seeds"])
    growth=rows(l,"GRASS17_FATE")
    assert column(growth,"route")==[0,1,2,3] and sum(column(growth,"born"))==int(end["F1_plants"])
    assert sum(column(growth,"root1"))==int(end["sampled_rooted_day"])
    root7=sum(column(growth,"root7"));food_last=one(rows(l,"GRASS10_FOOD"));hab=one(rows(l,"GRASS10_HABITAT"))
    grass=rows(l,"GRASS13_DAY");food=rows(l,"GRASS10_FOOD_DAY");fungi=rows(l,"GRASS20_DAY")
    assert all(column(a,"day")==list(range(1,38)) for a in (grass,food,fungi))
    meals=column(food,"mite_meals");assert meals==sorted(meals)
    assert int(food_last["mite_meals"])==meals[-1]
    fungal_birth=column(fungi,"true_fungal_births");assert fungal_birth==sorted(fungal_birth)
    weeks=[]
    for lo,hi in PERIODS:
        x=grass[lo-1:hi];f=fungi[lo-1:hi]
        q=sum(column(x,"quarters_with_leaf"));fungal_q=sum(column(f,"fungal_presence_quarters"))
        assert 0<=q<=28 and 0<=fungal_q<=28
        weeks.append(dict(edible=sum(column(x,"rooted_leaf_quarters")),forage_quarters=q,
           actual_mite_meals=meals[hi-1]-meals[lo-2],fungal_presence=fungal_q))
    rest=one(jrows(l,"GRASS20_REST"));p=jrows(l,"GRASS20_PAID_WAKE")
    counts=[len({z["id"] for z in p if z["generation"]==g}) for g in (0,1)]
    assert counts==rest["paid_wake_after_actual_last_part_zero_risk"]
    for i in range(2):
        assert 0<=counts[i]<=rest["rooted_same_owner_photo"][i]<=rest["touched"][i]
    assert 0<=sum(counts)<=rest["immediate_cell_zeroes_skipped"]<=rest["actual_debits_saved"]
    for w in p:
        a0=w["night_zero_tick"];b0=w["wake_tick"]
        assert sun(a0)==0 and a0%8==0 and a0//8%80==40 and sun(b0)>=35
        assert 0<b0-a0<=D and w["same_owner_living_then"] and w["generation"] in (0,1)
        assert (w["id"] in ids)==(w["generation"]==0)
    if arm=="v267":
        assert not p and rest["actual_debits_saved"]==0 and not any(rest["touched"])
    return dict(state=state,semantic=semantic,runtime_seconds=float(result),config=config,
        founders_lived_ticks=life,founders_still_day35=alive35,
        W=int(end["water"]),N=int(end["mineral"]),F0_seeds=int(end["seeds"]),true_F1_plants=int(end["F1_plants"]),
        rooted_F1_day7=root7,terminal_rooted=int(food_last["F1_rooted_still_alive"]),
        mite_initial=int(food_last["mite_founders"]),mite_F1=int(food_last["mite_F1"]),mite_F1_day=int(hab["mite_f1_day"]),
        mite_founder_ticks=int(hab["mite_founder_ticks"]),fungal_F1=fungal_birth[-1],
        weeks=weeks,rest=rest,paid_wakes=p),a[3:6]

def decide(old,new):
    a,b=old["weeks"],new["weeks"];v=list(zip(a,b));risks=[]
    if all(y["edible"]<x["edible"] for x,y in v):
        risks.append("both_late_weeks_less_actual_exposed_rooted_foliage")
    if any(y["forage_quarters"]+4<=x["forage_quarters"] and y["edible"]<x["edible"] for x,y in v):
        risks.append("at_least_one_exposed_day_equivalent_lost")
    if new["rooted_F1_day7"]<old["rooted_F1_day7"] and new["terminal_rooted"]<old["terminal_rooted"]:
        risks.append("independent_living_successors_regress_at_both_horizons")
    if new["F0_seeds"]<old["F0_seeds"] and new["true_F1_plants"]<old["true_F1_plants"]:
        risks.append("true_direct_seed_and_plant_successor_regression")
    if all(y["actual_mite_meals"]<x["actual_mite_meals"] for x,y in v) and any(
        new[k]<old[k] for k in ("mite_F1","mite_F1_day","mite_founder_ticks")):
        risks.append("actual_late_feeding_and_mite_demography_regression")
    if all(x["fungal_presence"]>0 and y["fungal_presence"]==0 for x,y in v):
        risks.append("lost_both_late_weeks_living_fungus")
    persistent=all(y["edible"]>=x["edible"] and y["forage_quarters"]>=x["forage_quarters"] for x,y in v) and any(
        y["edible"]>x["edible"] for x,y in v)
    better=(new["founders_lived_ticks"]>old["founders_lived_ticks"] and
       new["rooted_F1_day7"]>=old["rooted_F1_day7"] and persistent and
       new["rest"]["paid_wake_after_actual_last_part_zero_risk"][0]>0 and not risks)
    return dict(qualifying=bool(better),persistent_forage_signal=persistent,risks=risks,
           final_REPRO_10_achieved=new["F0_seeds"]>=1000)

def main():
    raw,result=map(Path,sys.argv[1:])
    cases=[];groups=[];lock=None
    for g in range(4):
        for arm in ("v267","night"):
            p=raw/f"grass20-{arm}-{g}";m=(p/"lane.txt").read_text().splitlines()
            assert len(m)==6 and m[:3]==[SHA,arm,str(g)]
            if lock is None:lock=m[3:]
            assert lock==m[3:]
            if arm=="night":assert re.search(r"^test result: ok\. 2 passed; 0 failed;",(p/"micro.log").read_text(),re.M)
        paired=[]
        for i in [*range(g*4,g*4+4),16+2*g,17+2*g]:
            a,ka=read(raw,"v267",g,i);b,kb=read(raw,"night",g,i)
            assert ka==kb==lock and a["config"]==b["config"]
            assert (a["W"],a["N"],a["mite_initial"])==(b["W"],b["N"],b["mite_initial"])
            d=decide(a,b)
            row=dict(case=i,stratum=g,control=a,candidate=b,**d);cases.append(row);paired.append(row)
            print(i,"F0 seeds",a["F0_seeds"],b["F0_seeds"],"root7",a["rooted_F1_day7"],b["rooted_F1_day7"],
                  "lived founder ticks",a["founders_lived_ticks"],b["founders_lived_ticks"],
                  "paid night beneficiaries",b["rest"]["paid_wake_after_actual_last_part_zero_risk"],
                  "late forage/mite/fungi",a["weeks"],b["weeks"],d["risks"])
        good=[row["case"] for row in paired if row["qualifying"]]
        bad={row["case"]:row["risks"] for row in paired if row["risks"]}
        groups.append(dict(stratum=g,qualifying_cases=good,material_regression=bad,
            scope_signal=len(good)>=2 and any(i>=16 for i in good) and not bad))
    assert len(cases)==24 and len({row["case"] for row in cases})==24
    broad=all(groups[g]["scope_signal"] for g in (1,3)) and any(groups[g]["scope_signal"] for g in (0,2))
    any_bad=any(row["risks"] for row in cases)
    label=("NATIVE_MATCHED_SAFE_INCREMENT_ONLY_NOT_RELEASE" if broad and not any_bad else
           "VALID_NIGHT_GRASS_OR_WEB_REGRESSION" if any_bad else "VALID_NIGHT_BENEFIT_INSUFFICIENT_OR_UNREPLICATED")
    result.write_text(json.dumps(dict(label=label,climate="true sky zero",groups=groups,cases=cases),indent=2)+"\n")
    print("RECEIPT_CLASS="+label)
    return 0 if label.startswith("NATIVE_") else 3

if __name__=="__main__":sys.exit(main())
