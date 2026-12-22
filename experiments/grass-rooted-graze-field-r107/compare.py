import json,hashlib,os,re,statistics,sys
from pathlib import Path

DAY=9600
GENERATION_WINDOW=42
HORIZON=50
CASES=["f0-spring","f0-summer","f0-autumn","f0-winter","m300-grass-spring","m300-wetland-autumn","m450-grass-summer","m450-wetland-winter"]
ARMS=("stock","crown")
pairs=Path(sys.argv[1]);result=Path(sys.argv[2]);head=os.environ["GITHUB_SHA"]
sha=lambda b:hashlib.sha256(b).hexdigest()
HEX=re.compile("[0-9a-f]{64}")
def signal(c,key):return json.loads((c/key).read_text())
def seal(d):
    seen=set()
    for line in (d/"evidence.sha256").read_text().splitlines():
       digest,p=line.split("  ./",1)
       assert p not in seen and "/" not in p and sha((d/p).read_bytes())==digest
       seen.add(p)
    assert seen=={f.name for f in d.iterdir() if f.is_file()}-{"evidence.sha256"}
    src=(d/"source").read_text().splitlines()
    assert src[0]==head and src[2]=="0127a0eb063280737daaf1e87a01fd62d4c0063a"
    return src[:3]
assert set(p.name for p in pairs.iterdir())=={"r107-guard"}|{f"r107-{c}-{a}" for c in CASES for a in ARMS}
gate=pairs/"r107-guard"
pin=seal(gate)
assert sha((gate/"guard.json").read_bytes())=="6efc800366e3c87c6ea38c879170a45ad7b3db35a10adae26c16a4a1d879f0d7"
def view(case,arm):
    d=pairs/f"r107-{case}-{arm}"
    assert seal(d)==pin
    log=(d/"native.log").read_text()
    assert log.count("test result: ok. 1 passed; 0 failed;")==1
    raw,=re.findall(r"(?m)^(?:test [a-zA-Z0-9_:]+ \.\.\. )?R107_DAYS (\{[^\n]+\})$",log)
    b=json.loads(raw); a=signal(d,"root-graze.json"); controlled=case.startswith("f0-")
    assert (b["case"],b["arm"],b["normalAge"],b["founders"])==(case,arm,True,100 if controlled else 0)
    assert HEX.fullmatch(b["initial"]) and HEX.fullmatch(b["last"]) and [row["d"] for row in b["days"]]==list(range(HORIZON+1))
    for row in b["days"]:
      assert row["closed"]==b["initialWN"]
      for k in ["actualMeals","realMealEnergy"]:assert all(type(x) is int and x>=0 for x in row[k]) and len(row[k])==5
      assert all(e<=42*n for e,n in zip(row["realMealEnergy"],row["actualMeals"]))
    if controlled:
      assert len(b["cohortTicks"])==len(b["founderBirths"])==len({i for i,_ in b["founderBirths"]})==100
      assert all(type(t) is int and 0<=t<=GENERATION_WINDOW*DAY for t in b["cohortTicks"])
      assert sum(q for _,q in b["founderBirths"])==b["days"][-1]["seeds"]
    else:
      assert not b["cohortTicks"] and not b["founderBirths"]
      opening=signal(d,"layout.json")
      b["layout"]=opening
      assert opening["label"]==case and opening["size"]==int(case[1:4]) and opening["S"]>0
      season=case.rsplit("-",1)[1]
      start_day,offset={"spring":(0,0),"summer":(10,8),"autumn":(20,0),"winter":(30,-16)}[season]
      assert (opening["startSeason"],opening["absoluteDay"],opening["openingTicks"],opening["heatOffset"],opening["version"])==(
          season,start_day,start_day*DAY,offset,1 if season=="spring" else 2)
      assert [opening["W"],opening["N"]]==b["initialWN"] and opening["openingTicks"]==a["start"]
      assert HEX.fullmatch(opening["cells"]) and HEX.fullmatch(opening["heat"])
    first=a["first"]; events=a["raw"]
    assert a["matchedActualMeals"]==len(events) and a["genuinePartialCommits"]==(len(events) if arm=="crown" else 0)
    assert (first is not None)==bool(events)
    if first:assert first[0]==events[0][0] and HEX.fullmatch(first[1])
    owners={}
    start=a["start"]; end=start+HORIZON*DAY;t0=start
    for at,owner,site,stamp,pre_m,pre_p,post_m,post_p,partial,born in events:
       assert start<=t0<=at<=end and start<=born<=at and at%8==0 and stamp>0
       assert 36<=pre_p<=45 and 56<=pre_m<=79
       assert (partial==1)==(arm=="crown") and post_m==min(100,pre_m+(24 if partial else 30))
       if partial:assert post_p==pre_p-24
       owners.setdefault(str(owner),[at,site,stamp]);t0=at
    assert owners==a["firstPerOwner"]
    alive=a["trackedAt320"]; recovered=a["afterMatchedRootEdible7"]
    assert len(set(alive))==len(alive) and len(set(recovered))==len(recovered)
    assert set(recovered)<=set(alive)<={int(o) for o in owners}
    assert len(recovered)==b["days"][-1]["afterMatchedRootEdible7"]
    return b,a
def near(a,b):return 5*b>=4*a or a-b<=1
attrs=("seeds","germinated","rooted1","edible7","miteNew","predatorNew","afterMatchedRootEdible7")
def metrics(r):
    d=r["days"]; out={i:d[-1][i] for i in attrs}
    out.update(earlyFoliage=sum(x["food"] for x in d[1:8]),lateFoliage=sum(x["food"] for x in d[15:43]),
     lateFungi=sum(x["fungi"] for x in d[15:43]),lateMiteDays=sum(x["mites"] for x in d[15:43]),
     latePredatorDays=sum(x["predators"] for x in d[15:43]),originalGrassLivingTicks=sum(r["cohortTicks"]),
     earlyDeaths=sum(x<=3*DAY for x in r["cohortTicks"]))
    weeks=[]
    for lo,hi in ((15,21),(22,28),(29,35),(36,42)):
       first,last=d[lo-1]["actualMeals"],d[hi]["actualMeals"]
       delta=[v-u for u,v in zip(first,last)]
       assert min(delta)>=0
       ea,eb=d[lo-1]["realMealEnergy"],d[hi]["realMealEnergy"]
       e=[v-u for u,v in zip(ea,eb)]; assert min(e)>=0
       weeks.append(dict(dayFrom=lo,grass=delta[0],seed=delta[1],fungus=delta[2],other=delta[3],predator=delta[4],
           grassE=e[0],seedE=e[1],fungusE=e[2],otherE=e[3],predatorE=e[4]))
    return out,weeks
rows=[]
for c in CASES:
    (stock,a),(crown,b)=[view(c,k) for k in ARMS]
    assert (stock["initial"],stock["initialWN"],stock.get("layout"),stock["days"][0])==(crown["initial"],crown["initialWN"],crown.get("layout"),crown["days"][0])
    assert [i for i,_ in stock["founderBirths"]]==[i for i,_ in crown["founderBirths"]]
    assert a["first"]==b["first"],"diverged before the first actual eligible food transaction"
    if a["first"] is None:assert stock["last"]==crown["last"] and stock["days"]==crown["days"]
    (m,u),(n,v)=metrics(stock),metrics(crown)
    guards=[k for k in m if k not in ("edible7","earlyDeaths","afterMatchedRootEdible7") and not near(m[k],n[k])]
    if n["edible7"]<m["edible7"]:guards.append("edible7")
    if n["earlyDeaths"]>m["earlyDeaths"]+5:guards.append("earlyDeaths")
    for first,second in zip(u,v):
       for k in ("grass","seed","fungus","predator","grassE","seedE","fungusE","predatorE"):
           if not near(first[k],second[k]):guards.append(f"{k}-week-{first['dayFrom']}")
    events=lambda x:dict(matched=x["matchedActualMeals"],commits=x["genuinePartialCommits"],
       distinctBodies=len(x["firstPerOwner"]),realSameRootAt320=len(x["trackedAt320"]),actualWithEdible7=len(x["afterMatchedRootEdible7"]))
    rows.append(dict(case=c,stock=m,crown=n,events=[events(a),events(b)],firstEqualWitness=a["first"],
       weeklyActual=[u,v],regressions=guards))
natural=[v for v in rows if v["case"].startswith("m")]
repeatable_roots=all(
   any(r["case"].startswith(x) and r["events"][1]["actualWithEdible7"]>0 and r["crown"]["edible7"]>r["stock"]["edible7"] for r in natural)
   and sum(v["events"][1]["distinctBodies"] for v in natural if v["case"].startswith(x))>=10
   for x in ("m300","m450"))
baseline=sum(r["stock"]["edible7"] for r in natural);candidate=sum(r["crown"]["edible7"] for r in natural)
safe=not any(r["regressions"] for r in rows)
good=repeatable_roots and safe and candidate>baseline and 4*candidate>=5*baseline
f0=all(r["crown"]["seeds"]>=1000 for r in rows if r["case"].startswith("f0"))
o=dict(classification="R107_REPEATABLE_NONREGRESSING_PRODUCER_GAIN_FOR_VALIDATION" if good else "R107_BASAL_GRAZING_FIELD_NOT_ADMITTED",
       noRegressions=safe,ordinarySameRootBenefitAndActualDescendant=repeatable_roots,naturalDescendantsSeven=[baseline,candidate],
       allFour100OriginalNormalLifeAtLeast1000PhysicalSeeds=f0,notTenfoldRatioLife120OrProduction=True,rows=rows)
result.write_text(json.dumps(o,sort_keys=True,indent=2)+"\n")
print(json.dumps(o,sort_keys=True))
