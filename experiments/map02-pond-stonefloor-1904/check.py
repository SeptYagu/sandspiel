#!/usr/bin/env python3
"""Evidence-only grading. No state restore, synthetic births or outcome-derived filtering."""
import collections
import hashlib
import json
import pathlib
import re
import sys

ARMS=("v2","rock")
SIZES = (300, 450)
LABELS=["300-1","300-4","450-1","450-4"]
DAYS=14
PLANT, MITE, FUNGUS, PREDATOR = 11, 15, 18, 24

def assert_hash(text):
    assert re.fullmatch("[a-f0-9]{64}", text), repr(text)

def markers(log, prefix):
    key = prefix + " "
    return [json.loads(x[len(key):]) for x in log.splitlines() if x.startswith(key)]

def once(log, key):
    rows = markers(log, key)
    assert len(rows) == 1, (key, len(rows))
    return rows[0]

def distinct(rows, key):
    d = {r[key]: r for r in rows}
    assert len(d) == len(rows)
    return d

def validate_life(row, end, start):
    assert start <= row["birth"] <= end
    if row["end"] is None:
        assert row["alive_at_end"] is True
        return end - row["birth"], "right_censored_live_at_day14"
    assert row["birth"] <= row["end"][0] <= end
    assert row["alive_at_end"] is False
    return row["end"][0] - row["birth"], row["end"][1]

def verify_group(dirpath,sha,parent):
    lines = (dirpath/"evidence.sha256").read_text().splitlines()
    seen = set()
    for line in lines:
        h, f = line.split("  ")
        assert_hash(h)
        assert f not in seen and all(x not in ("", "..", ".") for x in f.split("/"))
        seen.add(f)
        assert hashlib.sha256((dirpath/f).read_bytes()).hexdigest() == h
    expected = {"meta.txt", "layout.json", "setup.log", "floor.json", "swap.log"} | {
        f"{a}/{f}" for a in ARMS for f in ("run.log","state.txt")}
    assert seen == expected
    meta = (dirpath/"meta.txt").read_text().splitlines()
    assert meta[:2] == [sha,parent]
    return meta[2]

def load_arm(dirpath, arm, layout, label):
    path = dirpath/arm
    log = (path/"run.log").read_text()
    assert re.search(r"^test result: ok\. 1 passed; 0 failed;", log, re.M)
    opened_cell, opened_heat, state = (path/"state.txt").read_text().splitlines()
    for h in (opened_cell, opened_heat, state): assert_hash(h)
    assert (opened_cell,opened_heat) == (layout["hashes"][arm],layout["heat"])
    top = once(log,"TWIN_INPUT")
    d=top["day_ticks"];n=layout["n"];t0=layout["startDay"]*d;end=t0+d*DAYS
    m=top["meta"]
    assert d > 0 and d%8==0 and top["days"]==DAYS and top["start"]==t0 and top["age_normal"] is True
    for k in ["label","n","seed","startDay","rngSeed","pools","fresh"]: assert m[k]==layout[k]
    assert m["arm"] == arm and m["positions"] == layout["seedPositions"][arm] and m["roster"]==["v1","v1match","v2match","v2"]
    assert (m["hash"],m["heat"]) == (opened_cell,opened_heat)
    assert (m["water"],m["mineral"],m["seeds"]) == tuple(layout["totals"][x] for x in ("actualWater","actualMineral","seeds"))
    assert (top["stats"][25:27],sum(top["water_parts"])) == ([m["water"],m["mineral"]],m["water"])
    assert (top["stats"][PLANT],top["stats"][MITE],top["stats"][FUNGUS],top["stats"][PREDATOR],top["stats"][19])==(0,0,0,0,m["seeds"])
    assert top["random"] == [m["rngSeed"],0x734f6b89,0]
    days = markers(log,"TWIN_DAY")
    assert len(days)==DAYS+1
    before = [0]*6
    for i,r in enumerate(days):
        assert (r["day"],r["tick"],r["water"],r["mineral"],sum(r["water_parts"])) == (i,t0+d*i,m["water"],m["mineral"],m["water"])
        assert len(r["bites"]) == 6 and all(a>=b for a,b in zip(r["bites"],before))
        before = r["bites"]
        assert r["g1_alive"] >= r["g1_rooted"] >= r["g1_edible"] >= 0
        assert r["g2_alive"] >= r["g2_rooted"] >= r["g2_edible"] >= 0
    assert all(len(p["bank"])==2 and all(len(z)==6 for z in p["bank"]) for p in days)
    assert days[0]["bites"] == [0]*6 and days[0]["seeds"]==m["seeds"] and days[0]["locally_stockborn_seeds"]==0
    if arm in ARMS:
        assert days[0]["independent_ponds"] is True
        assert days[0]["ponds"] == [p[3] for p in layout["pools"]]
    initial = distinct(markers(log,"TWIN_ORIGIN"),"id")
    emitted = distinct(markers(log,"TWIN_NEWSEED"),"seed")
    plants = distinct(markers(log,"TWIN_OWNER"),"owner")
    fauna = distinct(markers(log,"TWIN_FAUNA"),"id")
    assert len(initial)==m["seeds"] and not (set(initial)&set(emitted)) and not (set(initial)&set(plants))
    assert not (set(fauna)&(set(initial)|set(emitted)|set(plants)))
    count = once(log,"TWIN_COUNT")
    assert count[:2]==[len(initial),len(emitted)] and len(count)==3 and count[2]>=0
    assert len(emitted) == days[-1]["locally_stockborn_seeds"]
    for o in initial.values():
        assert o["birth"]==t0 and o["last"]==end
        validate_life(o,end,t0)
    for e in emitted.values():
        assert e["generation"]==2 and e["last"]==end and e["mother"] in plants
        mom=plants[e["mother"]]
        assert mom["g"]==1 and mom["birth"]<=e["emitted"]<=end
        if mom["end"]: assert e["emitted"] <= mom["end"][0]
        germ=e["seed_end"] is not None and e["seed_end"][1]=="Germinated"
        assert (e["child"] is not None)==germ
        if e["seed_end"] is None: assert e["seed_alive_at_end"] is True
        else:
            assert e["seed_alive_at_end"] is False and e["emitted"]<=e["seed_end"][0]<=end
        if germ:
            c=plants[e["child"]["owner"]]
            assert c["g"]==2 and c["seed"]==e["seed"] and c["birth"]==e["seed_end"][0]
            for k in ("birth","end","alive_at_end","samples"):assert c[k]==e["child"][k]
    for p in plants.values():
        validate_life(p,end,t0)
        og=p["seed"]
        assert p["g"] in (1,2)
        if p["g"]==1: assert initial[og]["end"]==[p["birth"],"Germinated"]
        else: assert emitted[og]["child"]["owner"]==p["owner"]
        w=p["samples"]
        if p["birth"]+7*d<=end:
            tick=w["age7_sample"]
            assert p["birth"]+7*d<=tick<p["birth"]+7*d+d//8
            assert w["age7_alive"] is (p["end"] is None or p["end"][0]>tick)
            assert w["age7_rooted"] is not None and w["age7_edible"] is not None
            assert w["age7_root_run_ticks"]>=0 and w["age7_edible_run_ticks"]>=0
            assert not w["age7_edible"] or w["age7_rooted"]
        else:
            assert w["age7_sample"] is None
    for f in fauna.values():
        assert f["species"] in (MITE,FUNGUS,PREDATOR) and f["last"]==end
        validate_life(f,end,t0)
        if f["parent"]:
            k,a=f["parent"]
            assert not f["arrival"] and k in fauna and k!=f["id"] and fauna[k]["species"]==a==f["species"]
            assert fauna[k]["birth"]<=f["birth"]
    def dur(rows):
        c=collections.Counter(); age=collections.Counter(); exposure=0
        for r in rows:
            elapsed,cause=validate_life(r,end,t0)
            age[cause]+=1;exposure+=elapsed
            w=r["samples"]
            c["germinated"]+=1
            if w["age7_sample"] is None:c["censored_before_age7"]+=1;continue
            c["aged7"]+=1
            if w["age7_alive"]:c["alive7"]+=1
            if w["age7_rooted"]:c["rooted7"]+=1
            if w["age7_rooted"] and w["age7_root_run_ticks"]>=d:
                c["durable_root7"]+=1
                if w["age7_edible"]:c["durable_edible7"]+=1
        return {**{k:c[k] for k in ("germinated","censored_before_age7","aged7","alive7","rooted7","durable_root7","durable_edible7")},
            "loss_and_censoring":dict(age),"actual_observed_life_ticks":exposure}
    fstats={}
    for kind in (MITE,FUNGUS,PREDATOR):
        aa=[f for f in fauna.values() if f["species"]==kind]
        ages=collections.Counter()
        for f in aa: ages[validate_life(f,end,t0)[1]]+=1
        fstats[str(kind)]={"arrivals":sum(f["arrival"] for f in aa),"direct":sum(f["parent"] is not None for f in aa),
          "direct_1d":sum(f["parent"] is not None and validate_life(f,end,t0)[0]>=d for f in aa),
          "lifetime_ticks":sum(validate_life(f,end,t0)[0] for f in aa),"fates":dict(ages)}
    def week(i):
        a,b=7*(i-1),7*i
        part=days[a+1:b+1]
        k=[x-y for x,y in zip(days[b]["bites"],days[a]["bites"])]
        return {"edible_leaf_tiles_sum":sum(r["leaf_tiles"] for r in part),"edible_leaf_owner_days":sum(r["leaf_owners"] for r in part),
            "edible_g2_viable_owner_days":sum(r["g2_edible"] for r in part),"bites":k,
            "grass_leaf_bites":k[0],"grass_seed_bites":k[1],"fungus_bites":k[2],"mites":sum(r["mites"] for r in part),
            "fungus_days":sum(r["fungi"]>0 for r in part),"fungus_occupancy":sum(r["fungi"] for r in part)}
    pond_days=sum(r["independent_ponds"] and all(q*10>=p[3] for q,p in zip(r["ponds"],layout["pools"])) for r in days[1:15])
    prefix=markers(log,"POND_ROCK_PREFIX")
    assert [p["elapsed"] for p in prefix]==[64,256,640,2400,9600]
    for p in prefix:
        assert (sum(p["wparts"]),p["mineral"],p["liquid"])==(m["water"],m["mineral"],p["wparts"][0])
        assert len(p["ponds"])==2 and len(p["bank"])==2 and all(len(a)==6 for a in p["bank"])
    assert prefix[-1]["liquid"]==days[1]["water_parts"][0]
    assert prefix[-1]["ponds"]==days[1]["ponds"] and prefix[-1]["bank"]==days[1]["bank"]
    return {"start_state":{"rng":top["random"],"weather":top["weather"],"water_parts":top["water_parts"],
             "stats":top["stats"],"age_normal":top["age_normal"],"start":t0},
             "opened":opened_cell,"heat":opened_heat,"terminal":state,"g1":dur(r for r in plants.values() if r["g"]==1),
             "g2":dur(r for r in plants.values() if r["g"]==2),"initial_seeds":count[0],
             "real_new_seeds_by_g1":count[1],"real_new_seeds_by_g2":count[2],
             "seed_fates":dict(collections.Counter(e["seed_end"][1] if e["seed_end"] else "right_censored" for e in emitted.values())),
             "weeks":[week(i) for i in range(1,3)],"fauna":fstats,"independent_pond_days_first14":pond_days,
              "days":[[x["ponds"],x["independent_ponds"],x["water_parts"][0],x["bank"]] for x in days],
             "prefix":prefix,"bank_weeks":[[sum(sum(z[k] for z in row["bank"]) for row in days[j:j+7]) for k in range(6)]
                                          for j in (1,8)]}


def severe(a,b,mi,floor):
    return a>=mi and 100*b<floor*a

def case_receipt(loc,head,parent,case):
    assert verify_group(loc,head,parent)==case
    layout=json.loads((loc/"layout.json").read_text())
    r=json.loads((loc/"floor.json").read_text())
    l=once((loc/"swap.log").read_text(),"POND_ROCK_INPUT")
    n,i=map(int,case.split('-'))
    seed="rw2-baseline-01" if i==1 else "terraced-twin-pools-ecology-20261220-holdout-02"
    assert (layout["n"],layout["label"],layout["fresh"],layout["startDay"],layout["seed"])==(n,case,i==4,10 if i==4 else 0,seed)
    assert r["same_opening_waterline"] is True and r["same_resource_ledger"] is True
    assert (r["n"],r["key"],r["seed"],r["source"],r["heat"])==(n,case,seed,layout["hashes"]["v2"],layout["heat"])
    assert (r["water"],r["W"],r["mineral"],r["opening_seeds"])==(layout["totals"]["liquid"],layout["totals"]["actualWater"],layout["totals"]["actualMineral"],layout["totals"]["seeds"])
    assert r["source"]!=r["result"] and l["source"]==r["source"] and l["result"]==r["result"]
    columns=set();positions=set()
    for q in r["swaps"]:
        k,x,f,j=q["b"],q["x"],q["floor"],q["rock"]
        band=layout["pools"][k]
        assert 0<=k<2 and band[0]<=x<=band[1] and f//n==j//n==x and band[2]<f%n<j%n<n-1
        assert j-f>=3 and x not in columns and f not in positions and j not in positions
        assert q["pre"][0][0]==22 and q["pre"][1][0]==13
        columns.add(x);positions.update((f,j))
    assert len(columns)==l["swaps"]==sum(b[1]-b[0]+1 for b in layout["pools"])
    assert layout["hashes"]["v2"]==once((loc/"setup.log").read_text(),"TWIN_LAYOUT")["hashes"]["v2"]
    layout["hashes"]["rock"]=r["result"]
    layout["seedPositions"]["rock"]=layout["seedPositions"]["v2"]
    old=load_arm(loc,"v2",layout,case);rock=load_arm(loc,"rock",layout,case)
    assert old["start_state"]==rock["start_state"]
    assert old["days"][0]==rock["days"][0],"stock pool, native water and banks opening parity"
    good_pond=lambda p: p["independent"] and all(v*10>=z[3] for v,z in zip(p["ponds"],layout["pools"]))
    early=rock["prefix"]
    retention=good_pond(early[2]) and good_pond(early[-1]) and rock["independent_pond_days_first14"]>=7
    proof=[]
    for j in range(2):
        a,b=old["weeks"][j],rock["weeks"][j]
        for v,k,t in (("edible_leaf_tiles_sum",20,70),("grass_leaf_bites",6,67),("fungus_days",4,60),("fungus_occupancy",12,60)):
            if severe(a[v],b[v],k,t):proof.append(f"week{j+1}-{v}")
        for q,name in enumerate(["water","mineral","wet_fertile_tops","live_grass","wetroot_edible_tiles","wetroot_edible_owners"]):
            if severe(old["bank_weeks"][j][q],rock["bank_weeks"][j][q],20 if q<3 else 6,70):
                proof.append(f"week{j+1}-bank-{name}")
    if severe(old["real_new_seeds_by_g1"],rock["real_new_seeds_by_g1"],12,75):proof.append("actual_G1_seeds")
    for stage in ("g1","g2"):
        if severe(old[stage]["durable_edible7"],rock[stage]["durable_edible7"],3,67):proof.append(f"{stage}-edible7")
    for species,prefix in (("15","mite"),("18","fungus")):
        if severe(old["fauna"][species]["direct_1d"],rock["fauna"][species]["direct_1d"],8,67):
            proof.append(f"durable_{prefix}_offspring")
    return {"case":case,"v2":old,"rock":rock,"swap_count":len(columns),"continued_real_ponds":retention,
            "material_harms":proof}

def main(root,out,sha,parent):
    assert {x.name for x in root.iterdir()}=={"pond-rock-guard"}|{"pond-rock-"+c for c in LABELS}
    gd=root/"pond-rock-guard"
    expected={"meta.txt","guard.log"}
    files=set()
    for li in (gd/"evidence.sha256").read_text().splitlines():
        h,n=li.split("  ");assert n in expected and n not in files and hashlib.sha256((gd/n).read_bytes()).hexdigest()==h;files.add(n)
    assert files==expected
    assert (gd/"meta.txt").read_text().splitlines()[:2]==[sha,parent]
    assert once((gd/"guard.log").read_text(),"TWIN_GUARD")=={"leaf_bite":1,"seed_bite":1,"rng_and_material_conserved":True,"launched_gameplay":False}
    assert once((gd/"guard.log").read_text(),"POND_ROCK_GUARD")==dict(real_floor_stops_direct=True,side_bank_still_absorbs=True,stock_direct_active=True,whole_materials_conserved=True)
    results={c:case_receipt(root/("pond-rock-"+c),sha,parent,c) for c in LABELS}
    support=all(x["continued_real_ponds"] and not x["material_harms"] for x in results.values())
    status="ROCK_FLOOR_14D_RESEARCH_ONLY" if support else "ROCK_FLOOR_14D_NOT_QUALIFIED"
    out.write_text(json.dumps({"class":status,"sha":sha,"cases":results},sort_keys=True,indent=2)+"\n")
    for c,x in results.items():
        a,b=x["v2"],x["rock"]
        print(c,"actual pond floor",x["swap_count"],"first-day liquid",a["prefix"][-1]["liquid"],b["prefix"][-1]["liquid"],
           "retained_days",a["independent_pond_days_first14"],b["independent_pond_days_first14"],"material_harms",x["material_harms"])
    print("RECEIPT_CLASS="+status)
    return 0 if support else 3
if __name__=="__main__":
    assert len(sys.argv)==5
    sys.exit(main(pathlib.Path(sys.argv[1]),pathlib.Path(sys.argv[2]),sys.argv[3],sys.argv[4]))

