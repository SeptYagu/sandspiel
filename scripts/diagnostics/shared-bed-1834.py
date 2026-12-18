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
if len(sys.argv)==2: assert expected[f"{season}:{off}"]==digest
counts=collections.defaultdict(collections.Counter)
for w in rows:
    for a in w["groups"]:
        origin="parent" if a["src"] in ("head","offspring") else a["src"]
        c=counts[(w["scene"],origin)]; c["all"]+=1
        lo,wet,warm,ok=a["shared"]
        for key,value in [("low",lo),("wet",wet),("warm",warm),("ready",ok),("already_germinated",ok and a["end"]=="Germinated"),("not_germinated",ok and a["end"]!="Germinated"),("otherwise_no_bed",ok and a["first"][1] is None)]:c[key]+=int(value)
print("SHARED_OBS "+json.dumps({"season":season,"off":off,"sha":digest,"counts":{f"{s}:{origin}":dict(c) for (s,origin),c in counts.items()}},sort_keys=True))

events=[json.loads(x[len("SHARED_EVENTS "):]) for x in src.read_text().splitlines() if x.startswith("SHARED_EVENTS ")]
assert len(events)==18
for sc in range(3):
    stage=[w for w in rows if w["scene"]==sc]
    c=collections.Counter()
    for w in stage:
        for a in w["groups"]:
            if a["src"] not in ("offspring","head"):continue
            c["seeds"]+=1;c["germ"]+=int(a["end"]=="Germinated");c["childAlive"]+=int(a["child"] is not None and a["child"][1]==1)
    traces=[w for w in control if w["scene"]==sc]
    life=[[sum(w["life"][j][k] for w in traces) for k in range(6)] for j in range(7)]
    ev=[sum(w["v"][k] for w in events if w["scene"]==sc) for k in range(7)]
    print("SHARED_MATRIX "+json.dumps(dict(arm="active" if len(sys.argv)>2 else "stock",season=season,off=off,scene=sc,ecology=c,life=life,events=ev),separators=(",",":")))
