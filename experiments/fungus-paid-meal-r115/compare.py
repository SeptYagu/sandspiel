import hashlib,json,os,re,sys
from pathlib import Path
D=9600; END=35
PARENT="0127a0eb063280737daaf1e87a01fd62d4c0063a"
CASES={"wet300-spring":(300,"spring","wetland"),
       "meadow300-autumn":(300,"autumn","grassland"),
       "wet450-summer":(450,"summer","wetland"),
       "meadow450-autumn":(450,"autumn","grassland")}
sha=lambda b:hashlib.sha256(b).hexdigest()
def save(v,f):
    Path(f).write_text(json.dumps(v,sort_keys=True,indent=2)+"\n")
    print(json.dumps(v,sort_keys=True))
def parse(f,k):
    s=f.read_text()
    assert s.count("test result: ok. 1 passed; 0 failed;")==1
    a,=re.findall(r"(?m)^(?:test [a-zA-Z0-9_:]+ \.\.\. )?"+k+r" (\S[^\n]*)$",s)
    return json.loads(a)
def counts(v,k):
    a,b,c,p=v["tallies"]
    assert a>=b>=c>=0 and p<=4*a+4*c
    assert c==b if k=="larger" else c==0
    assert len(v["samples"])==min(64,a)
    for tick,owner,i,j,n,prior,after,e,gain,eligible in v["samples"]:
        assert n==(8 if k=="larger" and eligible else 4)
        assert after==min(prior+n,96) and gain==min(e+2*n,100) and eligible in (0,1)
    f=v["firstOpportunity"]
    assert (f is None)==(b==0)
    assert len(v["ids"])==len({r[0] for r in v["ids"]})<=a
    assert sum(r[6] for r in v["ids"])==v["realPaidLargerOwnerCount"]<=c
    assert sum(r[7] for r in v["ids"])==v["eligibleOwnerCount"]<=b
    assert all(not r[6] or r[7] for r in v["ids"])
def guard(v):
    labels=["positive","dry-litter","near-end","healthy","frozen-litter","no-winning-roll"]
    assert [z["label"] for z in v]==labels
    for z in v:
        label=z["label"];a=z["stock"];b=z["changed"];counts(a,"stock");counts(b,"larger")
        assert z["sameRng"] and len(z["actualLedger"])==2
        hit=int(label in labels[:4]);healthy=int(label=="positive")
        assert a["tallies"]==[hit,healthy,0,4*hit] and b["tallies"]==[hit,healthy,healthy,4*hit+4*healthy]
        if healthy:
            assert a["firstOpportunity"]==b["firstOpportunity"]
            m,n=z["e-progress"];assert [n[0]-m[0],n[1]-m[1]]==[8,4]
        else:
            assert z["e-progress"] is None and not a["firstOpportunity"] and not b["firstOpportunity"]
    return v
if sys.argv[1]=="guard":
    save(guard(parse(Path(sys.argv[2]),"R115_GUARD")),sys.argv[3])
    sys.exit(0)
w=Path(sys.argv[1]);exp={f"r115-{c}-{a}" for c in CASES for a in ("stock","larger")}|{"r115-guard"}
assert {i.name for i in w.iterdir()}==exp
def authenticate(p):
    checks={}
    for r in (p/"evidence.sha256").read_text().splitlines():
        h,k=r.split("  ./",1);assert re.fullmatch("[A-Za-z0-9_.-]+",k) and ".." not in k and k not in checks
        assert h==sha((p/k).read_bytes());checks[k]=h
    assert set(checks)=={f.name for f in p.iterdir()}-{"evidence.sha256"}
    u=(p/"source").read_text().splitlines();assert u[0]==os.environ["GITHUB_SHA"] and u[2]==PARENT
    return u[:3]
p=w/"r115-guard";ref=authenticate(p);g=guard(parse(p/"native.log","R115_GUARD"))
assert g==json.loads((p/"guard.json").read_text())
def field(c,k):
    p=w/f"r115-{c}-{k}";assert authenticate(p)==ref
    r=parse(p/"native.log","R115_CASE");a=json.loads((p/"events.json").read_text())
    b=json.loads((p/"layout.json").read_text())
    assert r==dict(arm=k,case=c,initial=a["days"][0]["state"])
    assert (a["case"],a["arm"],a["normalAge"])==(c,k,True)
    assert b==a["layout"] and b["label"]==c and (b["size"],b["startSeason"],b["environment"])==CASES[c]
    start=a["initialTick"];wn=a["initialWN"];assert start==b["openingTicks"] and wn==[b["W"],b["N"]]
    d=a["days"];assert [v["d"] for v in d]==list(range(END+1))
    assert all(v["t"]==start+v["d"]*D and v["wn"]==wn and len(v["meals"])==6 for v in d)
    q=a["events"];counts(q,k);assert d[-1]["meals"]==q["meals"]
    for id,time,lt,censor,arrival,par,big,possible,ending in q["ids"]:
        assert (ending is None)==censor
        assert time+lt==(d[-1]["t"] if censor else ending[0]) and start<=time<=d[-1]["t"] and lt>=0
    kids=a["trueFungalBirths"];assert len({r[0] for r in kids})==len(kids)
    assert all(0<=r[1]<r[0] and start<=r[2]<=d[-1]["t"] for r in kids)
    durable=a["durable"];assert len({r[0] for r in durable})==len(durable)
    assert all(r[0]>r[1] and start<=r[2]<=d[-1]["t"] and 7*D<=r[3]-r[2]<8*D and type(r[4]) is bool for r in durable)
    return a
def numbers(a):
    d=a["days"]; e=a["events"]
    return dict(earlyFoliage=sum(r["foliage"] for r in d[1:8]),
      lateFoliage=sum(r["foliage"] for r in d[28:36]),lateFungi=sum(r["fungi"] for r in d[28:36]),
      lateMite=sum(r["mites"] for r in d[28:36]),mites=a["trueMiteBirths"],seed=d[-1]["trueGrassSeeds"],
      edible=sum(r[4] for r in a["durable"]),roots=len(a["durable"]),
      fungalBirths=len(a["trueFungalBirths"]),actualFungalEaten=e["meals"][2],
      actualFedFungusPastDay=sum(r[2]>=D for r in e["ids"]),
      paidFungalProgress=e["tallies"][3],eligibleNativeMeals=e["tallies"][1],
      actualLargerMeals=e["tallies"][2],trueDistinctTreated=e["realPaidLargerOwnerCount"])
def hard(x,y,ratio,gap):return x-y>=gap and y<x*ratio
out=[]
for c in CASES:
    a,b=[field(c,k) for k in ["stock","larger"]]
    assert a["layout"]==b["layout"] and a["days"][0]==b["days"][0]
    f=a["events"]["firstOpportunity"]; assert f==b["events"]["firstOpportunity"]
    if f is None:
        assert a["days"]==b["days"] and a["events"]==b["events"] and a["trueFungalBirths"]==b["trueFungalBirths"]
    else:
        assert [r for r in a["days"] if r["t"]<f[0]]==[r for r in b["days"] if r["t"]<f[0]]
    x,y=numbers(a),numbers(b)
    harms=[k for k,r,n in [("earlyFoliage",.90,6),("lateFoliage",.90,6),("seed",.95,5),
        ("edible",.9,2),("roots",.90,2),("mites",.9,6),("lateMite",.85,8),
        ("lateFungi",.85,8),("fungalBirths",.8,2),("actualFungalEaten",.8,4)]
        if hard(x[k],y[k],r,n)]
    weeks=[]
    for lo,hi in [(15,21),(22,28),(29,35)]:
        def pack(a):
            d=a["days"];v=[d[hi]["meals"][i]-d[lo-1]["meals"][i] for i in range(6)]
            assert all(q>=0 for q in v)
            return dict(meals=v,foliage=sum(t["foliage"] for t in d[lo:hi+1]),fungi=sum(t["fungi"] for t in d[lo:hi+1]))
        p,q=[pack(z) for z in [a,b]]
        if hard(p["fungi"],q["fungi"],.8,8):harms.append("weeklyFungus"+str(lo))
        if hard(p["foliage"],q["foliage"],.85,6):harms.append("weeklyFoliage"+str(lo))
        if hard(sum(p["meals"][:2]),sum(q["meals"][:2]),.8,4):harms.append("weeklyRealGrassMeals"+str(lo))
        if hard(p["meals"][2],q["meals"][2],.8,4):harms.append("weeklyRealFungalBites"+str(lo))
        weeks.append(dict(lo=lo,hi=hi,stock=p,changed=q))
    positive=not harms and y["actualLargerMeals"]>=10 and y["trueDistinctTreated"]>=5 and y["actualFedFungusPastDay"]>=x["actualFedFungusPastDay"]+3 and (
      y["fungalBirths"]>=x["fungalBirths"]+1 or y["actualFungalEaten"]>=x["actualFungalEaten"]+4) and y["lateFungi"]>=x["lateFungi"]
    out.append(dict(case=c,size=CASES[c][0],firstCoincidentOpportunity=f,stock=x,changed=y,harms=harms,positive=positive,actualWeekly=weeks))
adequate=not any(r["harms"] for r in out) and {r["size"] for r in out if r["positive"]}=={300,450}
save(dict(classification="R115_FUNGAL_FOOD_ADMITTED_FOR_HOLDOUT" if adequate else "R115_FUNGAL_FOOD_NOT_ADMITTED",
    notReleaseNotTenfoldOrLife120=True,cases=out),sys.argv[2])
