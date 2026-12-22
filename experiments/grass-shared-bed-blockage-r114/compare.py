import hashlib,json,os,re,sys
from collections import Counter
from pathlib import Path
D=9600
PARENT="0127a0eb063280737daaf1e87a01fd62d4c0063a"
CASES={"meadow300-spring":(300,"spring","grassland"),
       "wet300-summer":(300,"summer","wetland"),
       "meadow450-autumn":(450,"autumn","grassland"),
       "wet450-spring":(450,"spring","wetland")}
GUARD=["possible","possible-organic","dry-organic","no-bed","no-mineral","side-hazard","too-deep","frozen","old-upper-open"]
sha=lambda b:hashlib.sha256(b).hexdigest()
def save(v,f):
    Path(f).write_text(json.dumps(v,sort_keys=True,indent=2)+"\n")
    print(json.dumps(v,sort_keys=True))
def parse(f,k):
    s=f.read_text()
    assert s.count("test result: ok. 1 passed; 0 failed;")==1
    a,=re.findall(r"(?m)^(?:test [a-zA-Z0-9_:]+ \.\.\. )?"+k+r" ([^\n]+)$",s)
    return json.loads(a)
def check_guard(s):
    assert [r["label"] for r in s]==GUARD
    for u in s:
        label=u["label"]; rows=u["observed"]; positive=label in {"possible","possible-organic"}
        assert u["byteExact"] is True and len(u["actualLedger"])==2
        assert rows["possibleDistinct"]==len(rows["rows"])==int(positive)
        assert rows["visits"]==rows["blockedDistinct"]==int(label!="old-upper-open")
        if positive:
            x,=rows["rows"]; side,other=x["sides"]
            assert x["id"]>=0 and side is not None and other is None and side!=x["host"]
            assert x["stockEnd"] is None and x["stockChild"] is None
    return s
if sys.argv[1]=="guard":
    save(check_guard(parse(Path(sys.argv[2]),"R114_GUARD")),sys.argv[3])
    sys.exit(0)
w=Path(sys.argv[1])
exp={f"r114-{c}-{a}" for c in CASES for a in ["off","on"]}|{"r114-guard"}
assert {i.name for i in w.iterdir()}==exp
def authenticate(p):
    checks={}
    for r in (p/"evidence.sha256").read_text().splitlines():
        h,k=r.split("  ./",1);assert re.fullmatch("[A-Za-z0-9_.-]+",k) and ".." not in k and k not in checks
        assert h==sha((p/k).read_bytes());checks[k]=h
    assert set(checks)=={f.name for f in p.iterdir()}-{"evidence.sha256"}
    u=(p/"source").read_text().splitlines()
    assert u[0]==os.environ["GITHUB_SHA"] and u[2]==PARENT
    return u[:3]
p=w/"r114-guard";ref=authenticate(p);g=check_guard(parse(p/"native.log","R114_GUARD"))
assert g==json.loads((p/"guard.json").read_text())
def field(c,k):
    p=w/f"r114-{c}-{k}";assert authenticate(p)==ref
    r=parse(p/"native.log","R114_CASE"); a=json.loads((p/"events.json").read_text())
    b=json.loads((p/"layout.json").read_text())
    assert r==dict(arm=k,case=c,initial=a["days"][0]["state"])
    assert (a["case"],a["arm"])==(c,k)
    assert b==a["layout"] and b["label"]==c and (b["size"],b["startSeason"],b["environment"])==CASES[c]
    start=a["initialTick"]; wn=a["initialWN"]; assert start==b["openingTicks"] and wn==[b["W"],b["N"]]
    days=a["days"];assert [t["d"] for t in days]==list(range(22))
    assert all(t["tick"]==start+t["d"]*D and t["wn"]==wn for t in days)
    e=a["evidence"]; rows=e["rows"]
    assert len(rows)==len({r["id"] for r in rows})==e["possibleDistinct"]<=e["blockedDistinct"]<=e["visits"]
    assert sum(r["visits"] for r in rows)<=e["visits"]
    for r in rows:
        n=b["size"];host=r["host"]
        assert start<=r["first"]<=r["last"]<=start+21*D and type(r["arrival"]) is bool and 0<host<n*n-1
        assert len(r["sides"])==2 and any(i is not None for i in r["sides"])
        for c,i in enumerate(r["sides"]):
            if i is not None:assert i==host+(-n if c==0 else n) and 0<=i<n*n
        end,child,p7=[r[x] for x in ("stockEnd","stockChild","stockDaySeven")]
        assert end is None or r["first"]<=end[0]<=start+21*D
        if child is not None:
            assert end is not None and end[1]=="Germinated" and [child[0]>r["id"],child[1]==end[0]]==[True,True]
        if p7 is not None:
            assert child is not None and len(p7)==2 and p7[0] is True and type(p7[1]) is bool
    if k=="off":assert e==dict(visits=0,blockedDistinct=0,possibleDistinct=0,rows=[])
    return a
out=[]
for c in CASES:
    a,b=[field(c,k) for k in ["off","on"]]
    assert a["days"]==b["days"] and a["layout"]==b["layout"] and a["initialWN"]==b["initialWN"] and a["initialTick"]==b["initialTick"]
    scope=[r for r in b["evidence"]["rows"] if r["first"]<=b["initialTick"]+14*D]
    fate=Counter()
    for r in scope:
        end=r["stockEnd"]
        if end is not None and end[0]<=r["first"]+7*D:
            fate[end[1]]+=1
        else:fate["stillLivingOrUnfinishedBySeven"]+=1
    loss=len(scope)-fate["Germinated"]-fate["stillLivingOrUnfinishedBySeven"]
    beds=sorted({j for r in scope for j in r["sides"] if j is not None})
    out.append(dict(case=c,size=CASES[c][0],initialWN=b["initialWN"],checkpoints=len(a["days"]),
      blockedSameBodies=b["evidence"]["blockedDistinct"],allEligibleSameBodies=b["evidence"]["possibleDistinct"],
      fullFollowUpDistinct=len(scope),actualStockTerminalNoGermWithinSeven=loss,sidesMeasuredAsActualIndependentBeds=len(beds),
      stockFatesWithinSeven=fate,stockSameOwnerRooted7=sum(r["stockDaySeven"] is not None for r in scope),
      stockSameOwnerEdible7=sum(r["stockDaySeven"] is not None and r["stockDaySeven"][1] for r in scope),
      positiveForIndependentGuard=len(scope)>=10 and loss>=3))
adequate={r["size"] for r in out if r["positiveForIndependentGuard"]}=={300,450}
save(dict(classification="R114_STOCK_EXIT_SCOPE_FOR_FUTURE_CONTROL" if adequate else "R114_INSUFFICIENT_DIRECT_EXIT_SCOPE",
          notCandidateNotReleaseNotNewSeeds=True,rows=out),sys.argv[2])
