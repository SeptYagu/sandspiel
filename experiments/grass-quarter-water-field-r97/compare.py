"""Independent scientific gate on exact real same-input native trajectories."""
import hashlib
import json
import re
import sys
from pathlib import Path

root,out=map(Path,sys.argv[1:3])
DAY=9600
MODES=("stock","crown","quarter","deferred")
CASES={"f0-spring":(100,17,4),"f0-autumn":(100,17,26),
       "m300-grass":(0,300,23),"m450-wetland":(0,450,4)}
SHA=re.compile(r"[a-f0-9]{64}")
BASE="0127a0eb063280737daaf1e87a01fd62d4c0063a"
assert {p.name for p in root.iterdir()}=={"r97-guard",*(f"r97-{c}-{a}" for c in CASES for a in MODES)}

def marker(path,tag):
    pat=re.compile(r"^(?:test [a-zA-Z0-9_:]+ \.\.\. )?"+tag+r" (\{.*\})$")
    item,=[json.loads(m[1]) for line in path.read_text().splitlines() if (m:=pat.fullmatch(line))]
    return item

def validate(p,expected):
    assert {n.name for n in p.iterdir()}==expected|{"evidence.sha256"}
    seen=set()
    for line in (p/"evidence.sha256").read_text().splitlines():
        digest,name=line.split("  ./")
        assert name in expected and name not in seen and SHA.fullmatch(digest)
        assert hashlib.sha256((p/name).read_bytes()).hexdigest()==digest
        seen.add(name)
    assert seen==expected
    s=(p/"source").read_text().splitlines()
    assert len(s)==5 and s[2]==BASE and "crate/Cargo.lock" in s[3] and s[4].startswith("rustc ")
    return s,(p/"allow").read_bytes()


g=root/"r97-guard"
anchor=validate(g,{"allow","source","predecessor.log","crown-guard.log","native.log","rooted-quarter.log","r92-summary.json","water-timing.log","summary.json"})
for file,tag,digest,classification in (
    ("r92-summary.json","R92_NATIVE","94f914f000d6522e0ee1dc509abc5cd20f0dbeb888d03ce72f8e0a22c0379ac6","R92_NATIVE_ROOTED_QUARTER_FEASIBILITY_ONLY"),
    ("summary.json","R96_NATIVE","e86d3c64cb0cb31b9b9e1a359ae59fc9d949f0e9c2a5706bf57b817683d5eae7","R96_NATIVE_DEFERRED_REAL_WATER_FEASIBILITY_ONLY"),
):
    b=(g/file).read_bytes()
    assert hashlib.sha256(b).hexdigest()==digest
    result=json.loads(b)
    assert result["classification"]==classification
    assert result["native"]==marker(g/("rooted-quarter.log" if tag=="R92_NATIVE" else "water-timing.log"),tag)
assert all((g/f).read_text().count("test result: ok. 1 passed; 0 failed;")==1 for f in
           ("predecessor.log","crown-guard.log","native.log","rooted-quarter.log","water-timing.log"))

def event_check(raw,c,a,day):
    start,end=day*DAY,(day+44)*DAY
    h=CASES[c][1]
    assert (raw["startTick"],raw["height"])==(start,h)
    records={}
    seed_ids=set()
    roots=set()
    uses={}
    reserve={}
    for seed,child,at,i,j,w0,w1,n in raw["roots"]:
        assert start<=at<=end and at%8==0
        assert i%h+1<h and j==i+1 and w1<=w0<=w1+1 and n>=0
        assert child>seed>=0 and child not in records and seed not in seed_ids
        records[child]=(seed,at,i,j,w0-w1,w0,w1)
        seed_ids.add(seed)
    deferred={}
    for child,seed,at,i,j,carry,w0,w1 in raw["deferredRoots"]:
        assert child not in deferred and records[child]==(seed,at,i,j,0,w0,w1)
        assert carry>0 and w0==w1 and w0>0
        deferred[child]=carry
    assert set(deferred)=={child for child,r in records.items() if r[4]==0}
    solar={}
    for child,at,i,vent,w0,w1,e in raw["solarWater"]:
        sid,born,s,bed,_,__,___=records[child]
        assert s==i and born<at<=end and (at-born)%64==0
        assert vent<i and vent//h==i//h and w0==w1+1 and e>0
        entries=solar.setdefault(child,{})
        assert at not in entries
        entries[at]=(i,vent,w0,w1,e)
    for child,at,i,j,vent,body0,body1,w0,w1,e in raw["deferredUse"]:
        assert child in deferred and records[child][2:4]==(i,j)
        body,substrate=body0-body1,w0-w1
        assert (body,substrate) in ((1,0),(0,1))
        assert solar[child][at]==(i,vent,body0+substrate,body1,e)
        u=uses.setdefault(child,{})
        assert at not in u
        u[at]=(body,substrate)
    for child in deferred:
        assert set(uses.get(child,{}))==set(solar.get(child,{}))
        body_uses=sum(body for body,_ in uses.get(child,{}).values())
        assert body_uses<=deferred[child]
        if uses.get(child):
            assert uses[child][min(uses[child])]==(1,0)
    for child,at,i,j,w0,w1,body0,body1 in raw["deferredAdults"]:
        assert child in deferred and child not in reserve and records[child][2:4]==(i,j)
        assert (w0-w1,body0,body1) in ((1,0,1),) or (w0==w1 and body0==body1 and body0>0)
        assert body0==deferred[child]-sum(body for body,_ in uses.get(child,{}).values())
        reserve[child]=(at,w0-w1)
    for child,seed,birthed,at,i,j,n0,n1,stamp in raw["grownFull"]:
        assert child not in roots and records[child][:4]==(seed,birthed,i,j)
        assert birthed<at<=end and n0==n1+1 and stamp>0
        assert child in solar and max(solar[child])<=at
        if child in deferred:assert reserve[child][0]==at
        roots.add(child)
    assert set(reserve)==roots&set(deferred)
    endings={}
    for child,at in raw["rootEndTickOrCensored"]:
        assert child in records and child not in endings
        assert at is None or records[child][1]<=at<=end
        endings[child]=at
    assert set(endings)==set(records)
    counted=set(raw["eligibleMicroSeedIDs"])
    assert len(counted)==len(raw["eligibleMicroSeedIDs"]) and counted<=seed_ids
    edible=raw["eligibleQuarterAdultSevenDayEdible"]
    assert len({x[0] for x in edible})==len(edible)
    for child,seed in edible:
        assert child in roots and records[child][0]==seed and seed in counted
        assert start+7*DAY<=records[child][1]+7*DAY<=end
    if a not in ("quarter","deferred"):
        assert not(records or roots or counted or edible or solar or endings)
    if a!="deferred":assert not(deferred or uses or reserve)
    if a!="crown":assert not raw["stockWholePayments"],"wrong architecture used"
    eligible={child for child,t in records.items() if t[0] in counted}
    zero=eligible-set(solar)
    due_root=eligible&set(deferred)
    retained_end=sum(endings[x] is None and x not in roots for x in records)
    return dict(microRoots=len(records),activeAtEnd=retained_end,genuineAdults=len(roots),qualifyingPromotedEdible7=len(edible),
        eligibleNativeRoots=len(counted),eligibleAttachmentSoilW=sum(records[x][4] for x in eligible),
        eligibleEndedWithoutPulse=sum(endings[x] is not None for x in zero),
        eligibleCensoredWithoutPulse=sum(endings[x] is None for x in zero),
        eligibleActualDeferredRoots=len(due_root),eligibleActualStoredSeedWPulses=sum(body for x in due_root for body,_ in uses.get(x,{}).values()),
        eligibleActualSoilWPulses=sum(w for x in due_root for _,w in uses.get(x,{}).values()),
        eligibleActualAdultSoilW=sum(reserve[x][1] for x in due_root&set(reserve)),
        eligibleActualDeferredWholeAdults=len(due_root&set(reserve)),
        eligibleDeferredEdible7=sum(child in deferred for child,_ in edible))

def view(c,a):
    x=root/f"r97-{c}-{a}"
    f0,h,start=CASES[c]
    expected={"allow","source","native.log","root-stages.json"}|({"layout.json"} if not f0 else set())
    assert validate(x,expected)==anchor
    d=marker(x/"native.log","R97_DAYS");d["layout"]=(x/"layout.json").read_text() if not f0 else None
    assert (d["case"],d["arm"],d["normalAge"],d["founders"])==(c,a,True,f0)
    assert (x/"native.log").read_text().count("test result: ok. 1 passed; 0 failed;")==1
    if not f0:
        opening=json.loads(d["layout"])
        assert (opening["label"],opening["size"],opening["absoluteDay"])==(c,h,start)
        assert [opening["W"],opening["N"]]==d["initialWN"] and opening["S"]>0
        assert all(SHA.fullmatch(opening[key]) for key in ("cells","heat"))
        assert type(opening["rng"]) is int and 0<=opening["rng"]<2**32
    assert [j["d"] for j in d["days"]]==list(range(45))
    assert all(y["closed"]==[d["initialWN"][0],4*d["initialWN"][1]] for y in d["days"])
    assert SHA.fullmatch(d["initial"]) and SHA.fullmatch(d["last"])
    b=d["founderBirths"];t=d["cohortTicks"]
    assert len(b)==len({i for i,_ in b})==len(t)==f0
    assert all(type(x) is int and 0<=x<=36*DAY for x in t)
    assert all(type(v) is int and v>=0 for _,v in b)
    if f0: assert sum(v for _,v in b)==d["days"][44]["seeds"]
    z=event_check(json.loads((x/"root-stages.json").read_text()),c,a,start)
    assert d["days"][44]["small"]["microEstablished"]==z["microRoots"]
    assert d["days"][44]["small"]["microPromoted"]==z["genuineAdults"]
    assert d["days"][44]["small"]["microActive"]==z["activeAtEnd"]
    if a=="stock":assert all(row["small"]["realBirths"]==row["small"]["actualEaten"]==0 for row in d["days"])
    return d,z

def near(a,b):
    return 5*b>=4*a or a-b<=1

def metrics(r):
    d=r["days"]
    r44=d[44]
    m={k:r44[k] for k in ("seeds","germinated","rooted1","edible7","smallEdible7","miteNew")}
    m.update(earlyFoliage=sum(x["food"] for x in d[1:8]),
        lateFoliage=sum(x["food"] for x in d[15:36]),
        lateFungi=sum(x["fungi"] for x in d[15:36]),
        lateMiteDays=sum(x["mites"] for x in d[15:36]),
        originalGrassLivingTicks=sum(r["cohortTicks"]),
        earlyDeaths=sum(x<=3*DAY for x in r["cohortTicks"]))
    weekly=[]
    for lo,hi in ((15,21),(22,28),(29,35)):
        a,b=d[lo-1],d[hi]
        leaf,seed,fungi,other=[v-u for u,v in zip(a["standardMeals"],b["standardMeals"])]
        tiny=b["small"]["actualEaten"]-a["small"]["actualEaten"]
        assert min(leaf,seed,fungi,other,tiny)>=0
        weekly.append(dict(dayFrom=lo,grass=leaf,ordinarySeed=seed,smallSeed=tiny,fungi=fungi,other=other,
                           nominalSeedStrength=30*seed+7*tiny))
    return m,weekly

def harmonize(c):
    lanes,events=zip(*(view(c,a) for a in MODES))
    stock,*others=lanes
    for v in others:
        assert (stock["initial"],stock["initialWN"],stock["layout"],stock["days"][0])==(v["initial"],v["initialWN"],v["layout"],v["days"][0])
        assert [i for i,_ in stock["founderBirths"]]==[i for i,_ in v["founderBirths"]]
    sums,typed=zip(*(metrics(x) for x in lanes))
    faults={}
    for by in (0,1,2):
        m,other=sums[by],sums[3]
        bad=[k for k in m if k not in ("edible7","smallEdible7","earlyDeaths") and not near(m[k],other[k])]
        if m["edible7"]>other["edible7"]:bad.append("edible7")
        if other["earlyDeaths"]>m["earlyDeaths"]+5:bad.append("earlyDeaths")
        for i,j in zip(typed[by],typed[3]):
            for k in ("grass","fungi","nominalSeedStrength"):
                if not near(i[k],j[k]):bad.append(f"{k}-{i['dayFrom']}")
        faults[MODES[by]]=bad

    minimum_hit=events[3]["eligibleActualDeferredRoots"]>=12
    positive={
        "atLeast12ActualEligibleDeferrals":minimum_hit,
        "genuineDeferredEdible7":events[3]["eligibleDeferredEdible7"]>=1,
        "moreWholeEdibleThanQuarter":sums[3]["edible7"]>sums[2]["edible7"],
        "atLeast1000PhysicalNormalLifeSeeds":(not CASES[c][0] or sums[3]["seeds"]>=1000),
    }
    return dict(case=c,metrics=sums,events=events,weeklyActualAndNominal=typed,regressions=faults,
                positive=positive,materialInvariant=stock["initialWN"])

values=[harmonize(c) for c in CASES]
ordinary=values[2:]
founder=values[:2]
all_no_regressions=all(not any(v["regressions"].values()) for v in values)
genuine_positive=all(v["positive"]["atLeast12ActualEligibleDeferrals"] for v in values)
genuine_positive &= all(v["positive"]["genuineDeferredEdible7"] and v["positive"]["moreWholeEdibleThanQuarter"] for v in ordinary)
genuine_positive &= any(v["positive"]["genuineDeferredEdible7"] and v["positive"]["moreWholeEdibleThanQuarter"] for v in founder)
all_1000=all(v["positive"]["atLeast1000PhysicalNormalLifeSeeds"] for v in founder)
pooled0=sum(v["metrics"][2]["edible7"] for v in values)
pooled1=sum(v["metrics"][3]["edible7"] for v in values)
good=all_1000 and all_no_regressions and genuine_positive and pooled1>pooled0 and 4*pooled1>=5*pooled0
result={"label":"R97_ABSORB_ON_ACTUAL_USE_FIELD_ADMITTED_FOR_EXPANSION" if good else "R97_ABSORB_ON_ACTUAL_USE_FIELD_NOT_ADMITTED",
       "release":False,"modes":MODES,"provenance":anchor[0],"cases":values,"pooledWholeEdible7":[pooled0,pooled1],
       "noRegressions":all_no_regressions,"atLeast1000BothF0":all_1000}
out.write_text(json.dumps(result,indent=2,sort_keys=True)+"\n")
print(result["label"])
for v in values:print(json.dumps(v,sort_keys=True))
