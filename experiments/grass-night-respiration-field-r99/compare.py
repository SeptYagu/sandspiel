"""Independent scientific gate on exact real same-input native trajectories."""
import hashlib
import json
import re
import sys
from pathlib import Path

root,out=map(Path,sys.argv[1:3])
DAY=9600
MODES=("stock","crown","quarter","night")
CASES={"f0-spring":(100,17,5),"f0-autumn":(100,17,25),
       "m300-grass":(0,300,25),"m450-wetland":(0,450,5)}
SHA=re.compile(r"[a-f0-9]{64}")
BASE="0127a0eb063280737daaf1e87a01fd62d4c0063a"
assert {p.name for p in root.iterdir()}=={"r99-guard",*(f"r99-{c}-{a}" for c in CASES for a in MODES)}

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


g=root/"r99-guard"
anchor=validate(g,{"allow","source","predecessor.log","crown-guard.log","native.log","rooted-quarter.log","r92-summary.json","water-timing.log","summary.json","night.log","night-summary.json"})
for file,tag,digest,classification in (
    ("r92-summary.json","R92_NATIVE","94f914f000d6522e0ee1dc509abc5cd20f0dbeb888d03ce72f8e0a22c0379ac6","R92_NATIVE_ROOTED_QUARTER_FEASIBILITY_ONLY"),
    ("summary.json","R96_NATIVE","e86d3c64cb0cb31b9b9e1a359ae59fc9d949f0e9c2a5706bf57b817683d5eae7","R96_NATIVE_DEFERRED_REAL_WATER_FEASIBILITY_ONLY"),
    ("night-summary.json","R98_NATIVE","0bab5d28e38882cc1af8256f7116b77fc49bf08b8dbe1e4856ce0145e24cfc5b","R98_NATIVE_WARM_NIGHT_SURVIVAL_FEASIBILITY_ONLY"),
):
    b=(g/file).read_bytes()
    assert hashlib.sha256(b).hexdigest()==digest
    result=json.loads(b)
    assert result["classification"]==classification
    assert result["native"]==marker(g/{"R92_NATIVE":"rooted-quarter.log","R96_NATIVE":"water-timing.log","R98_NATIVE":"night.log"}[tag],tag)
assert all((g/f).read_text().count("test result: ok. 1 passed; 0 failed;")==1 for f in
           ("predecessor.log","crown-guard.log","native.log","rooted-quarter.log","water-timing.log","night.log"))


def sky(t):
    # Exact untouched climate::calendar_day, season radius and day/twilight.
    radius=(1600,2400,1600,800)[((t+DAY//2)//DAY)//10%4]
    d=min(t%DAY,DAY-t%DAY)
    if d<=radius:return 100
    if d>=radius+800:return 0
    return (radius+800-d)*100//800

def event_check(raw,c,a,day):
    start,end=day*DAY,(day+44)*DAY
    h=CASES[c][1]
    assert (raw["startTick"],raw["height"])==(start,h)
    records={}
    seed_ids=set()
    roots={}
    for seed,child,at,i,j,w0,w1,n in raw["roots"]:
        assert start<=at<=end and at%8==0
        assert i%h+1<h and j==i+1 and w0==w1+1 and n>=0
        assert child>seed>=0 and child not in records and seed not in seed_ids
        records[child]=(seed,at,i,j)
        seed_ids.add(seed)
    solar={}
    for child,at,i,vent,w0,w1,e in raw["solarWater"]:
        _,born,s,_=records[child]
        assert s==i and born<at<=end and (at-born)%64==0
        assert vent<i and vent//h==i//h and w0==w1+1 and e>0
        z=solar.setdefault(child,set())
        assert at not in z
        z.add(at)
    resting={}
    for child,at,age,e,open_sky,i in raw["actualNightRest"]:
        _,born,s,_=records[child]
        assert s==i and age==at-born and born<at<=end and age%64==0 and age%320!=0
        assert 0<e<=100 and open_sky==sky(at)<35
        assert at not in solar.get(child,set())
        z=resting.setdefault(child,set())
        assert at not in z
        z.add(at)
    for child,seed,birthed,at,i,j,n0,n1,stamp in raw["grownFull"]:
        assert child not in roots and records[child]==(seed,birthed,i,j)
        assert birthed<at<=end and n0==n1+1 and stamp>0
        assert child in solar and max(solar[child])<=at and max(resting.get(child,{0}))<=at
        roots[child]=at
    endings={}
    for child,when in raw["rootEndTickOrCensored"]:
        assert child in records and child not in endings
        if when is not None:
            at,kind=when
            assert type(kind) is bool and records[child][1]<=at<=end
            assert max(solar.get(child,{0})|resting.get(child,{0}))<=at
            assert at>=roots.get(child,0)
        endings[child]=when
    assert set(endings)==set(records)
    counted=set(raw["eligibleMicroSeedIDs"])
    assert len(counted)==len(raw["eligibleMicroSeedIDs"]) and counted<=seed_ids
    edible=raw["eligibleQuarterAdultSevenDayEdible"]
    assert len({x[0] for x in edible})==len(edible)
    for child,seed in edible:
        assert child in roots and records[child][0]==seed and seed in counted
        assert start+7*DAY<=records[child][1]+7*DAY<=end
    if a not in ("quarter","night"):
        assert not(records or roots or counted or edible or solar or endings)
    if a!="night":assert not resting
    if a!="crown":assert not raw["stockWholePayments"],"wrong architecture used"
    deadlines={x:t[1]+19*64 for x,t in records.items() if t[0] in counted}
    risk={x:at for x,at in deadlines.items() if at<=end and all(sky(t)<35 for t in range(at-18*64,at+1,64))}
    assert all(min(solar.get(x,{end+1}))>at for x,at in risk.items())
    early_rest={x for x,at in risk.items() if min(resting.get(x,{end+1}))<=at}
    actual_exit={x for x in early_rest if x in solar and (endings[x] is None or endings[x][0]>risk[x])}
    baseline_deadline=sum(endings[x]==[at,True] for x,at in risk.items())
    survived=sum(x in roots and roots[x]>risk[x] for x in actual_exit)
    return dict(microRoots=len(records),activeAtEnd=sum(endings[x] is None and x not in roots for x in records),
        genuineAdults=len(roots),qualifyingPromotedEdible7=len(edible),eligibleNativeRoots=len(counted),
        eligibleActuallyRestedRoots=sum(x in resting for x in deadlines),
        actualEligibleNightRisk=len(risk),actualRiskExhaustedAtNominalDeadline=baseline_deadline,
        actualRiskExposedRestByDeadline=len(early_rest),actualRiskReachedLitPulse=len(actual_exit),
        actualRiskPromotedAdult=survived,actualRiskEdible7=sum(child in actual_exit for child,_ in edible))

def view(c,a):
    x=root/f"r99-{c}-{a}"
    f0,h,start=CASES[c]
    expected={"allow","source","native.log","root-stages.json"}|({"layout.json"} if not f0 else set())
    assert validate(x,expected)==anchor
    d=marker(x/"native.log","R99_DAYS");d["layout"]=(x/"layout.json").read_text() if not f0 else None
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


    positive={
        "min10PreviouslyNativeNightRiskExhaustions":events[2]["actualRiskExhaustedAtNominalDeadline"]>=10,
        "min10DistinctNightRiskRootsRested":events[3]["actualRiskExposedRestByDeadline"]>=10,
        "nightRiskOriginalRootEdible7":events[3]["actualRiskEdible7"]>=1,
        "moreWholeEdibleThanQuarter":sums[3]["edible7"]>sums[2]["edible7"],
        "atLeast1000PhysicalNormalLifeSeeds":(not CASES[c][0] or sums[3]["seeds"]>=1000),
    }
    return dict(case=c,metrics=sums,events=events,weeklyActualAndNominal=typed,regressions=faults,
                positive=positive,materialInvariant=stock["initialWN"])

values=[harmonize(c) for c in CASES]
ordinary=values[2:]
founder=values[:2]
all_no_regressions=all(not any(v["regressions"].values()) for v in values)
qualifies=lambda v: all(v["positive"].values())
genuine_positive=all(qualifies(v) for v in ordinary) and any(qualifies(v) for v in founder)
all_1000=all(v["positive"]["atLeast1000PhysicalNormalLifeSeeds"] for v in founder)
pooled0=sum(v["metrics"][2]["edible7"] for v in values)
pooled1=sum(v["metrics"][3]["edible7"] for v in values)
good=all_1000 and all_no_regressions and genuine_positive and pooled1>pooled0 and 4*pooled1>=5*pooled0
result={"label":"R99_WARM_NIGHT_BIOLOGICAL_FIELD_ADMITTED_FOR_EXPANSION" if good else "R99_WARM_NIGHT_BIOLOGICAL_FIELD_NOT_ADMITTED",
       "release":False,"modes":MODES,"provenance":anchor[0],"cases":values,"pooledWholeEdible7":[pooled0,pooled1],
       "noRegressions":all_no_regressions,"atLeast1000BothF0":all_1000}
out.write_text(json.dumps(result,indent=2,sort_keys=True)+"\n")
print(result["label"])
for v in values:print(json.dumps(v,sort_keys=True))
