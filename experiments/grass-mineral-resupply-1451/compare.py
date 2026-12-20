"""Stock vs finite vertical surface-mineral recovery. Never publish from these results."""
import json,os,sys
from hashlib import sha256
from pathlib import Path
P="5e62d7b3daf299836c3140e0040eff2e1e09ad19"; SHA=os.environ["GITHUB_SHA"]
D=9600; ARMS=("stock","mineral"); F0=(0,1,4,5,16,17); FRESH_F0={16,17}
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
    d=root/f"mineral-{case}-{arm}"; p=d/"run.log"
    meta=(d/"meta.txt").read_text().splitlines()
    assert meta[:4]==[SHA,P,case,arm] and len(meta)==8
    assert "test result: ok. 1 passed; 0 failed;" in p.read_text()
    assert read_log(p,"N_ARM",1)==[arm]
    f=case.startswith("f0-"); k=int(case[3:]) if f else None
    n=301 if f else int(case[1:4]); suffix=case[5:]
    start=(dict.fromkeys((5,16),10).get(k,20 if k==17 else 0) if f else {"n3":20,"n4":10}.get(suffix,0))*D
    days=37 if f else 35
    head,=read_log(p,"GRF_START",1)
    assert (head["label"],head["mode"],head["start"],head["days"],head["end"])==(case,"on",start,days,start+days*D)
    original,=read_log(p,"N_INPUT",1)
    assert len(original)==4 and original[2:]==[head["water"],head["mineral"]]
    daily=read_log(p,"GRF_DAY",days if f else days+1)
    ledger=read_log(p,"GRF_LEDGER",days+1); status=read_log(p,"N_DAILY",days+1)
    assert [x["day"] for x in ledger]==[x["day"] for x in status]==list(range(days+1))
    assert all((l["tick"],l["water"],l["mineral"])==(start+l["day"]*D,head["water"],head["mineral"]) for l in ledger)
    assert all(x["tick"]==start+x["day"]*D for x in status)
    assert all(x["bites"]<=y["bites"] and x["topsoil_moves"]<=y["topsoil_moves"] for x,y in zip(status,status[1:]))
    expected,=read_log(p,"GRF_EXPECTED",1); nf,=read_log(p,"GRF_FATE_COUNT",1)
    family=read_log(p,"GRF_FATE",nf)
    assert expected==[sum(w["generation"]==i for w in family) for i in (1,2)]
    assert len({x["seed"] for x in family})==len(family)
    children={x["child"]["owner"]:x for x in family if x["child"]}
    assert len(children)==sum(x["child"] is not None for x in family)
    hist,=read_log(p,"N_MOVES",1); ne,=read_log(p,"N_COUNT",1); exposed=read_log(p,"N_OWNER",ne)
    assert [len(hist[k]) for k in ("donor_before","top_before","crop")]==[16,2,2]
    assert all(all(isinstance(v,int) and v>=0 for v in hist[k]) for k in ("donor_before","top_before","crop"))
    assert sum(hist["donor_before"])==sum(hist["top_before"])==sum(hist["crop"])==hist["count"]==status[-1]["topsoil_moves"]
    assert hist["donor_before"][:2]==[0,0] and sum(e["moves"] for e in exposed)<=hist["count"]
    assert len({e["owner"] for e in exposed})==ne
    assert all(start<=e["first"]<=e["last"]<=head["end"] and 0<=e["initial_zero"]<=e["moves"] and e["moves"]>0 for e in exposed)
    assert all((e["first_zero"] is None)==(e["initial_zero"]==0) and (e["first_zero"] is None or e["first"]<=e["first_zero"]<=e["last"]) for e in exposed)
    if arm=="stock":assert hist["count"]==0 and ne==0
    state=(d/"engine.state").read_text().split()[0]
    if f:
        assert head["initial_seeds"]==0 and expected[0]==daily[-1]["F0_seeds"]
        life,=read_log(p,"N_F0_LIFE",1)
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
            f"mineral-resupply-20261220-{n}-{suffix}" if suffix in ("n3","n4") else "world02-closed-shelves-holdout-01")
        habitat="wetland" if suffix in ("n2","n4") else "grassland"
        assert (setup["size"],setup["seed"],setup["habitat"],setup["startDay"])==(n,seed,habitat,start//D)
        assert (head["initial_seeds"],head["water"],head["mineral"])==(setup["seeds"],setup["water"],setup["mineral"])
        assert expected[0]==0 and len(family)<=daily[-1]["true_new_family_seeds"]
        if case in FROZEN_M:
            snap=FROZEN_M[case]
            assert {k:v for k,v in setup.items() if k!="startDay"}==snap["map"]
            if arm=="stock":
                assert (state,digest(daily),digest(family))==(snap["state"],snap["days"],snap["fates"]),(case,"frozen R32b parity")
    chosen={e["seed"]:e for e in family if e["generation"]==(1 if f else 2) and e["child"]}
    by_plant={e["child"]["owner"]:e for e in chosen.values()}
    measured={sid:x for sid,x in chosen.items() if x["child"]["samples"]["age7_sample"] is not None}
    edible={sid for sid,x in measured.items() if x["child"]["samples"]["age7_edible"] is True}
    rooted={sid for sid,x in measured.items() if x["child"]["samples"]["age7_rooted"] is True}
    assert edible<=rooted
    witnessed=set(); eligible_owners=0
    for e in exposed:
        r=chosen.get(e["owner"]) if e["seed"] else by_plant.get(e["owner"])
        if not r:continue
        child=r["child"]; young=child["samples"]
        assert r["emitted"]<=e["first"] if e["seed"] else child["birth"]<=e["first"]
        if e["seed"]:assert e["last"]<=child["birth"]
        if e["first_zero"] is None:continue
        # Exposure denotes an actual same-cell crop and Soil receipt, not a proved uptake or causal seven-day rescue.
        eligible_owners+=1
        if r["seed"] in edible and e["first_zero"]<=young["age7_sample"]:
            witnessed.add(r["seed"])
    snap={x["day"]:x for x in status}
    ranges=((21,28),(28,35))
    week_bites=[snap[b]["bites"]-snap[a]["bites"] for a,b in ranges]
    week_tile_days=[sum(snap[k]["real_tiles"] for k in range(a+1,b+1)) for a,b in ranges]
    week_empty=[sum(snap[k]["real_tiles"]==0 for k in range(a+1,b+1)) for a,b in ranges]
    fungus_days=[sum(snap[k]["fungi"]>0 for k in range(a+1,b+1)) for a,b in ranges]
    mite,=read_log(p,"N_MITE_F0",1)
    mite_web,=read_log(p,"N_MITE_WEB",1)
    assert 0<=mite_web["same_individual_alive_one_day"]<=mite_web["all_direct"]
    return dict(case=case,arm=arm,size=n,head=head,original=original,setup=setup,state=state,
        founder_ticks=founder_ticks,seeds=expected[0] if f else expected[1],
        germinated=len(chosen),eligible7=len(measured),edible7=len(edible),root7=len(rooted),
        late_foraged=week_tile_days,empty_forage=week_empty,late_bites=week_bites,mites=mite,fungi_days=fungus_days,
        late_mite_days=[sum(snap[k]["mites"]>0 for k in range(lo+1,hi+1)) for lo,hi in ranges],mite_web=mite_web,
        terminal_edible=snap[days]["real_tiles"],terminal_fungi=snap[days]["fungi"],
        moves=hist,move_owners=ne,exposure_on_depleted_soil=eligible_owners,
        edible7_with_corroborating_exposure=len(witnessed),same_lineage_ids=sorted(witnessed))
def material_regressions(a,b):
    flags=[]
    def ratio(k,x,y,pc):
        if x>0 and 100*y<pc*x:flags.append(k)
    ratio("late_tile_days",sum(a["late_foraged"]),sum(b["late_foraged"]),90)
    ratio("late_real_mite_bites",sum(a["late_bites"]),sum(b["late_bites"]),85)
    ratio("actual_direct_seeds",a["seeds"],b["seeds"],95)
    for idx,(x,y) in enumerate(zip(a["late_bites"],b["late_bites"]),1):
        if x>=20 and 3*y<2*x:flags.append(f"week{idx}_real_mite_bites")
    for idx,(x,y) in enumerate(zip(a["empty_forage"],b["empty_forage"]),1):
        if y>=x+2 and b["late_foraged"][idx-1]<a["late_foraged"][idx-1]:flags.append(f"week{idx}_no_forage_days")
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
    return sorted(flags)
def assessment(pairs):
    by={p["case"]:p for p in pairs};assert set(by)==set(CASES)
    holds={n:[p for p in pairs if p["mineral"]["size"]==n and p["case"].endswith(("n3","n4"))] for n in (300,450)}
    fresh=[by[f"f0-{i}"] for i in sorted(FRESH_F0)]
    def season_rep(group):
        s,b=([p[a] for p in group] for a in ARMS)
        sm=lambda w,k:sum(r[k] for r in w)
        # More real eligible offspring is not sufficient without relative day-7 retention and late exposed leaves.
        return (len(group)==2 and all(r["moves"]["count"]>=20 for r in b) and
            sm(b,"edible7_with_corroborating_exposure")>=2 and sm(b,"root7")>=sm(s,"root7") and
            sm(b,"edible7")>=sm(s,"edible7")+2 and
            (sm(s,"eligible7")==0 or sm(b,"edible7")*sm(s,"eligible7")>sm(s,"edible7")*sm(b,"eligible7")) and
            all(sum(r["late_foraged"][w] for r in b)>=sum(r["late_foraged"][w] for r in s) for w in (0,1)) and
            any(sum(r["late_foraged"])>sum(o["late_foraged"]) for o,r in zip(s,b)))
    size_bonus={str(n):season_rep(v) for n,v in holds.items()}
    fresh_f0_replicated=(all(p["mineral"]["moves"]["count"]>=20 for p in fresh)
        and all(p["mineral"]["edible7"]>=p["stock"]["edible7"] for p in fresh)
        and any(p["mineral"]["seeds"]>p["stock"]["seeds"] for p in fresh))
    harms=any(p["flags"] for p in pairs)
    admits=not harms and all(size_bonus.values()) and fresh_f0_replicated
    label=("VALID_MINERAL_RECOVERY_MATERIAL_REGRESSION" if harms else
        "VALID_REPLICATED_MINERAL_RECOVERY_INCREMENT_REVIEW_ONLY" if admits else "VALID_NO_REPLICATED_MINERAL_RECOVERY_BENEFIT")
    full_repro=all(by[f"f0-{k}"]["mineral"]["seeds"]>=1000 for k in F0)
    return label,admits,dict(overall_no_known_material_regression=not harms,fresh_meadow_replication=size_bonus,
        fresh_founder_replication=fresh_f0_replicated,all_grass_founders_at_least_1000=full_repro)
def main():
    root,out=map(Path,sys.argv[1:])
    micro=(root/"mineral-native-guard"/"micro.log")
    assert "test result: ok. 1 passed; 0 failed;" in micro.read_text()
    proof=read_log(micro,"N_MICRO",16)
    assert proof[:2]==[[k,"real_same_bed_native_use",1] for k in ("Seed","Plant")]
    assert len({x[0] for x in proof})==16 and all(x[1:]==["stock_bytes_equal",0] for x in proof[2:])
    pairs=[]
    for c in CASES:
        a,b=(mode_data(root,c,k) for k in ARMS)
        assert a["head"]==b["head"] and a["setup"]==b["setup"] and a["original"]==b["original"]
        pairs.append(dict(case=c,stock=a,mineral=b,flags=material_regressions(a,b)))
        print(c,"actual seeds",a["seeds"],b["seeds"],"true age7 root/food",a["root7"],a["edible7"],b["root7"],b["edible7"],
            "late forage",a["late_foraged"],b["late_foraged"],"actual bites",a["late_bites"],b["late_bites"],
            "paid minerals",b["moves"],"age7 edible with same-lineage exposure",b["edible7_with_corroborating_exposure"],pairs[-1]["flags"])
    label,ok,gate=assessment(pairs)
    print("RECEIPT_CLASS="+label,gate)
    out.write_text(json.dumps(dict(label=label,gate=gate,pairs=pairs),indent=2)+"\n")
    return 0 if ok else 3
if __name__=="__main__":sys.exit(main())
