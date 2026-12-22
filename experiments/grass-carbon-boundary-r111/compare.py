import hashlib,json,os,re,sys
from pathlib import Path
PARENT="0127a0eb063280737daaf1e87a01fd62d4c0063a"
LABELS=["f0-spring","f0-summer","wild300-wet","wild450-grass"]
HORIZON=18;DAY=9600
sha=lambda b:hashlib.sha256(b).hexdigest()
def out(p,path):
    Path(path).write_text(json.dumps(p,sort_keys=True,indent=2)+"\n")
    print(json.dumps(p,sort_keys=True))
def line(p,key):
    s=p.read_text();assert s.count("test result: ok. 1 passed; 0 failed;")==1
    a,=re.findall(r"(?m)^(?:test [a-zA-Z0-9_:]+ \.\.\. )?"+key+r" (\{[^\n]+\})$",s)
    return json.loads(a)
def checks(o):
    a,b=o["events"],o["energy"];n=o["persist"];w,h=o["w"],o["h"]
    assert len(a)==len(b)==5 and min(a)>=n>=0 and min(b)>=0
    assert all(z==sorted(z,reverse=True) for z in [a,b])
    assert all(x<=y<=25*x for x,y in zip(a,b))
    d=o["owners"];d0=o["originalOwners"];f=o["days"]
    assert len(d)==len(set(d))<=n and len(d0)==len(set(d0))<=len(d) and set(d0)<=set(d)
    assert len(f)==len(set(f))<=n and len(o["witnesses"])==min(64,n)
    for q in o["witnesses"]:
        assert min(q["source"],q["recipient"])>=0 and max(q["source"],q["recipient"])<w*h
        assert abs(q["source"]-q["recipient"])==h and q["owner"]!=q["other"] and q["owner"] in d
        assert q["stamp"]>0 and q["other_stamp"]>0 and q["stamp"]!=q["other_stamp"]
        assert 77<=q["before"]<=100 and 0<=q["after"]<77 and 0<=q["end"]<77 and 1<=q["paid"]<=25
        assert q["before"]-q["paid"]==q["after"] and q["tick"]//DAY in f
        if q["initial"]:assert q["owner"] in d0
    if not o["enabled"]:assert sum(a)+sum(b)==n==0
def guard(p):
    assert p["noEcologyChange"] and p["noAdditionalSeed"]
    case=p["rows"];m=[(1,1,1,1,1),(1,1,0,0,0),(1,0,0,0,0),(1,1,1,0,0)]
    assert [a["mode"] for a in case]==["two_rooted_distinct","same_stamp","same_owner","shared_root_only"]
    for row,expected in zip(case,m):
        c=row["counts"];checks(c)
        assert row["same"] and row["pairEnergy"]==[[84,36],[72,48]] and len(row["wn"])==2
        assert c["enabled"] and c["events"]==list(expected) and c["energy"]==[12*a for a in expected]
        assert c["persist"]==expected[-1]
if sys.argv[1]=="guard":
    a=line(Path(sys.argv[2]),"R111_GUARD");guard(a);out(a,sys.argv[3]);sys.exit(0)
root=Path(sys.argv[1]); expected={"r111-guard"}|{f"r111-{c}-{a}" for c in LABELS for a in ("off","on")}
assert {q.name for q in root.iterdir()}==expected
def seal(d):
    found={}
    for row in (d/"evidence.sha256").read_text().splitlines():
        q,n=row.split("  ./",1);assert re.fullmatch(r"[A-Za-z0-9_.-]+",n) and ".." not in n and n not in found
        assert q==sha((d/n).read_bytes());found[n]=q
    assert set(found)=={p.name for p in d.iterdir()}-{"evidence.sha256"}
    src=(d/"source").read_text().splitlines()
    assert src[0]==os.environ["GITHUB_SHA"] and src[2]==PARENT
    return src[:3]
g=root/"r111-guard";anchor=seal(g);gdata=line(g/"native.log","R111_GUARD")
assert gdata==json.loads((g/"guard.json").read_text());guard(gdata)
def view(c,k):
    d=root/f"r111-{c}-{k}";assert seal(d)==anchor
    p=line(d/"native.log","R111_CASE");o=json.loads((d/"events.json").read_text())
    assert (p.pop("arm"),p["case"],p["normalAge"],o["enabled"])==(k,c,True,k=="on")
    assert [q["d"] for q in p["days"]]==list(range(HORIZON+1))
    f0=c.startswith("f0")
    assert all(q["wn"]==p["wn"] and re.fullmatch("[0-9a-f]{64}",q["samePhysical"]) and q["original"]==(100 if f0 else 0) for q in p["days"])
    if f0:
        assert (o["w"],o["h"])==(301,17)
    else:
        p["opening"]=m=json.loads((d/"layout.json").read_text())
        expect=("spring",300,"wetland") if c=="wild300-wet" else ("summer",450,"grassland")
        assert (m["startSeason"],m["size"],m["environment"])==expect and m["label"]==c
        assert m["openingTicks"]==p["start"] and m["S"]>0 and [m["W"],m["N"]]==p["wn"]
        assert (o["w"],o["h"])==(m["size"],m["size"])
    checks(o)
    assert all(p["start"]<=a["tick"]<=p["start"]+HORIZON*DAY for a in o["witnesses"])
    if not f0:assert not o["originalOwners"]
    return p,o
data=[]
for c in LABELS:
    (x,_),(y,o)=[view(c,k) for k in ["off","on"]]
    assert x==y
    data.append(dict(case=c,exactStockParity=True,actualDirectionalEnergy=o["energy"],
        actualTransferEvents=o["events"],afterTransportBeforeClimateMarker=o["persist"],
        markedNativeDays=len(o["days"]),distinctOwners=len(o["owners"]),distinctInitialOwners=len(o["originalOwners"]),
        actualStockSeeds=y["days"][-1]["actualSeeds"]))
f0=all(q["distinctInitialOwners"]>=5 and q["markedNativeDays"]>=3 for q in data if q["case"].startswith("f0"))
wild=all(q["distinctOwners"]>=10 and q["markedNativeDays"]>=3 for q in data if q["case"].startswith("wild"))
out(dict(classification="R111_CARBON_BOUNDARY_SCOPE_TO_TEST" if f0 and wild else "R111_CARBON_BOUNDARY_SCOPE_INSUFFICIENT",
   noChangedGrowthOrTrueBirths=True,notCausalReproductionOrPerformance=True,rows=data),sys.argv[2])
