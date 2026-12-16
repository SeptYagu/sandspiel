from collections import Counter
from itertools import product
from pathlib import Path
import json, re, sys

rows={}
for line in Path(sys.argv[1]).read_text().splitlines():
    if not line.startswith("FOUNDER_RESCUE "):
        continue
    row=json.loads(line.split(" ",1)[1])
    k=row["noExpiry"],row["seed"]
    assert k not in rows and row["at"]==3600 and re.fullmatch("[a-f0-9]{64}",row["stateBefore"])
    rows[k]=row
assert set(rows)==set(product([False,True],[257,263,269,271,277,281]))
for off in (False,True):
    worlds=Counter()
    unselected=Counter()
    treated=Counter()
    causes=Counter()
    comparisons=[]
    for (g,seed), row in rows.items():
        if g!=off:
            continue
        plan=row["plan"]
        arms=row["arms"]
        assert [a["arm"] for a in arms]==["baseline","near","sham"]
        worlds["all"]+=1
        worlds["eligible"]+=bool(plan)
        if not plan:
            assert arms[0]["founders"]==arms[1]["founders"]==arms[2]["founders"]
            assert len({x["state"] for x in arms})==1
            assert not any(x["biteAtTarget"] for x in arms)
        else:
            assert len({plan[key] for key in ("near","sham","donor")})==3
            target=[next(f for f in x["founders"] if f["id"]==plan["founder"]) for x in arms]
            assert all(x["species"]=="Fungus" and x["end"]>=3600 for x in target)
            for z,a in zip(target,arms):
                worlds["bite_"+a["arm"]]+=a["biteAtTarget"] is not None
                if a["biteAtTarget"] is not None:
                    assert 3600<=a["biteAtTarget"]<=z["end"]
            comparisons.append({ "seed":seed, "plan":plan,"targetEndTicks":[z["end"] for z in target],"actualBiteTicks":[a["biteAtTarget"] for a in arms] })
        ids=None
        for arm in arms:
            assert re.fullmatch("[a-f0-9]{64}",arm["state"])
            founders=arm["founders"]
            current={(f["id"],f["species"]) for f in founders}
            assert len(current)==len(founders) and sum(s=="Fungus" for _,s in current)==4
            if ids is not None: assert ids==current
            ids=current
            for f in founders:
                assert 0<=f["end"]<=76800 and (not off or f["cause"]!="Expired")
                if f["last"] is not None: assert f["last"]<=f["end"]
                cat=arm["arm"]+":"+f["species"]
                unselected[cat]+=1
                treated[cat]+=f["end"]
                causes[cat+":"+f["cause"]]+=1
    days={k:treated[k]/n/9600 for k,n in unselected.items()}
    print(json.dumps({"noExpiry":off,"worlds":worlds,"averageDaysLowerIfCensored":days,
                       "causes":causes,"matchedFounder":comparisons},sort_keys=True))
