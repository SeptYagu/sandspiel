import hashlib
import json
import os
import re
import sys
from pathlib import Path
from statistics import mean

DAY = 9600
SHA = re.compile(r"[a-f0-9]{64}")
CASES = ("m300-spring","m450-summer","m300-autumn","m450-winter")
ARMS = ("unlit","stock","ash")
BASE = "61683be02216b2d00d6deaad335c28002828450e"
NATIVE = re.compile(r'(?m)^(?:test [a-zA-Z0-9_:]+ \.\.\. )?R191_FIELD (\{[^\n]+\})$')
proof = Path(sys.argv[1])
assert set(x.name for x in proof.iterdir())=={"r191-guard",*(f"r191-{c}-{a}" for c in CASES for a in ARMS)}

def open_archive(d, keys):
    assert set(p.name for p in d.iterdir())==keys|{"evidence.sha256"}
    files=set()
    for line in (d/"evidence.sha256").read_text().splitlines():
        digest,name=line.split("  ./")
        assert name in keys and name not in files and SHA.fullmatch(digest)
        assert hashlib.sha256((d/name).read_bytes()).hexdigest()==digest
        files.add(name)
    assert files==keys
    source=(d/"source").read_text().splitlines()
    assert source[0]==os.environ["GITHUB_SHA"] and len(source)==3 and source[2]==BASE
    assert hashlib.sha256((d/"Cargo.lock").read_bytes()).hexdigest()=="d9da96469540b2ca4a8849c567ef226e497addfd6c091976cdddef195b525dff"
    assert (d/"rustc.txt").read_text().strip()=="rustc 1.100.1 (20ddd0171 2026-11-25)"
    assert (d/"native.log").read_text().count("test result: ok. 1 passed; 0 failed;")==1
    return source,(d/"allow").read_bytes()

anchor,allow=open_archive(proof/"r191-guard",{"allow","source","native.log","guard.json","Cargo.lock","rustc.txt"})
assert hashlib.sha256((proof/"r191-guard"/"guard.json").read_bytes()).hexdigest()=="20f499ea01ca833cc28b6cc445e6c251bc9569520da161fddcd02a565b59ad93"
guard=json.loads((proof/"r191-guard"/"guard.json").read_bytes())
assert guard["physicalGuardOnly"] and len(guard["cases"])==7

def read(c,a):
    d=proof/f"r191-{c}-{a}"
    assert open_archive(d,{"allow","source","native.log","trajectory.json","layout.json","Cargo.lock","rustc.txt"})==(anchor,allow)
    r=json.loads((d/"trajectory.json").read_text())
    assert (r["case"],r["arm"])==(c,a)
    assert r["layout"]==json.loads((d/"layout.json").read_text())
    for k in ("finalState","opening","pre","authored"):
        assert SHA.fullmatch(r[k])
    main=re.findall(NATIVE,(d/"native.log").read_text())
    assert len(main)==1
    assert json.loads(main[0])=={"case":c,"arm":a,"counts":r["daily"][42],"rawDailyAndEvents":True}
    assert [b["day"] for b in r["daily"]]==list(range(43))
    sites=r["sites"]
    assert len(sites)<=10 and all(b[0]-a[0]>=15 for a,b in zip(sites,sites[1:]))
    where={(a,b-3) for a,b,_,_ in sites}
    assert len(where)==len(sites)
    w,n=r["postInputWN"]
    iw,imm=r["preWN"]
    assert w==iw and n-imm==len(sites)*4
    burned=set()
    for event in r["actualBurns"]:
        at,x,y,paid=[event[k] for k in ("tick","x","y","actualRetainedN")]
        assert (x,y) in where and (x,y) not in burned and at>=r["before"]
        burned.add((x,y))
        assert event["oldWood"]["species"]=="Wood" and event["oldWood"]["rb"]==1
        should=event["actualBelow"]["species"]=="Empty" and event["actualSelectedNeighbor"]!="Lava"
        assert event["matchedOldTrigger"]==should
        assert paid==(4 if a=="ash" and should else 0)
    if a=="unlit":assert not burned
    for row in r["daily"]:
        until=r["before"]+row["day"]*DAY
        actual=[x for x in r["actualBurns"] if x["tick"]<until]
        restored=sum(x["actualRetainedN"] for x in actual)
        assert row["burns"]==len(actual) and row["returned"]==restored
        assert row["n"]+4*len(actual)==n+restored and row["w"]==w
        assert row["actualOriginalParentTrueBirths"]<=row["trueBirths"]
    local={x[1] for x in r["nearActualGerm"]}
    assert len(local)==len(r["nearActualGerm"])
    for at,seed,spot,material,pw,pn in r["nearActualGerm"]:
        assert at>=r["before"] and material in (22,23) and pw in (0,1) and pn in (0,1)
        assert any(abs(spot//r["layout"]["size"]-a)<=9 and abs(spot%r["layout"]["size"]-b)<=7 for a,b,_,_ in sites)
    links=r["nearGermLineage"]
    assert len(links)==len(local) and {v[0] for v in links}==local
    linked={seed:(child,born,sprouted,group,parent) for seed,child,born,sprouted,group,parent in links}
    assert len({v[0] for v in linked.values()})==len(local)
    for at,seed,_,_,_,_ in r["nearActualGerm"]:
        child,born,sprouted,group,parent=linked[seed]
        assert child!=seed and born<=sprouted==at and group in (0,1,2)
    for prefix in ("whole","near"):
        sets=r[prefix+"7IDs"]
        assert len(sets)==3 and all(len(set(ids))==len(ids) for ids in sets)
        assert [len(ids) for ids in sets]==r["daily"][42][prefix+"7"]
    g=r["nearPostFireBirths7IDs"]
    assert len(set(g))==len(g)==r["daily"][42]["nearPostFireBirths7"]
    assert set(g)<=set(r["near7IDs"][1])
    for stage,group in enumerate(r["near7IDs"]):
        assert set(group)<={v[0] for v in linked.values() if v[3]==stage}
    assert set(g)<={v[0] for v in linked.values() if v[3]==1 and v[1]>=r["before"] and v[4] in r["oldGrassRoster"]}
    assert len(r["oldGrassRoster"])==len(set(r["oldGrassRoster"]))==len(r["oldGrassLifetimes"])
    return r

def week(d,k,f):
    q=d[k[0]:k[1]+1]
    return f(q)

def totals(r,k):
    d=r["daily"]; l,h=k
    # Inclusive daily observations 22..28 and 29..35. Meal deltas
    # count exactly the 7 intervals ending at those observations.
    plant=week(d,k,lambda q:mean(x["plant"] for x in q))
    fungus=week(d,k,lambda q:mean(x["fungus"] for x in q))
    food=week(d,k,lambda q:mean(x["food"][1] for x in q))
    nearby=week(d,k,lambda q:mean(x["food"][2] for x in q))
    nearby_f=week(d,k,lambda q:mean(x["food"][3] for x in q))
    mite=week(d,k,lambda q:mean(x["mite"] for x in q))
    meals=[[a-b for a,b in zip(d[h]["meals"][scope],d[l-1]["meals"][scope])] for scope in (0,1)]
    return dict(plant=plant,fungus=fungus,food=food,nearby=nearby,nearbyFungi=nearby_f,mite=mite,meals=meals)

def below(old,new,absolute):
    return old-new>max(absolute,old*.10)

findings=[]
for c in CASES:
    unlit,s,t=(read(c,a) for a in ARMS)
    for key in ("layout","opening","pre","before","sites","postInputWN","preWN","oldGrassRoster"):
        assert unlit[key]==s[key]==t[key],(c,key)
    assert s["authored"]==t["authored"]
    assert len(unlit["oldGrassLifetimes"])==len(s["oldGrassLifetimes"])==len(t["oldGrassLifetimes"])
    exact_counterfactual=t["authored"]==s["authored"]
    for r in (unlit,s,t):
        assert len(r["daily"])==43
    paid=sum(e["actualRetainedN"]==4 for e in t["actualBurns"])
    if paid==0:assert {k:v for k,v in s.items() if k!="arm"}=={k:v for k,v in t.items() if k!="arm"}
    st={k:[totals(r,k) for r in (unlit,s,t)] for k in ((22,28),(29,35))}
    harm=[]
    for window,(_,old,new) in st.items():
        for metric in ("plant","fungus","food","nearby","nearbyFungi","mite"):
            if below(old[metric],new[metric],3): harm.append([*window,metric,old[metric],new[metric]])
        for scope in (0,1):
            for kind in (0,1,2,3,5):
                x,y=old["meals"][scope][kind],new["meals"][scope][kind]
                if below(x,y,4): harm.append([*window,f"meal{scope}:{kind}",x,y])
    old,new=s["daily"][42],t["daily"][42]
    for k in ("trueBirths","actualOriginalParentTrueBirths","miteBirths"):
        if below(old[k],new[k],2):harm.append([k,old[k],new[k]])
    for k in ("whole7","near7"):
        for j in (0,1):
            if old[k][j]>new[k][j]:harm.append([k,j,old[k][j],new[k][j]])
    short=[sum(row[0] for row in r["oldGrassLifetimes"]) for r in (unlit,s,t)]
    short_n=len(s["oldGrassLifetimes"])
    if short_n and below(short[1],short[2],short_n*DAY):harm.append(["observedOldGrassDays",short[1]/DAY,short[2]/DAY,short_n])
    # Output does not require fire to help compared to no ignition; it
    # requires verified improved recovery over matched burning stock.
    real_near_help=sum(new["near7"][:2])>sum(old["near7"][:2])
    real_seed_offspring=new["nearPostFireBirths7"]>old["nearPostFireBirths7"]
    feeding=[sum(sum(arms[j]["meals"][0][:4]) for arms in st.values()) for j in (1,2)]
    admission=paid>=4 and real_near_help and real_seed_offspring and min(feeding)>0 and not harm
    findings.append({"case":c,"freshSites":len(s["sites"]),"burns":[len(r["actualBurns"]) for r in (unlit,s,t)],
       "paid":paid,"realOriginalPostFireTrueSeeds":[r["daily"][42]["actualOriginalParentTrueBirths"] for r in (unlit,s,t)],"actualLateMiteMealsStockAsh":feeding,"identicalAuthoredFire":exact_counterfactual,"harm":harm,"qualifying":admission,
       "coldOpens":s["layout"]["absoluteDay"],"burnSeasonIndex":((s["layout"]["absoluteDay"]+7)%40)//10,
       "near7":[r["daily"][42]["near7"] for r in (unlit,s,t)],
       "nearPostFireBirths7":[r["daily"][42]["nearPostFireBirths7"] for r in (unlit,s,t)],
       "whole7":[r["daily"][42]["whole7"] for r in (unlit,s,t)],
       "trueSeeds":[r["daily"][42]["trueBirths"] for r in (unlit,s,t)],
       "viableSites":[[r["daily"][j]["viableSites"] for j in (0,1,7,14,28,35)] for r in (unlit,s,t)],
       "bareSites":[[r["daily"][j]["bareSites"] for j in (0,1,7,14,28,35)] for r in (unlit,s,t)],
       "oldGrassObservedTicks":short,"oldGrassDenominator":short_n,"weeks":{f"{i}-{j}":v for (i,j),v in st.items()}})
qualifying=[item for item in findings if item["qualifying"]]
admitted=not any(item["harm"] for item in findings) and {x["case"][:4] for x in qualifying}=={"m300","m450"}
result={"classification":"R191_FALLING_RESIDUE_CROP_RECOVERY_ADMITTED" if admitted else "R191_FALLING_RESIDUE_NO_FIELD_ADMISSION",
        "armOrder":ARMS,"provenance":anchor,"caseResults":findings,
        "scope":"authored simulated fire above previously empty actual game shafts; no inferred molecule identity; no product and no ordinary grass reproduction admission"}
Path(sys.argv[2]).write_text(json.dumps(result,sort_keys=True,indent=2)+"\n")
print(json.dumps(result,sort_keys=True))
