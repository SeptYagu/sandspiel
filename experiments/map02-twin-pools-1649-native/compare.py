#!/usr/bin/env python3
"""Evidence-only grading. No state restore, synthetic births or outcome-derived filtering."""
import collections
import hashlib
import json
import pathlib
import re
import sys

ARMS = ("v1", "v1match", "v2match", "v2")
SIZES = (300, 450)
LABELS = [f"{n}-{i}" for n in SIZES for i in range(1, 7)]
DAYS = 35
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
        return end - row["birth"], "right_censored_live_at_day35"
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
    expected = {"meta.txt", "layout.json", "setup.log"} | {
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
    assert m["arm"] == arm and m["positions"] == layout["seedPositions"][arm] and m["roster"]==list(ARMS)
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
    assert days[0]["bites"] == [0]*6 and days[0]["seeds"]==m["seeds"] and days[0]["locally_stockborn_seeds"]==0
    if arm.startswith("v2"):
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
    return {"start_state":{"rng":top["random"],"weather":top["weather"],"water_parts":top["water_parts"],
             "stats":top["stats"],"age_normal":top["age_normal"],"start":t0},
             "opened":opened_cell,"heat":opened_heat,"terminal":state,"g1":dur(r for r in plants.values() if r["g"]==1),
             "g2":dur(r for r in plants.values() if r["g"]==2),"initial_seeds":count[0],
             "real_new_seeds_by_g1":count[1],"real_new_seeds_by_g2":count[2],
             "seed_fates":dict(collections.Counter(e["seed_end"][1] if e["seed_end"] else "right_censored" for e in emitted.values())),
             "weeks":[week(i) for i in range(1,6)],"fauna":fstats,"independent_pond_days_first14":pond_days,
             "days":[[x["ponds"],x["independent_ponds"]] for x in days]}

def severe(a,b,minimum,floor):
    return a>=minimum and b*100<floor*a

def condition(a,b):
    harm=[]
    for who in ("g1","g2"):
        for prop in ("durable_root7","durable_edible7"):
            if severe(a[who][prop],b[who][prop],4,67):harm.append(f"{who}-{prop}")
    if severe(a["real_new_seeds_by_g1"],b["real_new_seeds_by_g1"],15,75):harm.append("direct-physical-seeds")
    for w in (3,4):
        for v,mi,floor in (("edible_leaf_tiles_sum",24,75),("grass_leaf_bites",12,67),
                            ("fungus_days",3,60),("fungus_occupancy",12,60)):
            if severe(a["weeks"][w][v],b["weeks"][w][v],mi,floor):harm.append(f"week{w+1}-{v}")
    for kind,limit,minn in ((str(MITE),67,8),(str(FUNGUS),60,8)):
        if severe(a["fauna"][kind]["direct_1d"],b["fauna"][kind]["direct_1d"],minn,limit):
            harm.append(f"persisting-direct-fauna-{kind}")
    # A game ecology benefit needs real descendants, not extra opening seeds,
    # seed-only meals, immigrant foliage or a one-day cover coincidence.
    a_food=sum(w["edible_leaf_tiles_sum"] for w in a["weeks"][3:])
    b_food=sum(w["edible_leaf_tiles_sum"] for w in b["weeks"][3:])
    gain=b["g2"]["durable_edible7"]>=a["g2"]["durable_edible7"]+1 and b["real_new_seeds_by_g1"]>=a["real_new_seeds_by_g1"] and b_food>=a_food
    return {"material_harms":harm,"actual_successor_gain":gain,
        "binned_opening_seed_germinations":[a["g1"]["germinated"],b["g1"]["germinated"]],
        "real_g1_offspring_seeds":[a["real_new_seeds_by_g1"],b["real_new_seeds_by_g1"]],
        "rooted_edible_successors_7":[a["g2"]["durable_edible7"],b["g2"]["durable_edible7"]],
        "late_real_leaf_bites":[[x["grass_leaf_bites"] for x in z["weeks"][3:]] for z in (a,b)],
        "late_real_seed_bites":[[x["grass_seed_bites"] for x in z["weeks"][3:]] for z in (a,b)]}

def compare_case(d,sha,parent,label):
    assert verify_group(d,sha,parent)==label
    layout=json.loads((d/"layout.json").read_text())
    n,i=map(int,label.split("-"))
    assert (layout["n"],layout["label"],layout["fresh"],layout["startDay"]) == (n,label,i>=3,10 if i%2==0 else 0)
    expected_seed=("rw2-baseline-0"+str(i)) if i<=2 else ("terraced-twin-pools-ecology-20261220-holdout-0"+str(i-2))
    assert layout["seed"]==expected_seed and layout["version"]=="map02-native-four-arm-v1"
    assert once((d/"setup.log").read_text(),"TWIN_LAYOUT")["hashes"]==layout["hashes"]
    assert len(layout["common"])==layout["totals"]["seeds"]
    for arm in ("v1match","v2match"):
        assert [[r["x"],-1,*r["raw"]] for r in layout["seedPositions"][arm]] == layout["common"]
    assert all(v[2]==19 for v in layout["common"])
    assert len({v[0] for v in layout["common"]})==len(layout["common"])
    assert layout["hashes"]["v1"]!=layout["hashes"]["v2"] and layout["hashes"]["v1match"]!=layout["hashes"]["v2match"]
    arms={a:load_arm(d,a,layout,label) for a in ARMS}
    for a in ARMS:
        assert arms[a]["start_state"]==arms["v1"]["start_state"]
        for b in ARMS:
            if a!=b and layout["hashes"][a]==layout["hashes"][b]:
                assert {**arms[a]}=={**arms[b]},"same physical start + clock/RNG must yield same terminal state and observations"
    return {"layout":{"n":n,"fresh":layout["fresh"],"startDay":layout["startDay"],"seed":layout["seed"],
                     "W":layout["totals"]["actualWater"],"N":layout["totals"]["actualMineral"],
                     "original_seeds":layout["totals"]["seeds"],"replacements":layout["replacements"]},
         "full":condition(arms["v1"],arms["v2"]),"placement_only":condition(arms["v1"],arms["v1match"]),
         "topology_with_common_planting":condition(arms["v1match"],arms["v2match"]),
         "v2_preview_positions_vs_common":condition(arms["v2match"],arms["v2"]),"arms":arms}

def main(root,out,sha,parent):
    assert set(x.name for x in root.iterdir())=={"map02-native-guard"}|{"map02-native-"+z for z in LABELS}
    gd=root/"map02-native-guard"
    gm=(gd/"meta.txt").read_text().splitlines()
    assert gm[:2]==[sha,parent]
    guard=once((gd/"guard.log").read_text(),"TWIN_GUARD")
    assert guard=={"leaf_bite":1,"seed_bite":1,"rng_and_material_conserved":True,"launched_gameplay":False}
    cases={key:compare_case(root/("map02-native-"+key),sha,parent,key) for key in LABELS}
    scopes={}
    for n in SIZES:
        keys=[k for k in LABELS if k.startswith(str(n)+"-")]
        fresh=[k for k in keys if cases[k]["layout"]["fresh"]]
        no_harm=all(not cases[k][z]["material_harms"] for k in keys for z in ("full","topology_with_common_planting"))
        pond=all(cases[k]["arms"][a]["independent_pond_days_first14"]>=7 for k in fresh for a in ("v2","v2match"))
        votes=[k for k in fresh if cases[k]["full"]["actual_successor_gain"] and cases[k]["topology_with_common_planting"]["actual_successor_gain"]]
        qualifies=no_harm and pond and len(votes)>=3 and {cases[k]["layout"]["startDay"] for k in votes}=={0,10}
        scopes[str(n)]={"no_material_harms_both_primary_contrasts":no_harm,
           "native_two_ponds_at_least_7_first14_days":pond,"independent_sustained_gain_votes":votes,"research_qualifies":qualifies}
    category="MAP02_OPTIONAL_NATIVE_SCOPE" if any(x["research_qualifies"] for x in scopes.values()) else "MAP02_NATIVE_NOT_QUALIFIED"
    out.write_text(json.dumps({"sha":sha,"baseline":parent,"class":category,"scopes":scopes,"cases":cases},ensure_ascii=False,sort_keys=True,indent=2)+"\n")
    for k,v in cases.items():
        print(k,"product",v["full"],"topology-with-common",v["topology_with_common_planting"])
    print("RECEIPT_CLASS="+category)
    return 0 if category=="MAP02_OPTIONAL_NATIVE_SCOPE" else 3

if __name__=="__main__":
    assert len(sys.argv)==5
    sys.exit(main(pathlib.Path(sys.argv[1]),pathlib.Path(sys.argv[2]),sys.argv[3],sys.argv[4]))

