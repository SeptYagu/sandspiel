from pathlib import Path
import hashlib,json,os,re,statistics,sys
DAY=9600;END=43;BEGIN=30*DAY-DAY//2
LABELS=["f0-autumn","f0-winter-edge","wild300-grass","wild300-wet","wild450-grass","wild450-wet"]
PARENT="0127a0eb063280737daaf1e87a01fd62d4c0063a"
sha=lambda b:hashlib.sha256(b).hexdigest()
def emit(q,p):
    Path(p).write_text(json.dumps(q,sort_keys=True,indent=2)+"\n")
    print(json.dumps(q,sort_keys=True))
def line(f,k):
    a=f.read_text();assert a.count("test result: ok. 1 passed; 0 failed;")==1
    x,=re.findall(r"(?m)^(?:test [a-zA-Z0-9_:]+ \.\.\. )?"+k+r" (\{[^\n]+\})$",a)
    return json.loads(x)
def verify_guard(g):
    assert all(g[k] for k in ("positiveActualWarmerRoot","stockOutsideAndMidwinterExact","noNewWaterOrMineral","notEcologyOrRelease"))
    assert g["changedEdgeSamples"]>500 and g["frozenSamples"]>800
    for k in ("ice","thaw","entering"):
        x,y=g[k];assert x["wn"]==y["wn"] and min(x["wn"])>0
        assert x["mostIce"]>=0 and x["mostLiquid"]>=0 and y["mostIce"]>=0 and y["mostLiquid"]>=0
        if k!="entering":assert x==y
    assert g["ice"][0]["mostIce"]>0 and g["thaw"][0]["mostLiquid"]>0
    a,b=g["entering"]
    assert a["state"]!=b["state"] and sum(b["rootTemperature"])>sum(a["rootTemperature"])
if sys.argv[1]=="guard":
    g=line(Path(sys.argv[2]),"R112_GUARD");verify_guard(g);emit(g,sys.argv[3]);sys.exit(0)
w=Path(sys.argv[1])
expected={"r112-guard"}|{f"r112-{k}-{a}" for k in LABELS for a in ["stock","shoulder"]}
assert {x.name for x in w.iterdir()}==expected
def auth(d):
    m={}
    for row in (d/"evidence.sha256").read_text().splitlines():
        h,k=row.split("  ./",1);assert re.fullmatch("[a-zA-Z0-9_.-]+",k) and ".." not in k and k not in m
        assert h==sha((d/k).read_bytes());m[k]=h
    assert set(m)=={f.name for f in d.iterdir()}-{"evidence.sha256"}
    s=(d/"source").read_text().splitlines()
    assert s[0]==os.environ["GITHUB_SHA"] and s[2]==PARENT
    return s[:3]
g=w/"r112-guard";anchor=auth(g);r=line(g/"native.log","R112_GUARD")
assert r==json.loads((g/"guard.json").read_text());verify_guard(r)
def read(c,k):
    d=w/f"r112-{c}-{k}";assert auth(d)==anchor
    tag=line(d/"native.log","R112_CASE");p=json.loads((d/"events.json").read_text())
    f0=c.startswith("f0");start=p["initialTick"]
    assert (tag["case"],tag["arm"],tag["initialSize"],p["label"],p["arm"],p["initialSize"],p["normalAge"])==(c,k,100 if f0 else 0,c,k,100 if f0 else 0,True)
    assert len(p["parents"])==len({a[0] for a in p["parents"]})==(100 if f0 else 0)
    assert all(start<=a[1][0]<=start+36*DAY and isinstance(a[1][1],str) and a[2]>=0 for a in p["parents"])
    ds=p["days"];assert [x["d"] for x in ds]==list(range(END+1))
    assert all(x["tick"]==start+x["d"]*DAY and x["wn"]==p["initialWN"] for x in ds)
    assert len(p["realMeals"])==len(ds) and p["realMeals"][0]==[0]*6
    assert all(len(a)==6 and min(a)>=0 for a in p["realMeals"])
    assert all(all(a<=b for a,b in zip(x,y)) for x,y in zip(p["realMeals"],p["realMeals"][1:]))
    assert all(a["edible7"]<=a["rooted7"]<=a["seed"] and a["snow"]<=a["precipitation"] for a in ds)
    durable=p["durable"]
    assert len(durable)==len({e[0] for e in durable})==ds[-1]["rooted7"]
    assert sum(bool(e[4]) for e in durable)==ds[-1]["edible7"]
    assert all(e[0]>e[1]>=0 and start<=e[2]<=start+36*DAY and 7*DAY<=e[3]-e[2]<8*DAY for e in durable)
    if f0:assert sum(a[2] for a in p["parents"])==ds[-1]["seed"]
    else:
        p["layout"]=l=json.loads((d/"layout.json").read_text())
        assert l["startSeason"]=="autumn" and l["openingTicks"]==start and l["S"]>0 and [l["W"],l["N"]]==p["initialWN"]
        assert l["size"]==int(c[4:7]) and l["environment"]==("wetland" if c.endswith("-wet") else "grassland")
    assert tag["finalDigest"]==ds[-1]["state"]
    return p
def drop(a,b,frac,min_loss):return a-b>=min_loss and b<a*frac
def sumfield(p,key,lo,hi):return sum(x[key] for x in p["days"][lo:hi+1])
def meals(p,lo,hi,which):return sum(p["realMeals"][hi][i]-p["realMeals"][lo-1][i] for i in which)
def metrics(p):
    a=p["days"][-1];pro=p["parents"]
    return dict(seeds=a["seed"],rooted7=a["rooted7"],edible7=a["edible7"],lateFood=sumfield(p,"foliage",36,43),
      lateFungi=sumfield(p,"fungus",36,43),lateGrassMeals=meals(p,36,43,[0,1]),lateNaturalMiteBrood=a["brood"],
      pondWeeks=sumfield(p,"liquid",36,43),winterIceDays=sum(1 for x in p["days"] if (BEGIN+2*DAY)<=x["tick"]<(BEGIN+8*DAY) and x["ice"]>0),
      actualPrecip=a["precipitation"],actualSnow=a["snow"],founderMeanTicks=statistics.mean([r[1][0]-p["initialTick"] for r in pro]) if pro else None)
rows=[]
for c in LABELS:
    a,b=[read(c,x) for x in ["stock","shoulder"]]
    assert a["initialTick"]==b["initialTick"] and a["initialWN"]==b["initialWN"] and a.get("layout")==b.get("layout")
    assert [r[0] for r in a["parents"]]==[r[0] for r in b["parents"]]
    for x,y in zip(a["days"],b["days"]):
        if x["tick"]<BEGIN or x["d"]==0:assert x==y
    scope=a["days"][-1]["state"]!=b["days"][-1]["state"]
    x,y=metrics(a),metrics(b)
    harm=[k for k,r,n in [
      ("seeds",.95,5),("rooted7",.90,2),("edible7",.90,2),("lateFood",.90,5),
      ("lateFungi",.85,10),("lateGrassMeals",.85,4),("lateNaturalMiteBrood",.90,5),("pondWeeks",.85,20),
      ("winterIceDays",.75,2),("actualPrecip",.80,5),("actualSnow",.75,5)
    ] if drop(x[k],y[k],r,n)]
    if a["parents"] and drop(x["founderMeanTicks"],y["founderMeanTicks"],.95,DAY//2):harm.append("normalCohortLife")
    for week in [22,29,36]:
       hi=week+6
       if drop(sumfield(a,"foliage",week,hi),sumfield(b,"foliage",week,hi),.85,8):harm.append("realFoliageWeek"+str(week))
       if drop(meals(a,week,hi,[0,1]),meals(b,week,hi,[0,1]),.80,4):harm.append("realGrassFeedWeek"+str(week))
    positive=scope and not harm and y["edible7"]>=x["edible7"]+2 and y["seeds"]>=x["seeds"]+5 and y["lateFood"]>=x["lateFood"]
    rows.append(dict(case=c,factualDivergence=scope,old=x,new=y,harm=harm,
      weeklyActualTypedMeals=[{"from":week,"stock":[meals(a,week,week+6,[i]) for i in range(6)],
       "shoulder":[meals(b,week,week+6,[i]) for i in range(6)]} for week in (22,29,36)],positive=positive))
positive=[r["case"] for r in rows if r["positive"]]
passes=not any(r["harm"] for r in rows) and any(k.startswith("f0") for k in positive) and all(any(k.startswith("wild"+s) for k in positive) for s in ["300","450"])
emit(dict(classification="R112_SHOULDER_ACTUAL_ECOLOGY_ADMITTED_FOR_HOLDOUT" if passes else "R112_SHOULDER_NOT_ADMITTED",
    notPublicDefaultOrLife120=True,onlyAmbientThermalForcing=True,rows=rows),sys.argv[2])
