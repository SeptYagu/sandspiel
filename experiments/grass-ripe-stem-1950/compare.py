"""One native paired grass energy-salvage evidence screen, never a release."""
import json,os,sys
from hashlib import sha256
from pathlib import Path
P="5e62d7b3daf299836c3140e0040eff2e1e09ad19"; SHA=os.environ["GITHUB_SHA"]
D=9600; ARMS=("stock","salvage"); F0=(0,1,4,5,20,21); FRESH_F0={20,21}
M=[f"m{n}-{code}" for n in (300,450) for code in ("h1","n2","n3","n4")]
CASES=[f"f0-{k}" for k in F0]+M; H=Path(__file__).parent
FROZEN_M=json.loads((H/"archived-r32b.json").read_text())["rows"]
FROZEN_F0=json.loads((H/"archived-f0.json").read_text())["rows"]
def digest(o):return sha256(json.dumps(o,sort_keys=True,separators=(",",":")).encode()).hexdigest()
def read_log(path,key,n):
    v=[json.loads(x[len(key)+1:]) for x in path.read_text().splitlines() if x.startswith(key+" ")]
    assert len(v)==n,(path,key,len(v),n)
    return v
def mode_data(root,case,arm):
    d=root/f"stem-{case}-{arm}"; p=d/"run.log"
    meta=(d/"meta.txt").read_text().splitlines()
    assert meta[:4]==[SHA,P,case,arm] and len(meta)==8
    assert "test result: ok. 1 passed; 0 failed;" in p.read_text()
    assert read_log(p,"STEM_ARM",1)==[arm]
    f=case.startswith("f0-"); k=int(case[3:]) if f else None
    n=301 if f else int(case[1:4]); suffix=case[5:]
    start=(dict.fromkeys((5,20),10).get(k,20 if k==21 else 0) if f else {"n3":20,"n4":10}.get(suffix,0))*D
    days=37 if f else 35
    head,=read_log(p,"GRF_START",1)
    assert (head["label"],head["mode"],head["start"],head["days"],head["end"])==(case,"on",start,days,start+days*D)
    original,=read_log(p,"STEM_INPUT",1)
    assert len(original)==4 and original[2:]==[head["water"],head["mineral"]]
    daily=read_log(p,"GRF_DAY",days if f else days+1)
    ledger=read_log(p,"GRF_LEDGER",days+1); status=read_log(p,"STEM_DAILY",days+1)
    assert [x["day"] for x in ledger]==[x["day"] for x in status]==list(range(days+1))
    assert all((l["tick"],l["water"],l["mineral"])==(start+l["day"]*D,head["water"],head["mineral"]) for l in ledger)
    assert all(x["tick"]==start+x["day"]*D for x in status)
    assert all(x["bites"]<=y["bites"] and x["stem_credited_events"]<=y["stem_credited_events"] for x,y in zip(status,status[1:]))
    expected,=read_log(p,"GRF_EXPECTED",1); nf,=read_log(p,"GRF_FATE_COUNT",1)
    family=read_log(p,"GRF_FATE",nf)
    assert expected==[sum(w["generation"]==i for w in family) for i in (1,2)]
    assert len({x["seed"] for x in family})==len(family)
    children={x["child"]["owner"]:x for x in family if x["child"]}
    assert len(children)==sum(x["child"] is not None for x in family)
    hist,=read_log(p,"STEM_TOTAL",1); events=read_log(p,"STEM_HEAD",hist["events"])
    assert hist["paid"]==status[-1]["stem_credited_events"]==sum(e["credit"]>0 for e in events)
    assert len({e["seed"] for e in events})==len(events)
    assert len({(e["at"],e["tick"]) for e in events})==len(events)
    for e in events:
        assert start<=e["donor_birth"]<=e["tick"]<=head["end"]
        seed=e["seed_image"]; energy=e["available"]; c=e["credit"]
        assert len(seed)==4 and seed[0]==19 and seed[1]==min(energy,30) and 12<=energy<=100
        assert seed[2]&15<=6 and seed[2]>>4<=14 and e["donor_marker"]>0 and e["seed"]!=e["donor"]
        assert 0<=c<=e["eligible"]<=energy-seed[1]
        assert e["unrecovered"]+c+seed[1]==energy
        assert c==(e["eligible"] if arm=="salvage" else 0)
        x=e["target"]
        if x is None:
            assert e["eligible"]==0
        else:
            assert x["at"]==e["at"]+1 and 1<=x["bed"]-x["at"]<=8 and x["birth"]==e["donor_marker"]
            assert len(x["prior"])==len(x["after"])==4 and x["prior"][0]==11
            assert x["after"]==[x["prior"][0],x["prior"][1]+c,*x["prior"][2:]]
            assert e["eligible"]==min(energy-seed[1],max(0,100-x["prior"][1]))
            assert not x["real_owner_chain"] or x["owner"]==e["donor"]
    whole=[e for e in events if e["credit"]>0]
    own=[e for e in whole if e["target"]["real_owner_chain"]]
    assert hist["cross_receiving_owners"]==len({e["target"]["owner"] for e in whole if not e["target"]["real_owner_chain"]})
    assert hist["distinct_same_chain_recipients"]==len({e["donor"] for e in own})
    assert 0<=hist["retained_same_owner_1d"]<=hist["distinct_same_chain_recipients"]
    assert all(len(x["meal_types"])==6 and x["bites"]==sum(x["meal_types"]) for x in status)
    assert all(all(x<=y for x,y in zip(a["meal_types"],b["meal_types"])) for a,b in zip(status,status[1:]))
    state=(d/"engine.state").read_text().split()[0]
    if f:
        assert head["initial_seeds"]==0 and expected[0]==daily[-1]["F0_seeds"]
        life,=read_log(p,"STEM_F0_LIFE",1)
        assert len(life)==100 and daily[-1]["live_founders"]==0
        founder_ticks=sum(x[0] for x in life)
        setup=None
        if arm=="stock" and case in FROZEN_F0:
            snap=FROZEN_F0[case]
            assert (digest(daily),digest(family),state,expected[0])==(snap["days"],snap["fates"],snap["state"],snap["direct"]),(case,"frozen R33b parity")
    else:
        founder_ticks=None
        setup,=read_log(d/"setup.log","GRF_MAP_SETUP",1)
        seed=(f"grass-support-opening-stock-20261220-{n}-n2" if suffix=="n2" else
            f"seedwater-20261220-{n}-{suffix}" if suffix in ("n3","n4") else "world02-closed-shelves-holdout-01")
        habitat="wetland" if suffix in ("n2","n4") else "grassland"
        assert (setup["size"],setup["seed"],setup["habitat"],setup["startDay"])==(n,seed,habitat,start//D)
        assert (head["initial_seeds"],head["water"],head["mineral"])==(setup["seeds"],setup["water"],setup["mineral"])
        assert expected[0]==0 and len(family)<=daily[-1]["true_new_family_seeds"]
        if case in FROZEN_M:
            snap=FROZEN_M[case]
            assert {k:v for k,v in setup.items() if k!="startDay"}==snap["map"]
            if arm=="stock":
                assert (state,digest(daily),digest(family))==(snap["state"],snap["days"],snap["fates"]),(case,"frozen R32b parity")
    true_family={e["seed"]:e for e in family if e["generation"]==(1 if f else 2)}
    chosen={sid:e for sid,e in true_family.items() if e["child"]}
    measured={sid:x for sid,x in chosen.items() if x["child"]["samples"]["age7_sample"] is not None}
    edible={sid for sid,x in measured.items() if x["child"]["samples"]["age7_edible"] is True}
    rooted={sid for sid,x in measured.items() if x["child"]["samples"]["age7_rooted"] is True}
    assert edible<=rooted
    primary_rows={e["seed"]:e for e in family}
    own_target={}
    for e in events:
        primary=primary_rows.get(e["seed"])
        if primary is None:continue
        assert (primary["mother"],primary["emitted"])==(e["donor"],e["tick"])
        t=e["target"]
        if e["credit"] and t["real_owner_chain"] and e["seed"] in true_family:
            k=t["owner"];own_target[k]=min(own_target.get(k,e["tick"]),e["tick"])
    later={r["seed"] for r in true_family.values() if r["mother"] in own_target and
           r["emitted"]>=own_target[r["mother"]]+D}
    later_root=len(later&rooted);later_edible=len(later&edible)
    assert len(later)<=hist["later_direct_seeds_of_credited_owner"]
    late_direct=sum(x["emitted"]>=start+14*D for x in true_family.values())
    snap={x["day"]:x for x in status}
    ranges=((21,28),(28,35))
    week_bites=[snap[b]["bites"]-snap[a]["bites"] for a,b in ranges]
    week_types=[[z-x for x,z in zip(snap[a]["meal_types"],snap[b]["meal_types"])] for a,b in ranges]
    week_tile_days=[sum(snap[k]["real_tiles"] for k in range(a+1,b+1)) for a,b in ranges]
    week_empty=[sum(snap[k]["real_tiles"]==0 for k in range(a+1,b+1)) for a,b in ranges]
    fungus_days=[sum(snap[k]["fungi"]>0 for k in range(a+1,b+1)) for a,b in ranges]
    mite,=read_log(p,"STEM_MITE_F0",1)
    mite_web,=read_log(p,"STEM_MITE_WEB",1)
    fungal,=read_log(p,"STEM_FUNGAL_WEB",1)
    assert 0<=mite_web["same_individual_alive_one_day"]<=mite_web["all_direct"]
    return dict(case=case,arm=arm,size=n,head=head,original=original,setup=setup,state=state,
        founder_ticks=founder_ticks,seeds=expected[0] if f else expected[1],
        germinated=len(chosen),eligible7=len(measured),edible7=len(edible),root7=len(rooted),
        late_foraged=week_tile_days,empty_forage=week_empty,late_bites=week_bites,mites=mite,fungi_days=fungus_days,
        late_mite_days=[sum(snap[k]["mites"]>0 for k in range(lo+1,hi+1)) for lo,hi in ranges],mite_web=mite_web,
        terminal_edible=snap[days]["real_tiles"],terminal_fungi=snap[days]["fungi"],
        potential_litter=[sum(snap[k]["decomposable_litter"] for k in range(a+1,b+1)) for a,b in ranges],
        seed_standing=[sum(snap[k]["physical_seeds"] for k in range(a+1,b+1)) for a,b in ranges],
        fungal_direct_births=fungal["true_own_offspring"],late_bite_types=week_types,stems=hist,
        late_direct_seeds=late_direct,eligible_heads=sum(e["eligible"]>0 for e in events),
        eligible_energy=sum(e["eligible"] for e in events),whole_paid_energy=sum(e["credit"] for e in whole),
        samechain_paid=len(own),samechain_energy=sum(e["credit"] for e in own),
        cross_paid=len(whole)-len(own),cross_energy=sum(e["credit"] for e in whole)-sum(e["credit"] for e in own),
        measured_same_lineage_recipients=len(own_target),later_true_direct_seeds_by_recipient=len(later),
        later_recipient_age7_rooted=later_root,later_recipient_age7_edible=later_edible)

def material_regressions(a,b):
    flags=[]
    def ratio(k,x,y,pc):
        if x>0 and 100*y<pc*x:flags.append(k)
    ratio("late_tile_days",sum(a["late_foraged"]),sum(b["late_foraged"]),90)
    if b["stems"]["paid"] and (100*b["samechain_paid"]<95*b["stems"]["paid"] or
                           100*b["samechain_energy"]<95*b["whole_paid_energy"]):flags.append("cross_lineage_exceeds_bound")
    ratio("late_real_mite_bites",sum(a["late_bites"]),sum(b["late_bites"]),85)
    ratio("actual_direct_seeds",a["seeds"],b["seeds"],95)
    for idx,(x,y) in enumerate(zip(a["late_bites"],b["late_bites"]),1):
        if x>=20 and 3*y<2*x:flags.append(f"week{idx}_real_mite_bites")
    for idx,(x,y) in enumerate(zip(a["empty_forage"],b["empty_forage"]),1):
        if y>=x+2 and b["late_foraged"][idx-1]<a["late_foraged"][idx-1]:flags.append(f"week{idx}_no_forage_days")
    for i,(x,y) in enumerate(zip(a["late_bite_types"],b["late_bite_types"]),1):
        avail=x[0]+x[1]; access=y[0]+y[1]
        if avail>=25 and 4*access<3*avail and y[1]<x[1]:
            flags.append(f"week{i}_lost_real_grass_food_and_seed_meals")
    if a["edible7"]>=3 and b["edible7"]<a["edible7"]-2:flags.append("age7_edible_loss")
    if a["root7"]>=5 and b["root7"]<a["root7"]-3:flags.append("age7_root_loss")
    if a["founder_ticks"] is not None:ratio("normal_founder_life",a["founder_ticks"],b["founder_ticks"],95)
    x,y=a["mites"],b["mites"];assert x["founders"]==y["founders"]
    if x["founders"]:
        ratio("untouched_mite_founder_life",x["ticks"],y["ticks"],95)
        if x["children"]>=5:ratio("untouched_mite_direct_offspring",x["children"],y["children"],85)
    u,v=(p["mite_web"]["same_individual_alive_one_day"] for p in (a,b))
    if u-v>=4 and 4*v<3*u:flags.append("real_one_day_mite_offspring_loss")
    if all(i>=2 for i in a["late_mite_days"]) and not any(b["late_mite_days"]):flags.append("late_living_mites_lost")
    if all(i>=2 for i in a["fungi_days"]) and not any(b["fungi_days"]):flags.append("late_living_fungi_lost")
    if a["terminal_fungi"]>=5 and 2*b["terminal_fungi"]<a["terminal_fungi"]:flags.append("terminal_fungi")
    if a["fungal_direct_births"]>=5 and b["fungal_direct_births"]*2<a["fungal_direct_births"]:flags.append("fungal_true_offspring")
    if sum(a["potential_litter"])>=20 and 2*sum(b["potential_litter"])<sum(a["potential_litter"]) and sum(b["fungi_days"])<sum(a["fungi_days"]):
        flags.append("lost_substrate_and_fungal_presence")
    return sorted(flags)
def assessment(pairs):
    by={p["case"]:p for p in pairs};assert set(by)==set(CASES)
    f=[by[f"f0-{i}"] for i in F0]
    fresh={i:by[f"f0-{i}"] for i in FRESH_F0}
    enough=lambda p:p["salvage"]["samechain_paid"]>=20 and p["salvage"]["stems"]["distinct_same_chain_recipients"]>=10
    strong=lambda p:p["salvage"]["seeds"]>p["stock"]["seeds"] and p["salvage"]["late_direct_seeds"]>=p["stock"]["late_direct_seeds"]
    founder=(all(enough(p) for p in f) and sum(strong(p) for p in f)>=4 and
        all(strong(p) and p["salvage"]["edible7"]>=p["stock"]["edible7"] for p in fresh.values()) and
        any(p["salvage"]["edible7"]>p["stock"]["edible7"] for p in f) and
        all(p["salvage"]["seeds"]>=p["stock"]["seeds"] for p in f))
    def native_support(p):
        a,b=p["stock"],p["salvage"]
        return bool(enough(p) and b["later_recipient_age7_edible"]>0 and
            b["edible7"]>a["edible7"] and sum(b["late_foraged"])>=sum(a["late_foraged"]) and
            sum(b["late_bites"])>=sum(a["late_bites"]))
    mixed={str(n):any(native_support(by[f"m{n}-{s}"]) for s in ("n3","n4")) for n in (300,450)}
    harms=any(p["flags"] for p in pairs)
    admits=not harms and founder and all(mixed.values())
    label=("VALID_RIPE_STEM_MATERIAL_REGRESSION" if harms else
        "VALID_REPLICATED_RIPE_STEM_INCREMENT_REVIEW_ONLY" if admits else "VALID_NO_REPLICATED_RIPE_STEM_INCREMENT")
    return label,admits,dict(overall_no_known_material_regression=not harms,
        native_same_chain_founder_yield_replication=founder,independent_meadow_replication=mixed,
        all_grass_founders_at_least_1000=all(p["salvage"]["seeds"]>=1000 for p in f))
def main():
    root,out=map(Path,sys.argv[1:])
    micro=(root/"stem-native-guard"/"micro.log")
    assert "test result: ok. 1 passed; 0 failed;" in micro.read_text()
    proof=read_log(micro,"STEM_MICRO",11)
    wanted={"same_root":(49,"own"),"capacity_two":(2,"own"),"organic":(49,"own"),
            "saturated":(0,"own"),"distinct_stamp":(0,"none"),"gap":(0,"none"),
            "non_bed":(0,"none"),"overlong":(0,"none"),"no_surplus":(0,"none"),
            "shifted":(0,"not_terminal"),"aliased_age_other_owner":(49,"different_owner_detected_only_in_test")}
    assert len({x[0] for x in proof})==11 and all(tuple(x[1:3])==wanted[x[0]] and
        x[3]=="seed_bytes_birth_heat_RNG_WN_exact" for x in proof)
    pairs=[]
    for c in CASES:
        a,b=(mode_data(root,c,k) for k in ARMS)
        assert a["head"]==b["head"] and a["setup"]==b["setup"] and a["original"]==b["original"]
        pairs.append(dict(case=c,stock=a,salvage=b,flags=material_regressions(a,b)))
        print(c,"actual seeds",a["seeds"],b["seeds"],"late seeds",a["late_direct_seeds"],b["late_direct_seeds"],
              "actual age7 root/food",a["root7"],a["edible7"],b["root7"],b["edible7"],
              "late forage",a["late_foraged"],b["late_foraged"],"actual bites",a["late_bites"],b["late_bites"],
              "mechanical event/paid same chain/cross",b["stems"],b["samechain_paid"],b["cross_paid"],
              "eligible stock heads",a["eligible_heads"],"associated later direct",b["later_true_direct_seeds_by_recipient"],
              "associated +7 edible",b["later_recipient_age7_edible"],pairs[-1]["flags"])
    label,ok,gate=assessment(pairs)
    print("RECEIPT_CLASS="+label,gate)
    out.write_text(json.dumps(dict(label=label,gate=gate,pairs=pairs),indent=2)+"\n")
    return 0 if ok else 3
if __name__=="__main__":sys.exit(main())
