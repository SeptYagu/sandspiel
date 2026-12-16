from collections import Counter
from itertools import product
from pathlib import Path
import json,re,sys
rows={}
for line in Path(sys.argv[1]).read_text().splitlines():
    if not line.startswith("FOUNDER_CONTACT "):
        continue
    r=json.loads(line.split(" ",1)[1])
    k=r["season"],r["seed"],r["noExpiry"]
    assert k not in rows and type(k[-1]) is bool
    assert all(re.fullmatch("[0-9a-f]{64}",r[key]) for key in ("initial","state"))
    assert len(r["fungi"])==len({x["id"] for x in r["fungi"]})==4
    rows[k]=r
assert set(rows)==set(product(range(4),[257,263,269,271,277,281],[False,True]))
for season, off in product(range(4),[False,True]):
    c=Counter()
    near=[0]*6
    far=[0]*6
    deltas=[]
    tails=Counter()
    for k,v in rows.items():
        if k[0]!=season or k[2]!=off:
            continue
        for f in v["fungi"]:
            c["n"]+=1
            assert 0<=f["end"]<=76800 and (not off or f["cause"]!="Expired")
            if f["last"] is None:
                c["neverFed"]+=1
                assert not f["tail"]
                continue
            assert f["last"]<=f["end"] and len(f["tail"])<=3
            if not f["tail"]:
                c["fedButNoAliveSample"]+=1
                continue
            c["sampled"]+=1
            deltas.append(f["tail"][0]["tick"]-f["last"])
            assert 1<=deltas[-1]<=1200
            for i,s in enumerate(f["tail"]):
                assert s["last"]==f["last"]<s["tick"]<f["end"] or (f["cause"]=="censored" and s["tick"]==f["end"])
                assert s["tick"]%1200==0 and s["parts"]>0
                assert 0<=s["hydrated"]<=s["parts"] and 0<=s["above_ice"]<=s["parts"]
                assert sum(s["used_near"]+s["used_far"])==s["used_total"]>0
                assert len(s["used_near"])==len(s["used_far"])==6
                if i:
                    assert s["tick"]-f["tail"][i-1]["tick"]==1200
            x=f["tail"][0]
            c["adjacentReady"]+=bool(x["adj_ready"])
            c["adjacentFrozen"]+=bool(x["adj_frozen"])
            c["readyHistoricallyFedNear"]+=bool(x["used_near"][0])
            c["readyHistoricallyFedFar"]+=bool(x["used_far"][0])
            c["anyHydratedTissue"]+=bool(x["hydrated"])
            c["anyPositiveTempTissue"]+=bool(x["above_ice"])
            c["hydratedNoAdjacentReady"]+=bool(x["hydrated"] and not x["adj_ready"])
            c["neitherReadyNorFrozenAdjacent"]+=not(x["adj_ready"] or x["adj_frozen"])
            c["noHistoricalReady"]+=not(x["used_near"][0] or x["used_far"][0])
            for i in range(6):
                near[i]+=x["used_near"][i]
                far[i]+=x["used_far"][i]
            for s in f["tail"]:
                tails["observations"]+=1
                tails["adjacentReady"]+=bool(s["adj_ready"])
                tails["adjacentFrozen"]+=bool(s["adj_frozen"])
    assert c["n"]==c["sampled"]+c["fedButNoAliveSample"]+c["neverFed"]==24
    print(json.dumps(dict(season=season,noExpiry=off,firstSample=c,tails=tails,
                          maximumGap=max(deltas,default=None),near=near,far=far),sort_keys=True))
