#!/usr/bin/env python3
"""Evidence-only grading. No state restore, synthetic births or outcome-derived filtering."""
import collections
import hashlib
import json
import pathlib
import re
import sys

ARMS=("v1","v2","prewet")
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
    expected = {"meta.txt", "layout.json", "setup.log", "prewet.json","prewet.log"} | {
        f"{a}/{f}" for a in ARMS for f in ("run.log","state.txt")}
    assert seen == expected
    meta = (dirpath/"meta.txt").read_text().splitlines()
    assert meta[:2] == [sha,parent]
    return meta[2]

def load_arm(dirpath, arm, layout, label, donor_count):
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
    if arm in ("v2","prewet"):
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
    prefix=markers(log,"POND_PREWET_PREFIX")
    assert [p["elapsed"] for p in prefix]==[8,64,256,640,2400,9600]
    for p in prefix:
        assert (sum(p["wparts"]),p["mineral"],p["liquid"])==(m["water"],m["mineral"],p["wparts"][0])
        assert len(p["ponds"])==2 and len(p["bank"])==2 and all(len(a)==6 for a in p["bank"])
    assert prefix[-1]["shore_flows"]==days[1]["shore"]["flows"]
    assert prefix[-1]["hydrology"]==days[1]["hydrology"]
    for seq in (prefix,days):
        q0=[0]*16;previous={}
        for x in seq:
            a=x["hydrology"]
            counts=a["ingress_by_source"];rise=a["upward_into_original_top4"];deep=a["original_donor_site_W0_to6_or_other"]
            assert len(counts)==3 and all(len(v)==3 for v in counts) and len(rise)==7 and len(deep)==8
            assert sum(deep)==donor_count and min(deep)>=0
            u=[z for r in counts for z in r]+rise
            assert all(v>=y for v,y in zip(u,q0));q0=u
            assert len(a["ingress_first"])==3 and all(len(v)==3 for v in a["ingress_first"])
            limit=x["tick"] if "tick" in x else t0+x["elapsed"]
            for group,row in enumerate(a["ingress_first"]):
                for k,evt in enumerate(row):
                    assert (evt is not None)==(counts[group][k]>0)
                    if evt is None:continue
                    clock,src,dst,p0,p1,nn,temp=evt
                    sx,sy=divmod(src,n);dx,dy=divmod(dst,n)
                    assert 0<=src<n*n and 0<=dst<n*n and t0<=clock<=limit and 0<=p0<p1<=6 and p1-p0==1
                    in_band=next((j for j,(lo,hi,_,_) in enumerate(layout["pools"]) if lo<=sx<=hi),2)
                    assert in_band==group and (k==0 and sx==dx and dy==sy+1 or k==1 and abs(sx-dx)==1 and sy==dy or
                                                      k==2 and sx==dx and dy>sy+1)
                    assert previous.setdefault((group,k),evt)==evt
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
             "prefix":prefix,"hydrology":[x["hydrology"] for x in days],"shore":[x["shore"] for x in days],"shore_weeks":[[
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

def material_harms(old,new,local=True):
    proof=[]
    for j in range(2):
        a,b=old["weeks"][j],new["weeks"][j]
        for v,k,t in (("edible_leaf_tiles_sum",20,70),("grass_leaf_bites",6,67),("fungus_days",4,60),("fungus_occupancy",12,60)):
            if severe(a[v],b[v],k,t):proof.append(f"week{j+1}-{v}")
        for q,name in enumerate(["water","mineral","wet_fertile_tops","live_grass","wetroot_edible_tiles","wetroot_edible_owners"] if local else []):
            if severe(old["bank_weeks"][j][q],new["bank_weeks"][j][q],20 if q<3 else 6,70):
                proof.append(f"week{j+1}-bank-{name}")
        for zone in range(4 if local else 0):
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

PREVIOUS_V2=json.loads('''{"300-1": ["5ee6db56c9909561cdd61d6339490081b95d05870fe43635835697d8fdaebd74", "be7d2b5ee87d32bf01054c4f3b3afa71afced964a7739aa79bdb87f27055a1d3", "020e4b1b375f8ccd0e6946177b49404a53e710caff7f84049f662c6123965913"], "300-4": ["81fef761aadc41dbf6037ec4c60c5856d4a6c3a3e55cda4131a89a6d037a1c3b", "cd947ba5e7d9b48a433828a58a89122b8990a9b19e3024a2d4cc65f1256f0f22", "11d1eb8e249f438e354d895af1182e86c7908575c5c17b857eebcbd3ef03d5fc"], "300-5": ["fcd343af9ef1b77301b93c427cf4338495b78f1d3bcb514fb1ec12a1e6e636b0", "fc82a714f0dcdba87af5b16fba881b9f9a05e8cac62d1cafa7ab7828edfeb48a", "21c644fe368581d5aab9a774003c3bbb4612e136d8e14ada866a3577837e51a7"], "450-1": ["028263716ddda4aba9396269c7ef3cc934f18953a2084122c29835130fd81664", "409b71a3ad477800aaea395337e33087ba608d53e7179f4d78190b95d048adbc", "3c7716c032dda45176230b1472571fb3fb28744be3257cf6f26d9978eda75d0f"], "450-4": ["2b841d8c2de72df2afa669be51e7e7ec5150d3c944fbcc2c6b8079281404a869", "e52a5d25f8a74b462bd526d15921bf4c72be7926d0d4521e5311989daef0126d", "9e624b166deefbfed021e12cfe7c8d8a3c51e1df4efa19fd3357cb1b244de918"], "450-5": ["3dc50938b3a72dc930504361fa3ae0e7dbc28f97a17ea8758219d71dfe28b5fb", "c94a905375f3795f58f26f0944affa8aee57f4b43f806494fea6428cd11de053", "989f358709f144bf78874597bdd99fe844e5f9c290096a5a50b2f9b806a8d9c9"]}''')
EXPECTED={"300-1":(5123,5975), "300-4":(6373,6799), "300-5":(5961,6092),
          "450-1":(11251,16247), "450-4":(14070,16526), "450-5":(13274,15622)}

def case_receipt(loc,head,parent,case):
    assert verify_group(loc,head,parent)==case
    layout=json.loads((loc/"layout.json").read_text())
    wet=json.loads((loc/"prewet.json").read_text())
    a,b,c=layout["hashes"]["v1"],layout["hashes"]["v2"],wet["result"]
    assert len({a,b,c})==3 and c!=wet["source"] and b==wet["source"]
    n,i=map(int,case.split('-'))
    seed={1:"rw2-baseline-01",4:"terraced-twin-pools-ecology-20261220-holdout-02",5:"terraced-twin-pools-ecology-20261220-holdout-03"}[i]
    assert (layout["n"],layout["label"],layout["fresh"],layout["startDay"],layout["seed"])==(n,case,i!=1,10 if i==4 else 0,seed)
    logs=once((loc/"prewet.log").read_text(),"POND_PREWET_INPUT")
    assert (logs["case"],logs["source"],logs["result"],logs["liquid"])==(case,b,c,wet["opening_liquid"])
    assert (wet["n"],wet["case"],wet["heat"])==(n,case,layout["heat"])
    assert all(wet[k] is True for k in ("retained_real_liquid","changes_only_soil_w","floors_all_to_capacity"))
    assert (wet["actual_total_w"],wet["actual_total_n"],wet["opening_seeds"],wet["opening_liquid"])==tuple(layout["totals"][v] for v in
        ("actualWater","actualMineral","seeds","liquid"))
    assert wet["soil_w_before"]==wet["soil_w_after"]==layout["totals"]["soilWater"]
    assert (wet["amount"],wet["donor_space"])==EXPECTED[case] and logs["deep_available"]==wet["donor_space"]
    assert logs["amount"]==wet["amount"] and logs["bottom_w"]==wet["bottom_w"] and logs["shore_w"]==wet["shore_w"]
    zones=[];avoid=set()
    for lo,hi,line,_ in layout["pools"]:
        zones.extend([(lo,hi,line,6),(lo-4,lo-1,line,-1),(hi+1,hi+4,line,1)])
        avoid.update(range(lo-4,hi+5))
    seedx={x["x"] for x in layout["seedPositions"]["v2"]}
    out=set()
    for j,b0,b1 in wet["donors"]:
        x,y=divmod(j,n)
        assert 0<=j<n*n and j not in out and x not in avoid and all(abs(x-s)>2 for s in seedx) and 2<=b1<b0<=6
        out.add(j)
    inbound=set();within=[0]*6
    for j,b0,b1,k in wet["fills"]:
        x,y=divmod(j,n)
        assert 0<=j<n*n and j not in out and j not in inbound and 0<=b0<b1<=6 and 0<=k<6
        lo,hi,depth,s=zones[k*3] if k<2 else zones[((k-2)//2)*3+1+(k-2)%2]
        assert lo<=x<=hi and y>=depth
        if k<2:assert y>depth and b1==6
        else:
            assert y<depth+6
            shoulder_index=hi-x+1 if s==-1 else x-lo+1
            assert b1==(5 if shoulder_index<=2 else 4)
        inbound.add(j);within[k]+=b1-b0
    assert within==wet["bottom_w"]+wet["shore_w"]
    assert sum(within)==sum(b-c for _,b,c in wet["donors"])==wet["amount"]
    layout["hashes"]["prewet"]=wet["result"];layout["seedPositions"]["prewet"]=layout["seedPositions"]["v2"]
    d={k:load_arm(loc,k,layout,case,len(out)) for k in ARMS}
    assert [d["v2"][k] for k in ("opened","heat","terminal")]==PREVIOUS_V2[case],"exact previously observed unlined v2 control drift"
    for k in ("rng","weather","stats","age_normal","start"):
        assert d["v1"]["start_state"][k]==d["v2"]["start_state"][k]==d["prewet"]["start_state"][k],k
    old,new=d["v2"],d["prewet"]
    assert old["days"][0][:3]==new["days"][0][:3]
    assert sum(old["start_state"]["water_parts"])==sum(new["start_state"]["water_parts"])
    assert not any(new["hydrology"][0]["original_donor_site_W0_to6_or_other"][i] for i in (0,1,7))
    assert sum(new["hydrology"][0]["original_donor_site_W0_to6_or_other"])==len(out)
    a0=old["prefix"][1]["hydrology"]["ingress_by_source"];b0=new["prefix"][1]["hydrology"]["ingress_by_source"]
    early=(sum(r[0] for r in a0[:2])>=20 and 100*sum(r[0] for r in b0[:2])<=70*sum(r[0] for r in a0[:2]))
    enough=lambda p:p["independent"] and all(v*10>=z[3] for v,z in zip(p["ponds"],layout["pools"]))
    physical=enough(new["prefix"][3]) and enough(new["prefix"][-1]) and new["independent_pond_days_first14"]>=7
    return {"case":case,**d,"opening_soil_W_transfer":wet["amount"],"unspent_deep_capacity":wet["donor_space"]-wet["amount"],
            "opening_bottom_W":wet["bottom_w"],"opening_shore_W":wet["shore_w"],"initial_real_liquid":wet["opening_liquid"],
            "physical":physical,"early_recorded_soil_loss_improved":early,
            "harms_vs_v2":material_harms(old,new),"harms_vs_v1":material_harms(d["v1"],new,local=False)}

def main(root,out,sha,parent):
    assert {x.name for x in root.iterdir()}=={"pond-prewet-guard"}|{"pond-prewet-"+c for c in LABELS}
    gd=root/"pond-prewet-guard"
    expected={"meta.txt","guard.log"};files=set()
    for li in (gd/"evidence.sha256").read_text().splitlines():
        h,n=li.split("  ");assert n in expected and n not in files and hashlib.sha256((gd/n).read_bytes()).hexdigest()==h;files.add(n)
    assert files==expected and (gd/"meta.txt").read_text().splitlines()[:2]==[sha,parent]
    gl=(gd/"guard.log").read_text()
    assert once(gl,"TWIN_GUARD")=={"leaf_bite":1,"seed_bite":1,"rng_and_material_conserved":True,"launched_gameplay":False}
    assert once(gl,"POND_PREWET_GUARD")==dict(stock_unsaturated_intake=1,saturated_intake=0,
        saturated_soil_retains_real_water=True,actual_capillary_rise=1,whole_WN_RNG_conserved=True)
    results={c:case_receipt(root/("pond-prewet-"+c),sha,parent,c) for c in LABELS}
    condition=all(x["physical"] and x["early_recorded_soil_loss_improved"] and not x["harms_vs_v2"] and not x["harms_vs_v1"] for x in results.values())
    def improved(x):
        a,b=x["v2"],x["prewet"]
        return b["g2"]["durable_edible7"]>a["g2"]["durable_edible7"] or (
            b["weeks"][1]["edible_leaf_tiles_sum"]>a["weeks"][1]["edible_leaf_tiles_sum"] and
            b["weeks"][1]["grass_leaf_bites"]>a["weeks"][1]["grass_leaf_bites"])
    scopes={str(n):any(improved(x) for c,x in results.items() if c.startswith(str(n))) for n in SIZES}
    ok=condition and all(scopes.values())
    status="PREWET_14D_RESEARCH_ONLY" if ok else "PREWET_14D_NOT_QUALIFIED"
    out.write_text(json.dumps({"sha":sha,"class":status,"retained_plant_benefit":scopes,"cases":results},sort_keys=True,indent=2)+"\n")
    for c,x in results.items():
        print(c,"true prewet W / unused deep",x["opening_soil_W_transfer"],x["unspent_deep_capacity"],
              "day1 liquid v1/v2/prewet",*[x[a]["prefix"][-1]["liquid"] for a in ARMS],
              "days both valid", x["prewet"]["independent_pond_days_first14"],"early ingress improvement",
              x["early_recorded_soil_loss_improved"],"harms against v1/v2",x["harms_vs_v1"],x["harms_vs_v2"])
    print("RECEIPT_CLASS="+status)
    return 0 if ok else 3

if __name__=="__main__":
    assert len(sys.argv)==5
    sys.exit(main(pathlib.Path(sys.argv[1]),pathlib.Path(sys.argv[2]),sys.argv[3],sys.argv[4]))
