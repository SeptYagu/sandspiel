"""Publish shard-only summaries and certify exact stock trajectories, not hardware acceptance."""
import collections, hashlib, json, sys, pathlib
src=pathlib.Path(sys.argv[1])
rows,control=[],[]
for line in src.read_text().splitlines():
    if line.startswith("SEED_BED "): rows.append(json.loads(line[9:]))
    if line.startswith("ORGANIC_FLOW "): control.append(json.loads(line[13:]))
assert len(rows)==len(control)==18
rows.sort(key=lambda z:(z["seed"],z["scene"]))
control.sort(key=lambda z:(z["seed"],z["scene"]))
season,off=rows[0]["season"],int(rows[0]["off"])
assert len({(w["seed"],w["scene"]) for w in rows})==18
expected={"0:0":"3ee59c30b7e8e2ab8de0dbb0030c84553295a17f07c43d2da32baa668cbb842b","0:1":"8b5d88d247b378cb7e45f26f6fc60d491876966d640fcf5ff0301350791e7ea6","1:0":"798bd69ea1c2a7784481744ac4818fdfe73a764c700c3e1c308ad6cdd527056e","1:1":"37df8ca6b38d427fdec1c2361bf4f4a37639259f7a89ae7c639dcd8897b0ccf4","2:0":"485671aeec1f8ef42f896396552b074d2d1de0767440c77cb2645466651a1bdb","2:1":"52ab3532773c0bd7dacc1be305e036e0dca2ba791c81349c7d8083d66bc8dda1","3:0":"4d9b7a89b16ddf05082f6c56668d10c9d0f0be748af9f529fef25fc27dbc3926","3:1":"185a0366f11ef32e9f5567514fb2076dad3f58584ca3bc198c07aaf3313e3d0c"}
digest=hashlib.sha256(json.dumps(control,sort_keys=True,separators=(",",":")).encode()).hexdigest()
treatment=len(sys.argv)>2 and sys.argv[2]=="thin"
if not treatment: assert expected[f"{season}:{off}"]==digest,(digest,season,off)
counts=collections.defaultdict(collections.Counter)
for w,v in zip(rows,control):
    assert (w["seed"],w["scene"],w["season"],w["off"])==(v["seed"],v["scene"],v["season"],v["noExpiry"])
    assert sum(a["src"] in ("head","offspring") for a in w["groups"])==v["life"][5][3]
    for a in w["groups"]:
        c=counts[(w["scene"],a["src"])]
        c["n"]+=1;c[a["end"]]+=1;c["moved_down"]+=int(a["move"][0]>0);c["moved_up"]+=int(a["move"][1]>0)
        for k,val in zip(("soil","litter","wet","mineral","ready_soil","ready_litter"),a["seen"]): c[k]+=int(val)
        for k,val in zip(("bed","ready","side"),a["first"]):
            if val is not None: c[k]+=1;c[k+"_time"]+=val
        never=a["first"][1] is None
        if never:
            c["never_ready"]+=1
            c["never_ready_with_side"]+=a["first"][2] is not None
            reason=max(range(len(a["g"])),key=a["g"].__getitem__) if any(a["g"]) else -1
            c["dominant_"+str(reason)]+=1
        if a["child"] is not None:
            age,alive=a["child"];c["seedling_d12"]+=alive;c["seedling_observed_1d"]+=int(age>=9600)
            c["seedling_evaluable_1d"]+=int(age>=9600 or not alive)
        if a["end"]=="alive":
            c["alive_age_sum"]+=a["age"];c["normal_remaining_sum"]+=max(0,a["assigned"]-a["age"])
result=[{"season":season,"off":off,"scene":s,"src":k,"v":dict(c)} for (s,k),c in sorted(counts.items())]
for item in result: print("SEED_TOTAL",json.dumps(item,separators=(",",":")))
(src.parent/"summary.json").write_text(json.dumps(result))
print("ARM_HASH" if treatment else "STOCK_MATCH",digest)
cols=[json.loads(x.split(" ",1)[1]) for x in src.read_text().splitlines() if x.startswith("THIN_TRACE ")]
assert len(cols)==18
for col in cols:
    for rec in col["kinds"]:
        assert rec[3]<=rec[2]<=rec[1]<=rec[0]
    assert col["kinds"][1][3]==0
    if not treatment: assert col["kinds"][0][3]==0
    print("TINY_CONTACT",json.dumps([int(treatment),season,off,col["scene"],col["seed"],col["kinds"]],separators=(",",":")))
for w in control:
    print("FOOD_ENDPOINT",json.dumps([int(treatment),season,off,w["scene"],w["seed"],w["life"],w["daily"][-1]],separators=(",",":")))
