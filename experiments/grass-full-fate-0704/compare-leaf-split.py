"""Quarter dose of the real paid young leaf split; exit 3 is a complete negative."""
import json, os, re, runpy, sys
from pathlib import Path
H=Path(__file__).parent
C=runpy.run_path(str(H/'classify.py'))
C["load"].__globals__["OFF"]=set()
R=json.loads((H/"archived-r22-meadow.json").read_text())["worlds"]
FIXED={"m300-h1":(45,15),"m300-f1":(48,14),"m450-h1":(78,36),"m450-f1":(91,35)}
D,Q=9600,1200
FOUNDER_RNG={"f0-0":16,"f0-1":73,"f0-4":73,"f0-5":191,"f0-9":2448285652,"f0-10":675713152,"f0-11":1285951342}
F0_MIXED={"f0-4","f0-5","f0-10","f0-11"}
FRESH={"m300-x2","m450-x2","f0-9","f0-10","f0-11"}
CASES=[*FIXED,"m300-x2","m450-x2",*FOUNDER_RNG]
LATE_WEEKS=((15,21),(22,28),(29,35))
P="5e62d7b3daf299836c3140e0040eff2e1e09ad19"; SHA=os.environ["GITHUB_SHA"]
def get(f,k,n):return C['items'](f,k,n)
def proof(raw_root,k,arm):
    d=raw_root/((f'grass-full-fate-{k}' if arm=="stock" else f'paid-leaf-quarter-{k}'))
    m=(d/"meta.txt").read_text().splitlines()
    assert len(m)==7 and m[:3]==[SHA,P,k],(d,m)
    assert re.fullmatch(r"[0-9a-f]{64}  crate/Cargo.lock",m[3])
    assert (d/"arm.txt").read_text().strip()==arm
    for filename in ("micro.log","first-micro.log","split-micro.log","on.log"):
        assert re.search(r"^test result: ok\. 1 passed; 0 failed;",(d/filename).read_text(),re.M),(d,filename)
    st,=get(d/"on.log","GRF_START",1)
    meadow=k.startswith("m"); days=35 if meadow else 37
    start=10*D if k in ("f0-5","f0-11") else 0
    assert (st["label"],st["mode"],st["start"],st["days"],st["end"])==(k,"on",start,days,start+days*D)
    ledger=get(d/"on.log","GRF_LEDGER",days+1)
    assert [(r["day"],r["tick"],r["water"],r["mineral"]) for r in ledger]==[
        (day,start+day*D,st["water"],st["mineral"]) for day in range(days+1)]
    daily=get(d/"on.log","GRF_DAY",days+int(meadow))
    assert [r["day"] for r in daily]==list(range(0 if meadow else 1,days+1))
    web=get(d/"on.log","GSS_WEB",days+1)
    assert [(r["arm"],r["tick"],r["day"]) for r in web]==[(arm,start+i*D,i) for i in range(days+1)]
    count,=get(d/"on.log","GRF_FATE_COUNT",1); rows=get(d/"on.log","GRF_FATE",count)
    timers=(d/"native-time.log").read_text().split()
    assert len(timers)==4 and all(re.fullmatch(r"\d+(?:\.\d+)?",v) for v in timers)
    wall,user_cpu,sys_cpu,rss=map(float,timers)
    assert wall>0 and user_cpu+sys_cpu>0 and rss>0
    expected,=get(d/"on.log","GRF_EXPECTED",1)
    assert expected==[sum(r["generation"]==g for r in rows) for g in (1,2)]
    assert len({r['seed'] for r in rows})==len(rows)
    opening,=get(d/"on.log","GSS_OPEN",1)
    setup=get(d/"setup.log","GRF_MAP_SETUP",1)[0] if meadow else None
    s_rng=setup["rngSeed"] if meadow else FOUNDER_RNG[k]
    assert opening==dict(plants=0 if meadow else 100,mites=10 if k in F0_MIXED else 0,
                         rng=[s_rng,0x734f6b89,0]),(k,opening,s_rng)
    if meadow:
        assert (setup["size"],setup["water"],setup["mineral"],setup["seeds"])==(
            int(k[1:4]),st["water"],st["mineral"],st["initial_seeds"])
        if k in FRESH:assert setup["seed"]==f"grass-paid-leaf-quarter-1034-holdout-{k[1:4]}"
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
    n_buds,=get(d/"on.log","GSS_SPLIT_COUNT",1)
    buds=get(d/"on.log","GSS_SPLIT",n_buds)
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
        assert x["stock"] in ("Seed","Plant")
        assert x["remaining_e"]+30==x["e"] and x["remaining_w"]==max(x["w"]-1,0)
        assert x["leaf_pack"]==int(x["w"]>0)
        src_y=x["src"]%x["height"];src_x=x["src"]//x["height"]
        assert x["height"]==(int(k[1:4]) if meadow else 17)
        assert 0<=src_y<x["height"] and 0<=src_x<(int(k[1:4]) if meadow else 301)
        assert x["at"]%8==0
        corner=(src_x&1)|((src_y&1)<<1)
        offset=((src_x>>1)^(src_y>>1))&3
        due=x["eligible"] is not None and corner==(((x["at"]//8)&3)^offset)
        assert type(x["quarter_due"]) is bool and x["quarter_due"]==due,(k,arm,x)
        expected_slot=x["eligible"] if arm=="split" and due else None
        assert expected_slot==x["bonus_slot"]
        if x["eligible"] is not None:
            assert x["young"] and x["stock"]=="Plant" and x["w"]>0 and x["n"]>=2 and not x["first_basally_up"]
            assert x["eligible"]!=x["leaf"] and x["eligible"]-x["src"] in (-x["height"],-1,x["height"])
        bonus=x["bonus_seed"]
        if bonus is not None:
            assert arm=="split" and x["stock"]=="Plant" and x["legacy_seed"] is None and expected_slot is not None
            assert x["leaf_energy"]==24 and x["seed_energy"]==6 and x["remaining_n"]+2==x["n"]
        else:
            assert expected_slot is None and x["leaf_energy"]==30 and x["seed_energy"]==0 and x["remaining_n"]+1==x["n"]
        proposal=x["legacy_seed"]
        assert (proposal is not None)==(x["stock"]=="Seed")
        actual=bonus if bonus is not None else proposal
        if actual is not None:
            assert x["from"]<actual and actual not in seen
            seen.add(actual)
        in_cohort=(x["source_from_opening_seed"] if meadow else x["source_founder"] and x["source_birth"]==start)
        if not in_cohort:continue
        family_budget.append(x)
        if actual is not None:
            assert actual in primary_seeds
            a=primary_seeds[actual]
            assert (a["emitted"],a["mother"])==(x["at"],x["from"])
            if bonus is not None:routed[actual]=x
    germ7_pool={i:r for i,r in primary_seeds.items() if r["last"]-r["emitted"]>=7*D}
    germ7=sum(r["child"] is not None and r["child"]["birth"]<=r["emitted"]+7*D for r in germ7_pool.values())
    converted={i:r["child"] for i,r in primary_seeds.items() if i in routed and r["child"] is not None}
    converted_1d=sum(x["samples"]["root_1d"] is not None for x in converted.values())
    converted_edible=sum(x["samples"]["age7_edible"] is True for x in converted.values())
    source_floor_count=sum(x["same_live_neighbor"] is True for x in routed.values())
    def sw(s,a,z):return sum(x[s] for x in web if a<=x["day"]<=z)
    def gap(s):
        best=cur=0
        for z in web[1:]:
            cur=(cur+1) if z["mite_alive"] and not z[s] else 0;best=max(best,cur)
        return best
    leaves=[x for x in family_budget if x["stock"]=="Plant"]
    out=dict(state=state[0],params=m[3:],start=st,setup=setup,opening=opening,
        early=len(early),germs=len(primary),runtime=dict(wall=wall,cpu=user_cpu+sys_cpu,rss_kib=rss),
        root1=sum(r["child"]["samples"]["root_1d"] is not None for r in primary.values()),
        age7_edible=sum(r["child"]["samples"]["age7_edible"] is True for r in primary.values()),
        age7_rooted=sum(r["child"]["samples"]["age7_rooted"] is True for r in primary.values()),
        age7_followed=sum(r["child"]["samples"]["age7_sample"] is not None for r in primary.values()),
        next_seed=sum(r["child"]["next_seed"] is not None for r in primary.values()),
        emissions=expected,bud_events=n_buds,cohort_branch_budget=len(family_budget),
        cohort_stock_leaf=len(leaves),eligible_paid_side=sum(x["eligible"] is not None for x in family_budget),
        eligible_quarter=sum(x["quarter_due"] for x in family_budget),
        first_1200_eligible=sum(x["eligible"] is not None and x["at"]<start+Q for x in family_budget),
        first_1200_quarter=sum(x["quarter_due"] and x["at"]<start+Q for x in family_budget),
        first_1200_bonus=sum(x["at"]<start+Q for x in routed.values()),
        paid_foliar_energy=sum(x["leaf_energy"] for x in leaves),
        paid_seed_energy=sum(x["seed_energy"] for x in leaves),
        actual_reallocated=len(routed),reallocated_ids=sorted(routed),actual_same_mother_crown=source_floor_count,
        routed_germ=len(converted),routed_root1=converted_1d,routed_edible7=converted_edible,
        germ7=germ7,germ7_trials=len(germ7_pool),
        late_food=[sw("family_edible_contact",a,z) for a,z in [(15,21),(22,28),(29,days)]],
        late_bites=[sw("mite_meals",a,z) for a,z in [(15,21),(22,28),(29,days)]],
        fixed_late_bites=[sw("mite_meals",a,z) for a,z in LATE_WEEKS],
        fixed_late_mite_days=[sum(a<=r["day"]<=z and r["mite_alive"]>0 for r in web) for a,z in LATE_WEEKS],
        bite_gap=gap("mite_meals"),meals=sw("mite_meals",1,days),mites=web[-1]["mite_alive"],
        f1=web[-1]["mite_direct_f1"],f1day=web[-1]["mite_f1_day"],
        founder_mite_ticks=web[-1]["mite_founder_ticks"],
        fungi=[sw("fungi_alive",a,z) for a,z in [(15,21),(22,28),(29,days)]],
        raw=dict(bud_events=buds,fates=rows,first=b,web=web,ledger=ledger,daily=daily))
    return out
def worse(s,t,m,percent):
    return s-t>=m and (s-t)*100>percent*s
def severe_mixed_weeks(k,base,var):
    if k not in F0_MIXED:return []
    result=[]
    for week,s,t,sd,td in zip(LATE_WEEKS,base["fixed_late_bites"],var["fixed_late_bites"],
                              base["fixed_late_mite_days"],var["fixed_late_mite_days"]):
        if min(sd,td)>=3 and s-t>=100 and 2*(s-t)>=s:
            result.append(dict(week=week,stock_bites=s,split_bites=t,stock_mite_days=sd,split_mite_days=td))
    return result
def compare(root):
    worlds=[]
    for k in CASES:
        bas=proof(root,k,"stock"); var=proof(root,k,"split")
        assert bas["params"]==var["params"] and bas["setup"]==var["setup"] and bas["start"]==var["start"]
        assert bas["opening"]==var["opening"]
        for witness in bas,var:
            assert witness["paid_foliar_energy"]+witness["paid_seed_energy"]==30*witness["cohort_stock_leaf"]
        assert var["actual_reallocated"]==var["eligible_quarter"]
        assert bas["actual_reallocated"]==0
        assert bas["raw"]["web"][0]["stock_mites"]==var["raw"]["web"][0]["stock_mites"]
        bad=[]
        for key,n,pct in [("germs",4,20),("germ7",3,20),("root1",3,20),("age7_rooted",3,25),("age7_edible",3,25),("next_seed",3,25),
                           ("meals",25,25),("founder_mite_ticks",D,8),("f1",3,25),("f1day",3,25)]:
            if worse(bas[key],var[key],n,pct):bad.append(key)
        gg=1 if k.startswith('m') else 0
        if worse(bas["emissions"][gg],var["emissions"][gg],8,12):bad.append("true_direct_emissions")
        if sum(worse(s,t,12,22) for s,t in zip(bas["late_food"],var["late_food"]))>=2: bad.append("repeated_late_contact_forage")
        if sum(worse(s,t,16,25) for s,t in zip(bas["late_bites"],var["late_bites"]))>=2: bad.append("repeated_actual_late_bites")
        severe=severe_mixed_weeks(k,bas,var)
        if severe:bad.append("single_severe_late_mixed_bite_week")
        if sum(worse(s,t,14,30) for s,t in zip(bas["fungi"],var["fungi"]))>=2: bad.append("repeated_fungal_occupancy")
        if var["bite_gap"]>bas["bite_gap"]+3 and var["meals"]<bas["meals"]:bad.append("longer_actual_food_gap")
        print(k,"seed/germ7/germ/early/root1/root7/edible7",
              [(q["emissions"],q["germ7"],q["germs"],q["early"],q["root1"],q["age7_rooted"],q["age7_edible"]) for q in [bas,var]],
              "owned paid budgets/leaf budgets/eligible stock→treatment",
              [(q["cohort_branch_budget"],q["cohort_stock_leaf"],q["eligible_paid_side"],q["eligible_quarter"],
                q["paid_foliar_energy"],q["paid_seed_energy"],
                (q["first_1200_eligible"],q["first_1200_quarter"],q["first_1200_bonus"])) for q in [bas,var]],
              "actual bonus/same living neighbor/germ/root1/edible7",var["actual_reallocated"],var["actual_same_mother_crown"],
              var["routed_germ"],var["routed_root1"],var["routed_edible7"],
              "food",bas["late_food"],var["late_food"],"bite",bas["meals"],var["meals"],"f1",bas["f1"],var["f1"],"guard",bad,"severe_fixed_week",severe)
        worlds.append(dict(case=k,stock=bas,split=var,material_harms=bad,severe_fixed_week=severe))
    groups={
        "plain_F0":("f0-0","f0-1","f0-9"),
        "mixed_F0":("f0-4","f0-5","f0-10","f0-11"),
        "meadow_300":("m300-h1","m300-f1","m300-x2"),
        "meadow_450":("m450-h1","m450-f1","m450-x2"),
    }
    scopes={}
    for label,ids in groups.items():
        panel=[w for w in worlds if w["case"] in ids]
        idx=1 if label.startswith("meadow") else 0
        delta=[w["split"]["emissions"][idx]-w["stock"]["emissions"][idx] for w in panel]
        wins=sum(d>0 for d in delta)
        root_delta=sum(w["split"]["root1"]-w["stock"]["root1"] for w in panel)
        edible_delta=sum(w["split"]["age7_edible"]-w["stock"]["age7_edible"] for w in panel)
        germ_delta=sum(w["split"]["germ7"]-w["stock"]["germ7"] for w in panel)
        bud_own_edible=sum(w["split"]["routed_edible7"] for w in panel)
        fresh=[w for w in panel if w["case"] in FRESH]
        holdout=any(w["split"]["emissions"][idx]>w["stock"]["emissions"][idx] and w["split"]["routed_root1"]>0 for w in fresh)
        scopes[label]=dict(own_real_reallocated=sum(w["split"]["actual_reallocated"] for w in panel),
            net_true_seeds=sum(delta),seed_gain_worlds=wins,root1_net=root_delta,germ_within_7d_net=germ_delta,
            age7_edible_net=edible_delta,candidate_bud_own_edible_age7=bud_own_edible,independent_heldout=holdout,
            prereg=(wins>=2 and min(delta)>=0 and root_delta>=0 and germ_delta>=0 and edible_delta>=0 and
                bud_own_edible>=1 and holdout))
    cpu_risks=[w["case"] for w in worlds if
        w["split"]["runtime"]["cpu"]>1.5*w["stock"]["runtime"]["cpu"] and
        w["split"]["runtime"]["cpu"]-w["stock"]["runtime"]["cpu"]>3]
    rss_risks=[w["case"] for w in worlds if
        w["split"]["runtime"]["rss_kib"]>1.2*w["stock"]["runtime"]["rss_kib"] and
        w["split"]["runtime"]["rss_kib"]-w["stock"]["runtime"]["rss_kib"]>16384]
    print("NATIVE_CI_COST_SCREEN",cpu_risks,rss_risks)
    if any(w["material_harms"] for w in worlds):label="VALID_PAID_LEAF_SPLIT_ECOLOGICAL_REGRESSION"
    elif len(cpu_risks)>=3 or len(rss_risks)>=3:label="VALID_PAID_LEAF_SPLIT_NATIVE_COST_REVIEW"
    elif not any(w["split"]["actual_reallocated"] for w in worlds):label="VALID_PAID_LEAF_SPLIT_NO_REAL_FAMILY_COMMIT"
    elif not any(s["prereg"] for s in scopes.values()):label="VALID_PAID_LEAF_SPLIT_UNREPLICATED_OR_NO_NET"
    else:label="VALID_PAID_LEAF_SPLIT_SCOPED_REVIEW_ONLY"
    pass10=all(w["split"]["emissions"][0]>=1000 for w in worlds if w["case"] in ("f0-0","f0-1","f0-4","f0-5"))
    print("SCOPE_REVIEW",scopes,"THE_EXISTING_FOUNDER_NUMERIC_REPRO10_GATE",pass10)
    print("RECEIPT_CLASS="+label)
    return dict(label=label,scopes=scopes,numeric_founder_seed_only=pass10,ci_cost_screen={"cpu":cpu_risks,"rss":rss_risks},worlds=worlds)
if __name__=="__main__":
    raw,out=map(Path,sys.argv[1:]); data=compare(raw)
    out.write_text(json.dumps(data,indent=2)+"\n")
    sys.exit(0 if data["label"]=="VALID_PAID_LEAF_SPLIT_SCOPED_REVIEW_ONLY" else 3)
