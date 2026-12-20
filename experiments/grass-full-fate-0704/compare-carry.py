"""Paired in-world Organic fall. Failure code 3 is complete valid evidence, never deployment."""
import json, os, re, runpy, sys
from collections import Counter
from pathlib import Path
H=Path(__file__).parent
C=runpy.run_path(str(H/'classify.py'))
C["load"].__globals__["OFF"]=set()
R=json.loads((H/"archived-r22-meadow.json").read_text())["worlds"]
FIXED={"m300-h1":(45,15),"m300-f1":(48,14),"m450-h1":(78,36),"m450-f1":(91,35)}
D,Q=9600,1200
CASES=[*FIXED,"m300-x1","m450-x1","f0-0","f0-1","f0-4","f0-5","f0-6","f0-7"]
P="5e62d7b3daf299836c3140e0040eff2e1e09ad19"; SHA=os.environ["GITHUB_SHA"]
def get(f,k,n):return C['items'](f,k,n)
def proof(root,k,arm):
    d=root/((f'grass-full-fate-{k}' if arm=="stock" else f'organic-carry-{k}'))
    m=(d/"meta.txt").read_text().splitlines()
    assert len(m)==7 and m[:3]==[SHA,P,k],(d,m)
    assert re.fullmatch(r"[0-9a-f]{64}  crate/Cargo.lock",m[3])
    assert (d/"arm.txt").read_text().strip()==arm
    for filename in ("micro.log","first-micro.log","carry-micro.log","on.log"):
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
    web=get(d/"on.log","GFC_WEB",days+1)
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
        t=c["samples"]; root=t["root_1d"]; age=t["age7_sample"]
        if root is not None:assert t["first_root"]+D<=root and t["root_samples"]>=9 and (root-start)%Q==0
        if age is not None:
            assert c["birth"]+7*D<=age<c["birth"]+7*D+Q and age<=r["last"]
            assert t["age7_alive"]==(not c["end"] or c["end"][0]>age)
            assert not t["age7_edible"] or t["age7_rooted"]
    n,=get(d/"on.log","GFR_FIRST_COUNT",1); b=get(d/"on.log","GFR_FIRST",n)
    if meadow:
        assert len(b)==len(ch) and {i["id"] for i in b}==set(ch)
        assert all(x["mother"]==ch[x["id"]]["mother"] and x["seed"]==ch[x["id"]]["seed"] for x in b)
    else:assert not b
    q,=get(d/"on.log","GFC_MOVES",1)
    moves=get(d/"on.log","GFC_MOVE",q)
    if arm=="stock":assert not moves
    unique={}
    for x in moves:
        assert x["from"]+1==x["dest"] and x["dest"]+1==x["bed_to"]
        assert x["stamp"]>0 and (x["shoot_pack"]&15) and (x["bed_pack"]&15)
        assert start<=x["tick"]<st["end"]
        if x["owner"] not in ch:continue
        r=ch[x["owner"]]; assert x["parent"]==r["seed"] and x["owner_birth"]==r["child"]["birth"]<=x["tick"]
        assert x["tick"]-x["owner_birth"]<Q
        unique.setdefault(x["owner"],x)
    h=(d/"on.state").read_text().split()
    assert len(h)==2 and h[1]=="-" and re.fullmatch(r"[0-9a-f]{64}",h[0])
    if arm=="stock" and k in C["CASES"]:
        q=C["load"](root,k)
        assert q["states"]["on"]==h[0] and q["rows"]==rows
        if meadow:
            assert R[k]["state"]==h[0] and R[k]["fates"]==C["dg"](rows)
    gen=2 if meadow else 1
    primary={i:r for i,r in ch.items() if r["generation"]==gen}
    early=[c for c,r in primary.items() if r["child"]["end"] and
           r["child"]["end"][1]=="Detached" and r["child"]["end"][0]-r["child"]["birth"] in (8,16)]
    if arm=="stock" and k in FIXED:assert (len(primary),len(early))==FIXED[k],k
    early_moved={i:x for i,x in unique.items() if i in primary and 0<=x["tick"]-x["owner_birth"]<=16}
    def sw(s,a,z):return sum(x[s] for x in web if a<=x["day"]<=z)
    def gap(s):
        best=cur=0
        for z in web[1:]:
            cur=(cur+1) if z["mite_alive"] and not z[s] else 0;best=max(best,cur)
        return best
    setup=get(d/"setup.log","GRF_MAP_SETUP",1)[0] if meadow else None
    out=dict(state=h[0],params=m[3:],start=st,setup=setup,early=len(early),germs=len(primary),
        root1=sum(r["child"]["samples"]["root_1d"] is not None for r in primary.values()),
        age7_edible=sum(r["child"]["samples"]["age7_edible"] is True for r in primary.values()),
        age7_rooted=sum(r["child"]["samples"]["age7_rooted"] is True for r in primary.values()),
        age7_followed=sum(r["child"]["samples"]["age7_sample"] is not None for r in primary.values()),
        next_seed=sum(r["child"]["next_seed"] is not None for r in primary.values()),
        emissions=expected,move_events=len(moves),true_moved=len(unique),early_true=set(early_moved),
        early_true_root1=sum(primary[i]["child"]["samples"]["root_1d"] is not None for i in early_moved),
        early_true_age7=sum(primary[i]["child"]["samples"]["age7_rooted"] is True for i in early_moved),
        late_food=[sw("family_edible_contact",a,z) for a,z in [(15,21),(22,28),(29,days)]],
        late_bites=[sw("mite_meals",a,z) for a,z in [(15,21),(22,28),(29,days)]],
        bite_gap=gap("mite_meals"),meals=sw("mite_meals",1,days),mites=web[-1]["mite_alive"],
        f1=web[-1]["mite_direct_f1"],f1day=web[-1]["mite_f1_day"],
        founder_mite_ticks=web[-1]["mite_founder_ticks"],
        fungi=[sw("fungi_alive",a,z) for a,z in [(15,21),(22,28),(29,days)]],
        raw=dict(moves=moves,fates=rows,first=b,web=web,ledger=ledger,daily=daily))
    out["early_true"]=sorted(out["early_true"])
    return out
def worse(s,t,m,percent):
    return s-t>=m and (s-t)*100>percent*s
def compare(root):
    worlds=[]
    for k in CASES:
        bas=proof(root,k,"stock"); var=proof(root,k,"carry")
        assert bas["params"]==var["params"] and bas["setup"]==var["setup"] and bas["start"]==var["start"]
        assert bas["raw"]["web"][0]["stock_mites"]==var["raw"]["web"][0]["stock_mites"]
        bad=[]
        for key,n,pct in [("germs",4,20),("root1",3,20),("age7_rooted",3,25),("age7_edible",3,25),("next_seed",3,25),
                           ("meals",25,25),("founder_mite_ticks",D,8),("f1",3,25),("f1day",3,25)]:
            if worse(bas[key],var[key],n,pct):bad.append(key)
        gg=1 if k.startswith('m') else 0
        if worse(bas["emissions"][gg],var["emissions"][gg],8,12):bad.append("true_direct_emissions")
        if sum(worse(s,t,12,22) for s,t in zip(bas["late_food"],var["late_food"]))>=2: bad.append("repeated_late_contact_forage")
        if sum(worse(s,t,16,25) for s,t in zip(bas["late_bites"],var["late_bites"]))>=2: bad.append("repeated_actual_late_bites")
        if sum(worse(s,t,14,30) for s,t in zip(bas["fungi"],var["fungi"]))>=2: bad.append("repeated_fungal_occupancy")
        if var["bite_gap"]>bas["bite_gap"]+3 and var["meals"]<bas["meals"]:bad.append("longer_actual_food_gap")
        print(k,"seed/germ/early/root1/root7/edible7",[(q["emissions"],q["germs"],q["early"],q["root1"],q["age7_rooted"],q["age7_edible"]) for q in [bas,var]],
              "events/real/early/root1/root7",var["move_events"],var["true_moved"],len(var["early_true"]),var["early_true_root1"],var["early_true_age7"],
              "food",bas["late_food"],var["late_food"],"bite",bas["meals"],var["meals"],"f1",bas["f1"],var["f1"],"guard",bad)
        worlds.append(dict(case=k,stock=bas,carry=var,material_harms=bad))
    scopes={}
    for n in (300,450):
        fixed=[w for w in worlds if w["case"] in (f"m{n}-h1",f"m{n}-f1")]
        fresh=next(w for w in worlds if w["case"]==f"m{n}-x1")
        control=sum(w["stock"]["early"] for w in fixed); actual=sum(w["carry"]["early"] for w in fixed)
        recovered=sum(w["carry"]["early_true_root1"] for w in fixed)
        delta=sum(w["carry"]["root1"]-w["stock"]["root1"] for w in fixed)
        scopes[n]=dict(baseline_first_two_detached=control,candidate_first_two_detached=actual,
            same_owner_moved_early_then_true_root_1d=recovered,net_actual_root1=delta,
            prereg=(10*actual<=9*control and delta>=3 and recovered>=4 and
             all(w["carry"]["early_true_root1"]>0 for w in fixed) and
             fresh["carry"]["early_true_root1"]>0 and fresh["carry"]["root1"]>=fresh["stock"]["root1"]))
    if any(w["material_harms"] for w in worlds):label="VALID_ORGANIC_CARRY_ECOLOGICAL_REGRESSION"
    elif not any(w["carry"]["true_moved"] for w in worlds):label="VALID_ORGANIC_CARRY_NO_REAL_FAMILY_COMMIT"
    elif not any(s["prereg"] for s in scopes.values()):label="VALID_ORGANIC_CARRY_UNREPLICATED_OR_SPARSE"
    else:label="VALID_ORGANIC_CARRY_SCOPED_REVIEW_ONLY"
    pass10=all(w["carry"]["emissions"][0]>=1000 for w in worlds if w["case"] in ("f0-0","f0-1","f0-4","f0-5"))
    print("SCOPE_REVIEW",scopes,"THE_EXISTING_FOUNDER_NUMERIC_REPRO10_GATE",pass10)
    print("RECEIPT_CLASS="+label)
    return dict(label=label,scopes=scopes,numeric_founder_seed_only=pass10,worlds=worlds)
if __name__=="__main__":
    raw,out=map(Path,sys.argv[1:]); data=compare(raw)
    out.write_text(json.dumps(data,indent=2)+"\n")
    sys.exit(0 if data["label"]=="VALID_ORGANIC_CARRY_SCOPED_REVIEW_ONLY" else 3)
