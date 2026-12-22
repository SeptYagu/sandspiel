from pathlib import Path
from hashlib import sha256
from statistics import mean
import json, os, sys
BASE="0127a0eb063280737daaf1e87a01fd62d4c0063a"
LOCK="d9da96469540b2ca4a8849c567ef226e497addfd6c091976cdddef195b525dff"
CASES={"g300-s":(300,0),"w300-a":(300,20),"g450-a":(450,20),"w450-u":(450,10)}
DIRECTIONS=(-1,1)
D=Path(sys.argv[1]);O=Path(sys.argv[2]);T=9600;CUT=35
h=lambda b:sha256(b).hexdigest()
def read(p):return json.loads(p.read_bytes())
def checked(d):
    m={}
    for line in (d/"evidence.sha256").read_text().splitlines():
        digest,name=line.split("  ",1)
        p=d/name
        assert p.resolve().is_relative_to(d.resolve()) and not p.is_symlink() and ".." not in Path(name).parts and p not in m
        assert h(p.read_bytes())==digest
        m[p]=digest
    assert set(m)=={p for p in d.rglob("*") if p.is_file() and p.name!="evidence.sha256"}
    exact=(d/"source").read_text().splitlines()
    assert len(exact)==3 and exact[0]==os.environ["GITHUB_SHA"] and len(exact[1])==40 and exact[2]==BASE
    assert h((d/"Cargo.lock").read_bytes())==LOCK and (d/"rustc.txt").read_text().strip()=="rustc 1.100.1 (20ddd0171 2026-11-25)"
    return exact,h((d/"evidence.sha256").read_bytes())
G=D/"r134-guard";src,guard=checked(G);rows=read(G/"guard.json")
cases=("right","left","calm","wall-side","wall-landing","supported","water","tree","porous","edge")
assert tuple(x["case"] for x in rows)==cases
for x,dx in zip(rows[:2],(1,-1)):
    assert abs(x["vx"])>=5 and x["vx"]*dx>0 and x["actualBedPaid"]==[1,1] and x["movementNoRng"] and x["original"]!=x["actualChild"]
    assert x["sameBirth"]>0 and x["src"][0]==x["stock"][0] and x["src"][1]+1==x["stock"][1]==x["moved"][1]
    assert x["moved"][0]==x["src"][0]+dx and len(x["closedWN"])==2 and min(x["closedWN"])>0
assert all(len(x["exactState"])==64 for x in rows[2:]) and rows[2]["vx"]==0
assert {p.name for p in D.iterdir()}=={"r134-guard"}|{f"r134-world-{c}-{arm}" for c in CASES for arm in ("stock","drift")}
def summarize(p,label,arm,n,day0):
    s,m=checked(p);assert s==src
    r=read(p/"native.json");op=r["opening"];start=op["openingTick"]
    assert r["label"]==op["label"]==label and r["arm"]==arm and r["normalAges"] is True and op==read(p/"opening.json")
    assert (op["n"],start,r["start"])==(n,day0*T,day0*T) and op["Water"]>0
    days=r["days"];assert len(days)==43 and len(r["roster"])==op["Seed"]
    prior=[0]*6
    for i,x in enumerate(days):
        assert x["day"]==i and x["tick"]==start+i*T and len(x["state"])==64 and len(x["rng"])==3
        assert x["budget"]==[op["W"],op["N"]]==[sum(x["water"]),sum(x["mineral"])]
        assert len(x["actualMeals"])==len(prior)==6 and all(a>=b for a,b in zip(x["actualMeals"],prior))
        prior=x["actualMeals"]
    sites={}
    for x in r["firstContacts"]:
        a,b=x["src"],x["dst"]
        dx=x["dx"];v=x["vx"]
        assert 0<=a<n*n and 0<=b<n*n and b//n-a//n==dx and b%n==a%n+1
        assert dx in DIRECTIONS and abs(v)>=5 and v*dx>0 and x["owner"] not in sites
        assert start<=x["birth"]<=x["tick"]<=start+42*T
        sites[x["owner"]]=x
    v,z=r["encounterByDirection"],r["actualMovesByDirection"]
    assert len(v)==len(z)==2 and sum(v)>=len(sites)
    assert z==([0,0] if arm=="stock" else v)
    d0=r["durable"];assert len(d0)==len({x[0] for x in d0})==len({x[1] for x in d0})
    assert all(start<x[2]<=start+CUT*T and 7*T<=x[3]-x[2]<8*T for x in d0)
    trace=r["sameDriftSeedRooted7"];assert len(trace)==len({x[0] for x in trace})==len({x[1] for x in trace})
    for child,seed,hit,born,tick,edible,real,family in trace:
        assert seed in sites and sites[seed]["tick"]==hit<=born and real==sites[seed]["natural_parent"]
        assert start<born<=start+CUT*T and 7*T<=tick-born<8*T
        if family: assert [child,seed,born,tick,edible] in d0 and real
    actual_ids={x[0] for x in r["actualOriginalFamilies"]}
    assert len(actual_ids)==len(r["actualOriginalFamilies"])
    aggregate=lambda k:sum(x[k] for x in days[28:36])
    last=days[CUT];weekstart=days[28];late_meal=[a-b for a,b in zip(last["actualMeals"],weekstart["actualMeals"])]
    # Original IDs that survive to observation contribute identical restricted follow-up.
    lifespan=None if not actual_ids else mean((min(end[0],start+CUT*T) if end is not None else start+CUT*T)-b
        for _,p,b,end in r["actualOriginalFamilies"])
    return r,m,dict(firstDistinctBeforeCut=sum(x["tick"]<=start+CUT*T for x in sites.values()), physicalMoves=z,
        firstByDirection={str(k):sum(x["dx"]==k for x in sites.values()) for k in DIRECTIONS},
        earlierWindPathRootEdible7=sum(x[5] and x[6] for x in trace),
        earlierWindPathOpeningFamilyRootEdible7=sum(x[5] and x[7] for x in trace),
        day4=len(r["rootedOpening4"]),same12=len(r["sameRootEdible12"]),seeds=last["seed"],
        roots7=len(d0),edible7=sum(x[4] for x in d0),lateFoliage=aggregate("foliage"),
        lateFungus=aggregate("fungi"),mites=aggregate("mites"),offspring=last["miteOffspring"],fungalBirths=last["fungalOffspring"],
        lateMeal=late_meal,initialSeedLineagePlants=len(actual_ids),ordinaryDurationLowerBound=lifespan)
def guard_ratio(stock,cand):
    return cand>=stock-1 or 5*cand>=4*stock
out=[]
for c,(n,d) in CASES.items():
    a,ha,base=summarize(D/f"r134-world-{c}-stock",c,"stock",n,d)
    b,hb,new=summarize(D/f"r134-world-{c}-drift",c,"drift",n,d)
    assert a["opening"]==b["opening"] and a["roster"]==b["roster"] and a["days"][0]==b["days"][0]
    keys=["day4","same12","seeds","roots7","edible7","lateFoliage","lateFungus","mites","offspring","fungalBirths","initialSeedLineagePlants"]
    harms=[k for k in keys if not guard_ratio(base[k],new[k])]
    for k,(old,newv) in enumerate(zip(base["lateMeal"],new["lateMeal"])):
        if not guard_ratio(old,newv):harms.append(f"realLateMeal#{k}")
    for first,last in ((0,7),(7,14),(14,21),(21,28),(28,35)):
        for k in range(6):
            ob=a["days"][last]["actualMeals"][k]-a["days"][first]["actualMeals"][k]
            nb=b["days"][last]["actualMeals"][k]-b["days"][first]["actualMeals"][k]
            if not guard_ratio(ob,nb):harms.append(f"realMealWeek{last//7}#{k}")
    if base["ordinaryDurationLowerBound"] is not None and (new["ordinaryDurationLowerBound"] is None or
       5*new["ordinaryDurationLowerBound"]<4*base["ordinaryDurationLowerBound"]):harms.append("originalNormalRestrictedDuration")
    exposed=(base["firstDistinctBeforeCut"]>=5 and new["firstDistinctBeforeCut"]>=5)
    benefit=(exposed and new["earlierWindPathOpeningFamilyRootEdible7"]>=1
      and new["edible7"]>base["edible7"] and new["seeds"]>=base["seeds"] and not harms)
    if sum(new["physicalMoves"])==0:assert a["days"]==b["days"]
    out.append(dict(case=c,size=n,stock=base,candidate=new,exposure=exposed,positive=benefit,harms=harms,archives=[ha,hb]))
for_status=[x for x in out if x["positive"]]
passed={x["size"] for x in for_status}=={300,450} and not any(x["harms"] for x in out)
result=dict(source=src,guard=guard,matched=out,
 status="R134_ADMIT_INDEPENDENT_FOUNDER_AND_RELEASE_REGRESSION" if passed else "R134_NO_ORDINARY_NET_GAIN")
O.write_text(json.dumps(result,indent=2,sort_keys=True)+"\n")
print(result["status"])
sys.exit(0 if passed else 2)

