import hashlib,json,os,re,statistics,sys
from pathlib import Path
D=9600
PARENT="0127a0eb063280737daaf1e87a01fd62d4c0063a"
CASES={"f0-spring":(True,19200,None),"f0-autumn":(True,230400,None),
       "grass300-spring":(False,0,300),"wet450-autumn":(False,192000,450)}
OLD_GUARD="28a2cf2056be6a0c8d5ec2feebd0cb048029447472715c1edf5fa2c1ec84aceb"
sha=lambda b:hashlib.sha256(b).hexdigest()
def save(v,f):
    s=json.dumps(v,sort_keys=True,indent=2)+"\n"
    Path(f).write_text(s);print(json.dumps(v,sort_keys=True))
    return sha(s.encode())
def parse(f,k):
    s=f.read_text();assert s.count("test result: ok. 1 passed; 0 failed;")==1
    a,=re.findall(r"(?m)^(?:test [a-zA-Z0-9_:]+ \.\.\. )?"+k+r" (\S[^\n]*)$",s)
    return json.loads(a)
def guard(q):
    assert [r["label"] for r in q]==["low-energy-true-leaf","low-energy-no-draw-win","ordinary-paid-high","one-water","no-mineral","non-rooting-bed","upper-stone","side-plant","mature","frozen-bed","winter-tissue","dark","hazard"]
    for i,r in enumerate(q):
        a,b=r["stock"],r["changed"]
        assert a["possible"]==b["possible"] and len(a["possible"])==int(i<2)
        assert a["actuallyCommitted"]==[] and len(b["actuallyCommitted"])==int(i==0)
        assert r["oldAboveBecamePlant"]==(i==2) and r["newAboveBecamePlant"]==(i in (0,2))
        assert r["identical"]==(i>=2) and r["rngChangedOnlyPotential"]==(i<2)
        assert len(r["wn"])==2
        p=r["physicalPayment"]
        if p is not None:
            row,=b["actuallyCommitted"]
            assert i==0 and row==b["possible"][0] and row[1]==p["sameRealOwner"] and row[2]==row[3]+1
            assert row[4]==p["oldE"] and 55<=row[4]<65
            assert p["newE"]+p["realLeafE"]==p["oldE"] and p["newE"]>=25 and p["realLeafE"]==30
            assert p["newMotherW"]>=1 and p["newLeafW"]==1 and p["sameBirth"]>0 and p["oneStructuralN"] is True
        else:assert i!=0
    return dict(classification="R116_PHYSICAL_MICRO_ONLY",noTrueSeedAtAction=True,notFieldOrRelease=True,guards=q)
if sys.argv[1]=="guard":
    assert save(guard(parse(Path(sys.argv[2]),"R116_GUARD")),sys.argv[3])==OLD_GUARD
    sys.exit(0)
w=Path(sys.argv[1]); exp={f"r117-{c}-{a}" for c in CASES for a in ("stock","crown")}|{"r117-guard"}
assert {i.name for i in w.iterdir()}==exp
def authenticate(p):
    digests={}
    for r in (p/"evidence.sha256").read_text().splitlines():
        h,k=r.split("  ./",1);assert re.fullmatch("[A-Za-z0-9_.-]+",k) and ".." not in k and k not in digests
        assert h==sha((p/k).read_bytes());digests[k]=h
    assert set(digests)=={f.name for f in p.iterdir()}-{"evidence.sha256"}
    u=(p/"source").read_text().splitlines();assert u[0]==os.environ["GITHUB_SHA"] and u[2]==PARENT
    return u[:3]
p=w/"r117-guard";ref=authenticate(p)
assert guard(parse(p/"native.log","R116_GUARD"))==json.loads((p/"guard.json").read_text()) and sha((p/"guard.json").read_bytes())==OLD_GUARD
def field(c,k):
    p=w/f"r117-{c}-{k}";assert authenticate(p)==ref
    a=json.loads((p/"events.json").read_text());q=parse(p/"native.log","R117_CASE")
    cs,st,size=CASES[c];start=a["initialTick"]; assert (a["case"],a["arm"],a["normalAge"],a["isF0"])==(c,k,True,cs)
    d=a["days"]; assert q==dict(arm=k,case=c,initial=d[0]["state"])
    wn=a["initialWN"];assert [r["d"] for r in d]==list(range(44))
    assert all(v["tick"]==start+v["d"]*D and v["wn"]==wn and len(v["meals"])==6 for v in d)
    assert all(v["seed"]>=u["seed"] and v["brood"]>=u["brood"] and all(y>=x for x,y in zip(u["meals"],v["meals"])) for u,v in zip(d,d[1:]))
    f=a["parents"];ids={r[0] for r in f}
    assert len(ids)==len(f)==(100 if cs else 0)
    assert all(start<=r[1][0]<=start+36*D and len(r[1])==2 and r[2]>=0 for r in f)
    if cs:
        assert start==st and sum(q[2] for q in f)==d[-1]["seed"] and not (p/"layout.json").exists()
    else:
        m=json.loads((p/"layout.json").read_text());a["layout"]=m
        assert m["label"]==c and m["openingTicks"]==start and len(wn)==2 and wn==[m["W"],m["N"]] and m["size"]==size
        assert (m["startSeason"],m["environment"])==(("spring","grassland") if size==300 else ("autumn","wetland"))
    young=a["durable"]
    assert len({r[0] for r in young})==len(young)
    assert all(r[1]<r[0] and start<=r[2]<=start+36*D and 7*D<=r[3]-r[2]<8*D and type(r[4]) is bool for r in young)
    t=a["trace"];candidate=k=="crown";e,b=t["counts"]
    assert e>=b>=0 and (t["first"] is None)==(e==0)
    assert len(t["stockSignatureSamples"])==min(64,e) and len(t["paidSamples"])==min(64,b)
    assert t["eligibleDistinct"]<=e and t["paidDistinct"]<=min(b,t["eligibleDistinct"])
    assert t["paidDistinct"]==len(t["actualOwners"])==len({v["id"] for v in t["actualOwners"]})
    if not candidate:assert b==t["paidDistinct"]==0
    def raw_row(r):
        assert len(r)==7 and start<=r[0]<=d[-1]["tick"] and r[2]==r[3]+1 and 55<=r[4]<65 and r[5]>=2 and r[6]>0
    if t["first"] is not None:
        raw_row(t["first"]);assert t["first"]==t["stockSignatureSamples"][0]
    for r in t["stockSignatureSamples"]+t["paidSamples"]:raw_row(r)
    for y in t["actualOwners"]:
        row=y["actualEvent"];raw_row(row);assert row[1]==y["id"] and y["isF0"]==(y["id"] in ids)
        if y["end"] is not None:assert y["end"][0]>=row[0]
        read=y["sameOwnerDay7"]
        if read is not None:assert len(read)==3 and all(type(v) is bool for v in read) and not(read[1] and not read[0])
    return a
def loss(x,y,f,gap):return x-y>=gap and y<x*f
def summarize(a):
    d=a["days"];t=a["trace"];durable=a["durable"];parents=a["parents"]
    n=lambda s,l,h:sum(r[s] for r in d[l:h+1])
    actual=t["actualOwners"]
    return dict(seeds=d[-1]["seed"],rooted7=len(durable),edible7=sum(r[4] for r in durable),earlyFoliage=n("foliage",1,7),
      lateFoliage=n("foliage",28,42),lateFungi=n("fungi",28,42),lateMites=n("mites",28,42),actualMiteBrood=d[-1]["brood"],
      earlyFounders=sum(v[1][0]-a["initialTick"]<3*D for v in parents),
      meanOriginalNormalTicks=statistics.mean([v[1][0]-a["initialTick"] for v in parents]) if parents else None,
      zeroOriginal=sum(v[2]==0 for v in parents),actualCrownPaid=t["counts"][1],distinctCrownPaid=t["paidDistinct"],
      distinctActualF0Paid=sum(v["isF0"] for v in actual),distinctEligible=t["eligibleDistinct"],
      actualPaidOwnerRooted7=sum(v["sameOwnerDay7"] is not None and v["sameOwnerDay7"][0] for v in actual),
      actualPaidOwnerEdible7=sum(v["sameOwnerDay7"] is not None and v["sameOwnerDay7"][1] for v in actual))
out=[]
for c in CASES:
    a,b=[field(c,k) for k in ("stock","crown")]
    assert a["days"][0]==b["days"][0] and a.get("layout")==b.get("layout")
    assert [v[0] for v in a["parents"]]==[v[0] for v in b["parents"]]
    f=a["trace"]["first"];assert f==b["trace"]["first"]
    if f is None:assert a["days"]==b["days"] and a["trace"]==b["trace"] and a["parents"]==b["parents"]
    else:assert [v for v in a["days"] if v["tick"]<f[0]]==[v for v in b["days"] if v["tick"]<f[0]]
    x,y=summarize(a),summarize(b)
    harms=[k for k,r,n in [("seeds",.95,5),("rooted7",.9,2),("edible7",.9,2),("earlyFoliage",.9,6),
        ("lateFoliage",.9,6),("lateFungi",.85,8),("lateMites",.85,8),("actualMiteBrood",.9,5)] if loss(x[k],y[k],r,n)]
    if a["isF0"]:
        if loss(x["meanOriginalNormalTicks"],y["meanOriginalNormalTicks"],.95,1200):harms.append("normalFounderMean")
        if y["earlyFounders"]>=x["earlyFounders"]+4:harms.append("actualEarlyFounderDeaths")
    weeks=[]
    for lo,hi in [(15,21),(22,28),(29,35),(36,42)]:
        def part(a):
            d=a["days"]; t=[v-u for u,v in zip(d[lo-1]["meals"],d[hi]["meals"])]
            return [t,sum(i["foliage"] for i in d[lo:hi+1]),sum(i["fungi"] for i in d[lo:hi+1])]
        old,new=[part(q) for q in [a,b]]
        if loss(sum(old[0][:2]),sum(new[0][:2]),.8,4):harms.append("actualGrassMealsWeek"+str(lo))
        if loss(old[0][2],new[0][2],.8,4):harms.append("actualFungalBitesWeek"+str(lo))
        if loss(old[1],new[1],.85,8):harms.append("foliageWeek"+str(lo))
        if loss(old[2],new[2],.8,8):harms.append("fungiWeek"+str(lo))
        weeks.append(dict(lo=lo,hi=hi,stock=old,crown=new))
    legitimate=y["distinctCrownPaid"]>=5 and y["actualPaidOwnerEdible7"]>=1
    inc=y["edible7"]>=x["edible7"]+2 and y["seeds"]>=x["seeds"]+(10 if a["isF0"] else 5)
    winner=not harms and legitimate and inc and (not a["isF0"] or y["distinctActualF0Paid"]>=8)
    out.append(dict(case=c,isF0=a["isF0"],firstCoincident=f,exposureWithDurableFoliage=legitimate,
       stock=x,crown=y,physicalWinner=winner,harms=harms,actualWeeks=weeks))
held=not any(v["harms"] for v in out) and all(v["exposureWithDurableFoliage"] for v in out if not v["isF0"]) and (
    any(v["isF0"] and v["physicalWinner"] for v in out) and any(not v["isF0"] and v["physicalWinner"] for v in out))
save(dict(classification="R117_PAID_FIRST_CROWN_ADMITTED_FOR_HOLDOUT" if held else "R117_PAID_FIRST_CROWN_NOT_ADMITTED",
    notReleaseOrTenfoldOrLife120=True,cases=out),sys.argv[2])
