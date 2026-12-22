import hashlib,json,os,re,statistics,sys
from pathlib import Path
D=9600;END=35
PARENT="0127a0eb063280737daaf1e87a01fd62d4c0063a"
CASES={
 "f0-300-wet":(300,"spring","wetland"),"f0-450-meadow":(450,"autumn","grassland"),
 "wild300-meadow":(300,"spring","grassland"),"wild450-wet":(450,"summer","wetland")}
sha=lambda b:hashlib.sha256(b).hexdigest()
def save(v,f):
    Path(f).write_text(json.dumps(v,sort_keys=True,indent=2)+"\n")
    print(json.dumps(v,sort_keys=True))
def parse(f,k):
    s=f.read_text();assert s.count("test result: ok. 1 passed; 0 failed;")==1
    a,=re.findall(r"(?m)^(?:test [a-zA-Z0-9_:]+ \.\.\. )?"+k+r" (\{[^\n]+\})$",s)
    return json.loads(a)
def counts(v):
    a=v["actual"]
    assert len(a)==4 and a==sorted(a,reverse=True) and min(a)>=0
    rows=v["samples"];assert len(rows)==min(64,a[0])
    assert len({x[2] for x in rows})==len(rows)
    assert all(len(x)==8 and x[2]>x[1]>=0 and x[3]!=x[4] and x[3]!=x[5] for x in rows)
    for tick,par,kid,src,first,chosen,extra,crowd in rows:
       assert crowd in (0,1) and (not extra or (crowd and extra-1 not in (src,first)))
       assert chosen==(extra-1 if v["change"] and extra else first)
    if not v["change"]:assert a[-1]==0
    else:assert a[-1]==a[-2]
def guard(g):
    assert g["exactSameChargeRngAndTick"] and g["notRealFieldYet"]
    a,b=g["stock"],g["candidate"];counts(a);counts(b)
    assert a["actual"]==[1,1,1,0] and b["actual"]==[1,1,1,1]
    x,=a["samples"];y,=b["samples"]
    assert x[:5]==y[:5] and x[6:]==y[6:] and x[5]!=y[5]
    assert g["sameOwner"]==x[2]
    negatives=g["negatives"]
    assert [v["label"] for v in negatives]==["uncrowded","both_crowded","no_other_room","no_other_supported","offphase","predator"]
    assert [v["births"] for v in negatives]==[1,1,1,1,0,1] and all(v["same"] for v in negatives)
    for v in negatives:counts(v["retro"]);assert v["retro"]["actual"][-1]==0
if sys.argv[1]=="guard":
    g=parse(Path(sys.argv[2]),"R113_GUARD");guard(g);save(g,sys.argv[3]);sys.exit(0)
w=Path(sys.argv[1]);exp={f"r113-{c}-{a}" for c in CASES for a in ["stock","nursery"]}|{"r113-guard"}
assert {i.name for i in w.iterdir()}==exp
def authenticate(p):
    d={}
    for r in (p/"evidence.sha256").read_text().splitlines():
        h,k=r.split("  ./",1);assert re.fullmatch("[A-Za-z0-9_.-]+",k) and ".." not in k and k not in d
        assert h==sha((p/k).read_bytes());d[k]=h
    assert set(d)=={f.name for f in p.iterdir()}-{"evidence.sha256"}
    u=(p/"source").read_text().splitlines()
    assert u[0]==os.environ["GITHUB_SHA"] and u[2]==PARENT
    return u[:3]
p=w/"r113-guard";ref=authenticate(p);g=parse(p/"native.log","R113_GUARD")
assert g==json.loads((p/"guard.json").read_text());guard(g)
def field(c,k):
    p=w/f"r113-{c}-{k}";assert authenticate(p)==ref
    n=parse(p/"native.log","R113_CASE")
    a=json.loads((p/"events.json").read_text());a["layout"]=m=json.loads((p/"layout.json").read_text())
    assert (a["case"],a["arm"],a["normalAge"])==(c,k,True)
    assert n==dict(case=c,arm=k,initialState=a["initialState"],actualBirths=a["allActualNativeMiteOffspring"])
    assert (m["size"],m["startSeason"],m["environment"])==CASES[c] and m["label"]==c
    f0=c.startswith("f0");start=a["initialTick"]
    assert start==m["openingTicks"]+(4*D if f0 else 0)
    assert a["initialWN"]==[m["W"],m["N"]+(100 if f0 else 0)]
    pairs={r[0]:r for r in a["parents"]};kids=a["physicalPaidOffspring"]
    assert len(pairs)==len(a["parents"])==(100 if f0 else 0)
    assert all(start<=r[1][0]<=start+8*D for r in pairs.values())
    assert len({r[0] for r in kids})==len(kids)==sum(r[2] for r in pairs.values())
    assert all(r[0]>r[1] and start<=r[2]<=pairs[r[1]][1][0] and r[3]>=0 and type(r[4]) is bool and r[5]>=0 for r in kids)
    counts(a["events"]);assert a["events"]["actual"][0]==a["allActualNativeMiteOffspring"]>=len(kids)
    ds=a["days"];assert [d["d"] for d in ds]==list(range(END+1))
    assert all(d["t"]==start+d["d"]*D and d["wn"]==a["initialWN"] and len(d["meals"])==6 for d in ds)
    assert ds[0]["meals"]==[0]*6
    v=a["durable"];assert len(v)==len({q[0] for q in v})==ds[-1]["rooted7"] and sum(q[4] for q in v)==ds[-1]["edible7"]
    assert all(q[0]>q[1] and start<=q[2]<=start+28*D and 7*D<=q[3]-q[2]<8*D for q in v)
    return a
def low(a,b,f,m):return a-b>=m and b<a*f
def summary(p):
    fam=p["parents"];kids=p["physicalPaidOffspring"];ds=p["days"];last=ds[-1]
    late=lambda s:sum(r[s] for r in ds[28:36])
    return dict(seed=last["grassSeeds"],roots=last["rooted7"],edible=last["edible7"],lateFoliage=late("foliage"),lateFungi=late("fungi"),
       lateGrass=sum(last["meals"][i]-ds[27]["meals"][i] for i in [0,1]),
       allMiteBirths=p["allActualNativeMiteOffspring"],paidFromOriginal=len(kids),
       actuallyFedPastDay=sum(r[3]>=D and r[4] for r in kids),producedOwnMites=sum(r[5]>0 for r in kids),
       miteNormalMean=statistics.mean([r[1][0]-p["initialTick"] for r in fam]) if fam else None,
       relocated=p["events"]["actual"][-1],crowded=p["events"]["actual"][1],actualOtherQuiet=p["events"]["actual"][2])
out=[]
for c in CASES:
    a,b=[field(c,k) for k in ["stock","nursery"]]
    assert a["layout"]==b["layout"] and a["opening"]==b["opening"] and a["initialState"]==b["initialState"] and a["days"][0]==b["days"][0]
    assert [x[0] for x in a["parents"]]==[x[0] for x in b["parents"]]
    x,y=summary(a),summary(b)
    harms=[k for k,f,n in [
      ("seed",.95,5),("roots",.90,2),("edible",.90,2),("lateFoliage",.90,5),("lateFungi",.85,10),("lateGrass",.85,4),
      ("allMiteBirths",.90,5),("paidFromOriginal",.95,5),("actuallyFedPastDay",.90,3)
    ] if low(x[k],y[k],f,n)]
    if x["miteNormalMean"] is not None and low(x["miteNormalMean"],y["miteNormalMean"],.95,D//4):harms.append("actualMiteNormalMean")
    weeks=[]
    for lo,hi in [(15,21),(22,28),(29,35)]:
       def wsum(q):
          days=q["days"];a=days[lo-1];b=days[hi]
          typed=[v-u for u,v in zip(a["meals"],b["meals"])]
          return sum(q["foliage"] for q in days[lo:hi+1]),sum(q["fungi"] for q in days[lo:hi+1]),typed
       aa,bb=[wsum(q) for q in [a,b]]
       if low(aa[0],bb[0],.85,8):harms.append("actualWeeklyFoliage"+str(lo))
       if low(aa[1],bb[1],.80,10):harms.append("actualWeeklyFungi"+str(lo))
       if low(sum(aa[2][:2]),sum(bb[2][:2]),.8,4):harms.append("actualWeeklyGrassMeals"+str(lo))
       weeks.append(dict(lo=lo,hi=hi,stock=aa,changed=bb))
    enough=y["relocated"]>=10
    pos=enough and not harms and ((y["paidFromOriginal"]>=x["paidFromOriginal"]+5 and y["actuallyFedPastDay"]>=x["actuallyFedPastDay"]+3)
      if a["parents"] else (y["allMiteBirths"]>=x["allMiteBirths"]+5 and y["edible"]>=x["edible"]+1 and y["lateFoliage"]>=x["lateFoliage"]))
    out.append(dict(case=c,stock=x,changed=y,positive=pos,harms=harms,weeklyActualTypedFood=weeks))
support=[r["case"] for r in out if r["positive"]]
accept=not any(r["harms"] for r in out) and any(k.startswith("f0") for k in support) and any(k.startswith("wild") for k in support) and {CASES[k][0] for k in support}=={300,450}
save(dict(classification="R113_NURSERY_FIELD_ADMITTED_FOR_HOLDOUT" if accept else "R113_NURSERY_NOT_ADMITTED",
      sameOnePaidJuvenilePerStockRoll=True,notReleaseOrFinal10xOrLife120=True,rows=out),sys.argv[2])
