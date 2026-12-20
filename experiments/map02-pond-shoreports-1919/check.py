#!/usr/bin/env python3
"""Evidence-only grading. No state restore, synthetic births or outcome-derived filtering."""
import collections
import hashlib
import json
import pathlib
import re
import sys

ARMS=("v2","rock","porous")
SIZES = (300, 450)
LABELS=["300-1","300-4","300-5","450-1","450-4","450-5"]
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
    expected = {"meta.txt", "layout.json", "setup.log", "floor.json","swap.log","porous.json","porous.log"} | {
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
    before = [0]*6;prior_feeds=[[0]*6 for _ in range(5)];prior_flow=[[0]*4 for _ in range(3)]
    for i,r in enumerate(days):
        assert (r["day"],r["tick"],r["water"],r["mineral"],sum(r["water_parts"])) == (i,t0+d*i,m["water"],m["mineral"],m["water"])
        assert len(r["bites"]) == 6 and all(a>=b for a,b in zip(r["bites"],before))
        before = r["bites"]
        z=r["shore"];sf=z["flows"];bf=z["bites"]
        assert len(sf)==3 and all(len(a)==4 for a in sf)
        assert all(x>=y for a,b in zip(sf,prior_flow) for x,y in zip(a,b))
        prior_flow=sf
        assert len(bf)==5 and all(len(a)==6 for a in bf)
        assert all(x>=y for a,b in zip(bf,prior_feeds) for x,y in zip(a,b))
        assert [sum(row[c] for row in bf) for c in range(6)]==r["bites"]
        prior_feeds=bf
        assert len(z["fungi"])==4 and all(x>=0 for x in z["fungi"])
        assert sum(z["fungi"])<=r["fungi"]
        assert len(z["tops"])==4 and all(len(a)==6 and a[0]+a[1]==4 and all(0<=q<=a[0] for q in a[2:]) for a in z["tops"])
        assert len(z["depth_wn"])==4 and all(len(a)==2 and min(a)>=0 for a in z["depth_wn"])
        for basin in range(2):
            left,right=z["tops"][2*basin:2*basin+2]
            assert left[5]+right[5]==r["bank"][basin][2]
            wd=z["depth_wn"][2*basin:2*basin+2]
            assert [sum(a[i] for a in wd) for i in (0,1)]==r["bank"][basin][:2]
        if i==0:assert not any(map(sum,sf)) and not any(map(sum,bf))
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
    assert prefix[-1]["shore_flows"]==days[1]["shore"]["flows"]
    assert all(len(x["shore_flows"])==3 and all(len(a)==4 for a in x["shore_flows"]) for x in prefix)
    assert all(x>=y for p,q in zip(prefix[1:],prefix) for a,b in zip(p["shore_flows"],q["shore_flows"]) for x,y in zip(a,b))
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
             "prefix":prefix,"shore":[x["shore"] for x in days],"shore_weeks":[[
               [sum(x["shore"]["depth_wn"][zone][0] for x in days[j:j+7]),
                sum(x["shore"]["depth_wn"][zone][1] for x in days[j:j+7]),
                sum(x["shore"]["tops"][zone][5] for x in days[j:j+7]),
                days[j+6]["shore"]["bites"][zone][0]-days[j-1]["shore"]["bites"][zone][0],
                sum(x["shore"]["fungi"][zone] for x in days[j:j+7])]
                for zone in range(4)] for j in (1,8)],
             "bank_weeks":[[sum(sum(z[k] for z in row["bank"]) for row in days[j:j+7]) for k in range(6)]
                                          for j in (1,8)]}


def severe(a,b,mi,floor):
    return a>=mi and 100*b<floor*a

PREVIOUS = json.loads('''{"300-1":{"rock":["cca6236f1e6acb85905c8aa9aaeb682079ac860e8cea62eb44268886bcb87da8","be7d2b5ee87d32bf01054c4f3b3afa71afced964a7739aa79bdb87f27055a1d3","3c233004f2d8697921c9bb7dced69fb9bc34cef059d76242fbe581735e327f88"],"v2":["5ee6db56c9909561cdd61d6339490081b95d05870fe43635835697d8fdaebd74","be7d2b5ee87d32bf01054c4f3b3afa71afced964a7739aa79bdb87f27055a1d3","020e4b1b375f8ccd0e6946177b49404a53e710caff7f84049f662c6123965913"]},"300-4":{"rock":["3f785a6d89d34644fc1377febee844a086e29947faf64a4eed383f6fc7dd39a1","cd947ba5e7d9b48a433828a58a89122b8990a9b19e3024a2d4cc65f1256f0f22","0c4cc628f2b0eb76dc87840f6f4d7ea2710537232244b06566f72fc08cf0c174"],"v2":["81fef761aadc41dbf6037ec4c60c5856d4a6c3a3e55cda4131a89a6d037a1c3b","cd947ba5e7d9b48a433828a58a89122b8990a9b19e3024a2d4cc65f1256f0f22","11d1eb8e249f438e354d895af1182e86c7908575c5c17b857eebcbd3ef03d5fc"]},"450-1":{"rock":["5aaf01ce7b88fc7e3d5c57c66e9db2e5f1039e7958dd00738a7ab3405648339a","409b71a3ad477800aaea395337e33087ba608d53e7179f4d78190b95d048adbc","fdbfd60d1cf70f7208d67196d032e7b5225d6c85335376bf41945c4915a84128"],"v2":["028263716ddda4aba9396269c7ef3cc934f18953a2084122c29835130fd81664","409b71a3ad477800aaea395337e33087ba608d53e7179f4d78190b95d048adbc","3c7716c032dda45176230b1472571fb3fb28744be3257cf6f26d9978eda75d0f"]},"450-4":{"rock":["e320754be3248a551201ddfd317d06697d6d6574492fd99640f7e5565a35ed2c","e52a5d25f8a74b462bd526d15921bf4c72be7926d0d4521e5311989daef0126d","33387eb1fb6c0fe9f7c1e3562057eccc844a37f7674b2d84cd58841934001265"],"v2":["2b841d8c2de72df2afa669be51e7e7ec5150d3c944fbcc2c6b8079281404a869","e52a5d25f8a74b462bd526d15921bf4c72be7926d0d4521e5311989daef0126d","9e624b166deefbfed021e12cfe7c8d8a3c51e1df4efa19fd3357cb1b244de918"]}}''')

def validate_variant(layout,loc,arm):
    name,logfile=("floor.json","swap.log") if arm=="rock" else ("porous.json","porous.log")
    r=json.loads((loc/name).read_text())
    text=once((loc/logfile).read_text(),"POND_ROCK_INPUT")
    case=layout["label"]
    assert r["same_opening_waterline"] is True and r["same_resource_ledger"] is True
    assert (r["arm"],r["n"],r["key"],r["seed"],r["source"],r["heat"])==(arm,layout["n"],case,layout["seed"],layout["hashes"]["v2"],layout["heat"])
    assert (r["water"],r["W"],r["mineral"],r["opening_seeds"])==(layout["totals"]["liquid"],layout["totals"]["actualWater"],layout["totals"]["actualMineral"],layout["totals"]["seeds"])
    assert r["source"]!=r["result"] and (text["arm"],text["source"],text["result"])==(arm,r["source"],r["result"])
    n=layout["n"];expected=[]
    for k,(lo,hi,line,_) in enumerate(layout["pools"]):
        for x,slope in ((lo+1,-1),(hi-1,1)):
            i=x*n+line+1; bank=x+2*slope
            expected.append([k,x,i,i-1,bank,[i,i+1,(x+slope)*n+line+2,bank*n+line+2,bank*n+line+1,bank*n+line]])
    assert len(r["ports"])==text["ports"]==4
    for p,row in zip(r["ports"],expected):
        assert [p[v] for v in ("b","x","soil","water","bank_x","route")]==row
        assert p["bedrock"]//n==p["x"] and p["bedrock"]-p["soil"]>=3
    columns=set();positions=set()
    for q in r["swaps"]:
        k,x,f,j=q["b"],q["x"],q["floor"],q["rock"]
        band=layout["pools"][k]
        assert 0<=k<2 and band[0]<=x<=band[1] and f//n==j//n==x and band[2]<f%n<j%n<n-1
        assert j-f>=3 and x not in columns and f not in positions and j not in positions
        assert q["pre"][0][0]==22 and q["pre"][1][0]==13
        columns.add(x);positions.update((f,j))
    want={x for lo,hi,_,_ in layout["pools"] for x in range(lo,hi+1)}
    if arm=="porous":want.difference_update(r["x"] for r in r["ports"])
    assert columns==want and len(columns)==text["swaps"]
    return r

def material_harms(old,new):
    proof=[]
    for j in range(2):
        a,b=old["weeks"][j],new["weeks"][j]
        for v,k,t in (("edible_leaf_tiles_sum",20,70),("grass_leaf_bites",6,67),("fungus_days",4,60),("fungus_occupancy",12,60)):
            if severe(a[v],b[v],k,t):proof.append(f"week{j+1}-{v}")
        for q,name in enumerate(["water","mineral","wet_fertile_tops","live_grass","wetroot_edible_tiles","wetroot_edible_owners"]):
            if severe(old["bank_weeks"][j][q],new["bank_weeks"][j][q],20 if q<3 else 6,70):
                proof.append(f"week{j+1}-bank-{name}")
        for zone in range(4):
            a=old["shore_weeks"][j][zone];b=new["shore_weeks"][j][zone]
            for idx,name,base,pc in ((0,"local_water",20,70),(1,"local_mineral",20,70),
                                     (2,"usable_tops",6,70),(3,"actual_leaf_bites",6,67),(4,"fungus_cell_days",12,60)):
                if severe(a[idx],b[idx],base,pc):proof.append(f"week{j+1}-shore{zone}-{name}")
    if severe(old["real_new_seeds_by_g1"],new["real_new_seeds_by_g1"],12,75):proof.append("actual_G1_seeds")
    for stage in ("g1","g2"):
        if severe(old[stage]["durable_edible7"],new[stage]["durable_edible7"],3,67):proof.append(f"{stage}-edible7")
    for species,prefix in (("15","mite"),("18","fungus")):
        if severe(old["fauna"][species]["direct_1d"],new["fauna"][species]["direct_1d"],8,67):
            proof.append(f"durable_{prefix}_offspring")
    return proof

def case_receipt(loc,head,parent,case):
    assert verify_group(loc,head,parent)==case
    layout=json.loads((loc/"layout.json").read_text())
    n,i=map(int,case.split('-'))
    seed={1:"rw2-baseline-01",4:"terraced-twin-pools-ecology-20261220-holdout-02",5:"terraced-twin-pools-ecology-20261220-holdout-03"}[i]
    assert (layout["n"],layout["label"],layout["fresh"],layout["startDay"],layout["seed"])==(n,case,i!=1,10 if i==4 else 0,seed)
    assert layout["hashes"]["v2"]==once((loc/"setup.log").read_text(),"TWIN_LAYOUT")["hashes"]["v2"]
    a=validate_variant(layout,loc,"rock");b=validate_variant(layout,loc,"porous")
    assert a["ports"]==b["ports"] and a["bank"]==b["bank"]
    excluded={p["x"] for p in a["ports"]}
    assert b["swaps"]==[q for q in a["swaps"] if q["x"] not in excluded] and a["result"]!=b["result"]
    for x in (a,b):
        layout["hashes"][x["arm"]]=x["result"];layout["seedPositions"][x["arm"]]=layout["seedPositions"]["v2"]
    d={a:load_arm(loc,a,layout,case) for a in ARMS}
    if case in PREVIOUS:
        assert all([d[a][i] for i in ("opened","heat","terminal")]==PREVIOUS[case][a] for a in ("v2","rock")),"control or observer changed exact state"
    left,rock,porous=(d[a] for a in ARMS)
    assert left["start_state"]==rock["start_state"]==porous["start_state"]
    assert left["days"][0]==rock["days"][0]==porous["days"][0]
    assert left["shore"][0]==rock["shore"][0]==porous["shore"][0]
    enough=lambda p:p["independent"] and all(v*10>=z[3] for v,z in zip(p["ponds"],layout["pools"]))
    physical={a:(enough(d[a]["prefix"][2]) and enough(d[a]["prefix"][-1]) and d[a]["independent_pond_days_first14"]>=7) for a in ARMS}
    f=porous["prefix"][-1]["shore_flows"]
    assert not any(rock["prefix"][-1]["shore_flows"][0]),"literal intact Stone control cannot record a direct port intake"
    intake=all(sum(f[0][i:i+2])>0 for i in (0,2))
    # Independently sampled mature, wet, fertile, warm surface cells: sustained in both weeks, not just more stored W.
    gains=[j for j in range(4) if all(porous["shore_weeks"][w][j][2]>rock["shore_weeks"][w][j][2] for w in (0,1))]
    return {"case":case,**d,"observed_against_archives":case in PREVIOUS,"physical":physical,"porous_first_day_flows":f,
            "actual_port_intake_both_basins":intake,"both_weeks_shore_viability_gains":gains,
            "harms_vs_v2":material_harms(left,porous),"harms_vs_rock":material_harms(rock,porous)}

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
    assert once((gd/"guard.log").read_text(),"POND_SHORE_GUARD")==dict(literal_port_intake=1,actual_bankward_transfer=1,
               reverse_transfer=0,solid_false_events=0,postcommit_and_closed=True)
    results={c:case_receipt(root/("pond-rock-"+c),sha,parent,c) for c in LABELS}
    material=all(x["physical"]["porous"] and x["actual_port_intake_both_basins"]
                 and not x["harms_vs_v2"] and not x["harms_vs_rock"] for x in results.values())
    def plant_gain(x):
        p,r=x["porous"],x["rock"]
        return p["g2"]["durable_edible7"]>r["g2"]["durable_edible7"] or (
            p["weeks"][1]["edible_leaf_tiles_sum"]>r["weeks"][1]["edible_leaf_tiles_sum"] and
            p["weeks"][1]["grass_leaf_bites"]>r["weeks"][1]["grass_leaf_bites"])
    scope={str(n):any(results[c]["both_weeks_shore_viability_gains"] and plant_gain(results[c])
                  for c in LABELS if c.startswith(str(n))) for n in SIZES}
    support=material and all(scope.values())
    status="SHORE_PORTS_14D_RESEARCH_ONLY" if support else "SHORE_PORTS_14D_NOT_QUALIFIED"
    out.write_text(json.dumps({"class":status,"sha":sha,"local_green_gain_both_sizes":scope,"cases":results},sort_keys=True,indent=2)+"\n")
    for c,x in results.items():
        print(c,"stock/full/porous first-day liquid",*[x[a]["prefix"][-1]["liquid"] for a in ARMS],
              "retained_days",*[x[a]["independent_pond_days_first14"] for a in ARMS],
              "actual porous direct intakes",x["porous_first_day_flows"][0],"harms stock/full",x["harms_vs_v2"],x["harms_vs_rock"],
              "usable shore gains",x["both_weeks_shore_viability_gains"])
    print("RECEIPT_CLASS="+status)
    return 0 if support else 3
if __name__=="__main__":
    assert len(sys.argv)==5
    sys.exit(main(pathlib.Path(sys.argv[1]),pathlib.Path(sys.argv[2]),sys.argv[3],sys.argv[4]))

