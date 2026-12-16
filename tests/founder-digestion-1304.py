"""Check the matching matrix and report direct feeding, not inferred food proximity."""
from collections import Counter
from itertools import product
from pathlib import Path
import json,re,sys
prefix="FOUNDER_DIGESTION "
rows={}
for line in Path(sys.argv[1]).read_text().splitlines():
    if not line.startswith(prefix):
        continue
    r=json.loads(line[len(prefix):])
    key=r["season"],r["seed"],r["noExpiry"]
    assert type(key[-1]) is bool and key not in rows and re.fullmatch("[0-9a-f]{64}",r["state"])
    assert len(r["fungi"])==len({x["id"] for x in r["fungi"]})==4
    rows[key]=r
assert set(rows)==set(product(range(4),[257,263,269,271,277,281],[False,True]))
for season,off in product(range(4),[False,True]):
    found=[f for k,r in rows.items() if k[0]==season and k[2]==off for f in r["fungi"]]
    assert len(found)==24 and all(f["cause"]!="Expired" or not off for f in found)
    def aggregate(window):
        sums={t:Counter() for t in ("wood","litter")}
        anybody=Counter()
        for f in found:
            seen=set()
            for d in f["days"]:
                assert 0<=d["day"]<=8 and d["day"] not in seen
                seen.add(d["day"])
            for t,offer,lim in [("wood",26,1),("litter",8,4)]:
                selected=[d[t] for d in f["days"] if d["day"] in window]
                for x in selected:
                    assert x["gained"]+x["lost"]==offer*x["count"]
                    assert 0<=x["full_waste"]<=x["count"] and x["full_waste"]*offer<=x["lost"]
                    assert 0<=x["substrate_cost"]<=lim*x["count"]
                    sums[t].update(x)
                anybody[(t,"fed")]+=any(x["count"]>0 for x in selected)
                anybody[(t,"capped")]+=any(x["lost"]>0 for x in selected)
        return {t:dict(sums[t],foundersFed=anybody[t,"fed"],foundersCapped=anybody[t,"capped"]) for t in sums}
    print(json.dumps(dict(season=season,noExpiry=off,founders=len(found),outcomes=Counter(f["cause"] for f in found),
                          firstDay=aggregate(range(1)),afterFirstDay=aggregate(range(1,9))),sort_keys=True))
