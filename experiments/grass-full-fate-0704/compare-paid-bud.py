"""Allocate an existing rooted side-bud budget to real dry seed; code 3 is complete negative evidence."""
import json, os, re, runpy, sys
from collections import Counter
from pathlib import Path
H=Path(__file__).parent
C=runpy.run_path(str(H/'classify.py'))
C["load"].__globals__["OFF"]=set()
R=json.loads((H/"archived-r22-meadow.json").read_text())["worlds"]
FIXED={"m300-h1":(45,15),"m300-f1":(48,14),"m450-h1":(78,36),"m450-f1":(91,35)}
D,Q=9600,1200
CASES=[*FIXED,"m300-x1","m450-x1","f0-0","f0-1","f0-4","f0-5","f0-6","f0-7","f0-8"]
P="5e62d7b3daf299836c3140e0040eff2e1e09ad19"; SHA=os.environ["GITHUB_SHA"]
def get(f,k,n):return C['items'](f,k,n)
def proof(raw_root,k,arm):
    d=raw_root/((f'grass-full-fate-{k}' if arm=="stock" else f'paid-side-bud-{k}'))
    m=(d/"meta.txt").read_text().splitlines()
    assert len(m)==7 and m[:3]==[SHA,P,k],(d,m)
    assert re.fullmatch(r"[0-9a-f]{64}  crate/Cargo.lock",m[3])
    assert (d/"arm.txt").read_text().strip()==arm
    for filename in ("micro.log","first-micro.log","bud-micro.log","on.log"):
        assert re.search(r"^test result: ok\. 1 passed; 0 failed;",(d/filename).read_text(),re.M),(d,filename)
    st,=get(d/"on.log","GRF_START",1)
    meadow=k.startswith("m"); days=35 if meadow else 37
    start=10*D if k in ("f0-5","f0-7") else 0
    assert (st["label"],st["mode"],st["start"],st["days"],st["end"])==(k,"on",start,days,start+days*D)
    ledger=get(d/"on.log","GRF_LEDGER",days+1)
    assert [(r["day"],r["tick"],r["water"],r["mineral"]) for r in ledger]==[
        (day,start+day*D,st["water"],st["mineral"]) for day in range(days+1)]
    daily=get(d/"on.log","GRF_DAY",days+int(meadow))
    assert [r["day"] for r in daily]==list(range(0 if meadow else 1,days+1))
    web=get(d/"on.log","GSB_WEB",days+1)
    assert [(r["arm"],r["tick"],r["day"]) for r in web]==[(arm,start+i*D,i) for i in range(days+1)]
    count,=get(d/"on.log","GRF_FATE_COUNT",1); rows=get(d/"on.log","GRF_FATE",count)
    expected,=get(d/"on.log","GRF_EXPECTED",1)
    assert expected==[sum(r["generation"]==g for r in rows) for g in (1,2)]
    assert len({r['seed'] for r in rows})==len(rows)
    if meadow: assert expected[0]==0 and daily[-1]["true_new_family_seeds"]>=expected[1]
    else: assert daily[-1]["F0_seeds"]==expected[0]
    ch={r["child"]["owner"]:r for r in rows if r["child"]}
    assert len(ch)==sum(bool(r["child"]) for r in rows)
    for r in rows:
        assert r["mother"]<r["seed"] and start<=r["emitted"]<=r["last"]==st["end"]
        c=r["child"]; finished=r["seed_end"]
        assert r["seed_alive_at_end"]==(finished is None)
        assert bool(c)==bool(finished and finished[1]=="Germinated")
        if not c:continue
        assert r["seed"]<c["owner"] and c["birth"]==finished[0] and r["emitted"]<=c["birth"]<=r["last"]
        assert c["alive_at_end"]==(c["end"] is None)
        if c["end"]:assert c["birth"]<=c["end"][0]<=r["last"]
        t=c["samples"]; root1_tick=t["root_1d"]; age=t["age7_sample"]
        if root1_tick is not None:assert t["first_root"]+D<=root1_tick and t["root_samples"]>=9 and (root1_tick-start)%Q==0
        if age is not None:
            assert c["birth"]+7*D<=age<c["birth"]+7*D+Q and age<=r["last"]
            assert t["age7_alive"]==(not c["end"] or c["end"][0]>age)
            assert not t["age7_edible"] or t["age7_rooted"]
    n,=get(d/"on.log","GFR_FIRST_COUNT",1); b=get(d/"on.log","GFR_FIRST",n)
    if meadow:
        assert len(b)==len(ch) and {i["id"] for i in b}==set(ch)
        assert all(x["mother"]==ch[x["id"]]["mother"] and x["seed"]==ch[x["id"]]["seed"] for x in b)
    else:assert not b
    n_buds,=get(d/"on.log","GSB_BUD_COUNT",1)
    buds=get(d/"on.log","GSB_BUD",n_buds)
    state=(d/"on.state").read_text().split()
    assert len(state)==2 and state[1]=="-" and re.fullmatch(r"[0-9a-f]{64}",state[0])
    if arm=="stock" and k in C["CASES"]:
        reference=C["load"](raw_root,k)
        assert reference["states"]["on"]==state[0] and reference["rows"]==rows
        if meadow:
            assert R[k]["state"]==state[0] and R[k]["fates"]==C["dg"](rows)
    by_seed={r["seed"]:r for r in rows}
    gen=2 if meadow else 1
    primary={i:r for i,r in ch.items() if r["generation"]==gen}
    primary_seeds={r["seed"]:r for r in rows if r["generation"]==gen}
    early=[c for c,r in primary.items() if r["child"]["end"] and
           r["child"]["end"][1]=="Detached" and r["child"]["end"][0]-r["child"]["birth"] in (8,16)]
    if arm=="stock" and k in FIXED:assert (len(primary),len(early))==FIXED[k],k
    family_budget=[]
    routed={}
    seen=set()
    for x in buds:
        assert start<=x["source_birth"]<=x["at"]<=st["end"] and x["age_stamp"]>0
        assert x["stock"] in ("Seed","Plant") and x["out"] in ("Seed","Plant")
        assert x["remaining_n"]+1==x["n"]
        if x["out"]=="Seed":
            assert x["child"] is not None and x["from"]<x["child"] and x["child"] not in seen
            seen.add(x["child"])
        else:assert x["child"] is None
        if x["eligible"]:
            assert x["ground"]=="Soil" and x["rooted_source"] and x["rooted_crown"] and x["stock"]=="Plant"
            assert abs(x["src"]-x["dst"])==x["height"] and x["w"]>0
        assert x["reallocated"]==(arm=="bud" and x["eligible"])
        if x["reallocated"]:
            assert x["out"]=="Seed" and x["remaining_e"]+12==x["e"] and x["remaining_e"]>=53
            assert x["remaining_w"]==x["w"] and x["w"]>=1
        else:
            assert x["out"]==x["stock"] and x["remaining_e"]+30==x["e"]
            assert x["remaining_w"]==max(x["w"]-1,0)
        in_cohort=(x["source_from_opening_seed"] if meadow else x["source_founder"] and x["source_birth"]==start)
        if not in_cohort:continue
        family_budget.append(x)
        if x["out"]=="Seed":
            assert x["child"] in primary_seeds
            a=primary_seeds[x["child"]]
            assert (a["emitted"],a["mother"])==(x["at"],x["from"])
            if x["reallocated"]:routed[x["child"]]=x
    germ7_pool={i:r for i,r in primary_seeds.items() if r["last"]-r["emitted"]>=7*D}
    germ7=sum(r["child"] is not None and r["child"]["birth"]<=r["emitted"]+7*D for r in germ7_pool.values())
    converted={i:r["child"] for i,r in primary_seeds.items() if i in routed and r["child"] is not None}
    converted_1d=sum(x["samples"]["root_1d"] is not None for x in converted.values())
    converted_edible=sum(x["samples"]["age7_edible"] is True for x in converted.values())
    source_floor_count=sum(x["same_crown_owner"] is True for x in routed.values())
    def sw(s,a,z):return sum(x[s] for x in web if a<=x["day"]<=z)
    def gap(s):
        best=cur=0
        for z in web[1:]:
            cur=(cur+1) if z["mite_alive"] and not z[s] else 0;best=max(best,cur)
        return best
    setup=get(d/"setup.log","GRF_MAP_SETUP",1)[0] if meadow else None
    out=dict(state=state[0],params=m[3:],start=st,setup=setup,early=len(early),germs=len(primary),
        root1=sum(r["child"]["samples"]["root_1d"] is not None for r in primary.values()),
        age7_edible=sum(r["child"]["samples"]["age7_edible"] is True for r in primary.values()),
        age7_rooted=sum(r["child"]["samples"]["age7_rooted"] is True for r in primary.values()),
        age7_followed=sum(r["child"]["samples"]["age7_sample"] is not None for r in primary.values()),
        next_seed=sum(r["child"]["next_seed"] is not None for r in primary.values()),
        emissions=expected,bud_events=n_buds,cohort_branch_budget=len(family_budget),
        cohort_stock_leaf=sum(x["out"]=="Plant" for x in family_budget),eligible_paid_side=sum(x["eligible"] for x in family_budget),
        actual_reallocated=len(routed),reallocated_ids=sorted(routed),actual_same_mother_crown=source_floor_count,
        routed_germ=len(converted),routed_root1=converted_1d,routed_edible7=converted_edible,
        germ7=germ7,germ7_trials=len(germ7_pool),
        late_food=[sw("family_edible_contact",a,z) for a,z in [(15,21),(22,28),(29,days)]],
        late_bites=[sw("mite_meals",a,z) for a,z in [(15,21),(22,28),(29,days)]],
        bite_gap=gap("mite_meals"),meals=sw("mite_meals",1,days),mites=web[-1]["mite_alive"],
        f1=web[-1]["mite_direct_f1"],f1day=web[-1]["mite_f1_day"],
        founder_mite_ticks=web[-1]["mite_founder_ticks"],
        fungi=[sw("fungi_alive",a,z) for a,z in [(15,21),(22,28),(29,days)]],
        raw=dict(bud_events=buds,fates=rows,first=b,web=web,ledger=ledger,daily=daily))
    return out
def worse(s,t,m,percent):
    return s-t>=m and (s-t)*100>percent*s
def compare(root):
    worlds=[]
    for k in CASES:
        bas=proof(root,k,"stock"); var=proof(root,k,"bud")
        assert bas["params"]==var["params"] and bas["setup"]==var["setup"] and bas["start"]==var["start"]
        assert bas["raw"]["web"][0]["stock_mites"]==var["raw"]["web"][0]["stock_mites"]
        bad=[]
        for key,n,pct in [("germs",4,20),("germ7",3,20),("root1",3,20),("age7_rooted",3,25),("age7_edible",3,25),("next_seed",3,25),
                           ("meals",25,25),("founder_mite_ticks",D,8),("f1",3,25),("f1day",3,25)]:
            if worse(bas[key],var[key],n,pct):bad.append(key)
        gg=1 if k.startswith('m') else 0
        if worse(bas["emissions"][gg],var["emissions"][gg],8,12):bad.append("true_direct_emissions")
        if sum(worse(s,t,12,22) for s,t in zip(bas["late_food"],var["late_food"]))>=2: bad.append("repeated_late_contact_forage")
        if sum(worse(s,t,16,25) for s,t in zip(bas["late_bites"],var["late_bites"]))>=2: bad.append("repeated_actual_late_bites")
        if sum(worse(s,t,14,30) for s,t in zip(bas["fungi"],var["fungi"]))>=2: bad.append("repeated_fungal_occupancy")
        if var["bite_gap"]>bas["bite_gap"]+3 and var["meals"]<bas["meals"]:bad.append("longer_actual_food_gap")
        print(k,"seed/germ7/germ/early/root1/root7/edible7",
              [(q["emissions"],q["germ7"],q["germs"],q["early"],q["root1"],q["age7_rooted"],q["age7_edible"]) for q in [bas,var]],
              "owned paid budgets/leaf budgets/eligible stock→treatment",
              [(q["cohort_branch_budget"],q["cohort_stock_leaf"],q["eligible_paid_side"]) for q in [bas,var]],
              "actual reallocated/same crowned/germ/root1/edible7",var["actual_reallocated"],var["actual_same_mother_crown"],
              var["routed_germ"],var["routed_root1"],var["routed_edible7"],
              "food",bas["late_food"],var["late_food"],"bite",bas["meals"],var["meals"],"f1",bas["f1"],var["f1"],"guard",bad)
        worlds.append(dict(case=k,stock=bas,bud=var,material_harms=bad))
    groups={
        "plain_F0":("f0-0","f0-1","f0-8"),
        "mixed_F0":("f0-4","f0-5","f0-6","f0-7"),
        "meadow_300":("m300-h1","m300-f1","m300-x1"),
        "meadow_450":("m450-h1","m450-f1","m450-x1"),
    }
    scopes={}
    for label,ids in groups.items():
        panel=[w for w in worlds if w["case"] in ids]
        idx=1 if label.startswith("meadow") else 0
        delta=[w["bud"]["emissions"][idx]-w["stock"]["emissions"][idx] for w in panel]
        wins=sum(d>0 for d in delta)
        root_delta=sum(w["bud"]["root1"]-w["stock"]["root1"] for w in panel)
        edible_delta=sum(w["bud"]["age7_edible"]-w["stock"]["age7_edible"] for w in panel)
        germ_delta=sum(w["bud"]["germ7"]-w["stock"]["germ7"] for w in panel)
        bud_own_edible=sum(w["bud"]["routed_edible7"] for w in panel)
        fresh=[w for w in panel if w["case"].endswith(("x1","-6","-7","-8"))]
        holdout=any(w["bud"]["emissions"][idx]>w["stock"]["emissions"][idx] and w["bud"]["routed_root1"]>0 for w in fresh)
        scopes[label]=dict(own_real_reallocated=sum(w["bud"]["actual_reallocated"] for w in panel),
            net_true_seeds=sum(delta),seed_gain_worlds=wins,root1_net=root_delta,germ_within_7d_net=germ_delta,
            age7_edible_net=edible_delta,candidate_bud_own_edible_age7=bud_own_edible,independent_heldout=holdout,
            prereg=(wins>=2 and min(delta)>=0 and root_delta>=0 and germ_delta>=0 and edible_delta>=0 and
                bud_own_edible>=1 and holdout))
    if any(w["material_harms"] for w in worlds):label="VALID_PAID_SIDE_BUD_ECOLOGICAL_REGRESSION"
    elif not any(w["bud"]["actual_reallocated"] for w in worlds):label="VALID_PAID_SIDE_BUD_NO_REAL_FAMILY_COMMIT"
    elif not any(s["prereg"] for s in scopes.values()):label="VALID_PAID_SIDE_BUD_UNREPLICATED_OR_NO_NET"
    else:label="VALID_PAID_SIDE_BUD_SCOPED_REVIEW_ONLY"
    pass10=all(w["bud"]["emissions"][0]>=1000 for w in worlds if w["case"] in ("f0-0","f0-1","f0-4","f0-5"))
    print("SCOPE_REVIEW",scopes,"THE_EXISTING_FOUNDER_NUMERIC_REPRO10_GATE",pass10)
    print("RECEIPT_CLASS="+label)
    return dict(label=label,scopes=scopes,numeric_founder_seed_only=pass10,worlds=worlds)
if __name__=="__main__":
    raw,out=map(Path,sys.argv[1:]); data=compare(raw)
    out.write_text(json.dumps(data,indent=2)+"\n")
    sys.exit(0 if data["label"]=="VALID_PAID_SIDE_BUD_SCOPED_REVIEW_ONLY" else 3)
