"""Independent scientific gate on exact real same-input native trajectories."""
import hashlib
import json
import re
import sys
from pathlib import Path

root,out=map(Path,sys.argv[1:3])
DAY=9600
MODES=("stock","crown","quarter","lateral")
CASES={"f0-spring":(100,17,3),"f0-autumn":(100,17,24),
       "m300-grass":(0,300,22),"m450-wetland":(0,450,2)}
SHA=re.compile(r"[a-f0-9]{64}")
BASE="0127a0eb063280737daaf1e87a01fd62d4c0063a"
assert {p.name for p in root.iterdir()}=={"r95-guard",*(f"r95-{c}-{a}" for c in CASES for a in MODES)}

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

g=root/"r95-guard"
anchor=validate(g,{"allow","source","predecessor.log","crown-guard.log","crowd-control.log","rooted-quarter.log","summary.json","lateral.log","lateral-summary.json"})
assert hashlib.sha256((g/"summary.json").read_bytes()).hexdigest()=="94f914f000d6522e0ee1dc509abc5cd20f0dbeb888d03ce72f8e0a22c0379ac6"
assert json.loads((g/"summary.json").read_bytes())["classification"]=="R92_NATIVE_ROOTED_QUARTER_FEASIBILITY_ONLY"
assert marker(g/"rooted-quarter.log","R92_NATIVE")==json.loads((g/"summary.json").read_bytes())["native"]
assert hashlib.sha256((g/"lateral-summary.json").read_bytes()).hexdigest()=="db5b641f375edc2d9b8465f06906a4f3bedb3de587d38319da9a228f5c1ea636"
assert marker(g/"lateral.log","R94_NATIVE")==json.loads((g/"lateral-summary.json").read_bytes())["native"]
assert all((g/f).read_text().count("test result: ok. 1 passed; 0 failed;")==1
           for f in ("predecessor.log","crown-guard.log","crowd-control.log","rooted-quarter.log","lateral.log"))

def event_check(raw,c,a,day):
    start=day*DAY
    assert raw["startTick"]==start
    h=CASES[c][1]
    assert raw["height"]==h
    r,p,sh=raw["roots"],raw["grownFull"],raw["genuineCoexistence"]
    records={}
    seed_ids=set()
    for seed,child,at,i,j,w0,w1,n in r:
        assert start<=at<=start+44*DAY and at%8==0
        assert i%h+1<h and j==i+1 and w0==w1+1 and n>=0
        assert child>seed>=0 and child not in records and seed not in seed_ids
        records[child]=(seed,at,i,j)
        seed_ids.add(seed)
    solar={}
    for child,at,i,vent,w0,w1,e in raw["solarWater"]:
        sid,born,s,bed=records[child]
        assert s==i and at>born and (at-born)%64==0 and at<=start+44*DAY
        assert vent<i and vent//h==i//h and w0==w1+1 and e>0
        solar.setdefault(child,[]).append(at)
    roots=set()
    counted=set(raw["eligibleMicroSeedIDs"])
    assert len(counted)==len(raw["eligibleMicroSeedIDs"]) and counted<=seed_ids
    actual_side={}
    for child,seed,birthed,at,origin,i,j,n0,n1,sourcew,targetw,body_count in raw["actualLateral"]:
        assert child not in actual_side and records[child][:3]==(seed,birthed,origin)
        assert at>birthed and i%h==origin%h and abs(i-origin)==h and j==i+1
        assert n0==n1+1 and targetw>0 and sourcew>=0 and body_count>=2
        actual_side[child]=(seed,birthed,at,i,j,n0,n1)
    opportunities={}
    for child,seed,at,origin,i,j,body_count,n,w in raw["firstOpportunity"]:
        assert child not in opportunities and records[child][0]==seed and records[child][2]==origin
        assert records[child][1]<at<=start+44*DAY and i%h==origin%h and abs(i-origin)==h and j==i+1
        assert body_count>=2 and n>0 and w>0
        opportunities[child]=(seed,at,origin,i,j)
    for child,seed,birthed,at,i,j,n0,n1,stamp in p:
        assert child not in roots
        if child in actual_side:
            assert actual_side[child]==(seed,birthed,at,i,j,n0,n1, )
            assert child in opportunities and opportunities[child][1]<=at
        else:
            assert records[child]==(seed,birthed,i,j)
        assert birthed<at<=start+44*DAY and n0==n1+1 and stamp>0
        assert child in solar and max(solar[child])<=at
        roots.add(child)
    assert set(actual_side)<=roots
    mult=set()
    for at,i,one,two in sh:
        assert records[one][1]<=at==records[two][1] and i==records[one][2]==records[two][2]
        assert one!=two
        if all(records[z][0] in counted for z in (one,two)):mult.add(i)
    edible=raw["eligibleQuarterAdultSevenDayEdible"]
    assert len({x[0] for x in edible})==len(edible)
    for child,seed in edible:
        assert child in roots and records[child][0]==seed and seed in counted
        assert start+7*DAY<=records[child][1]+7*DAY<=start+44*DAY
    if a not in ("quarter","lateral"):
        assert not(r or p or sh or counted or edible or solar or opportunities)
    if a!="lateral":assert not actual_side
    if a in ("stock","quarter","lateral"):assert not raw["stockWholePayments"],"wrong architecture used"
    return dict(microRoots=len(r),genuineCoexistence=len(sh),eligibleRealCrowdedSites=len(mult),
                genuineAdults=len(p),qualifyingPromotedEdible7=len(edible),eligibleNativeRoots=len(counted),
                firstNaturalOpportunities=len(opportunities),eligibleNaturalOpportunities=sum(v[0] in counted for v in opportunities.values()),
                committedSideAdults=len(actual_side),eligibleSideAdults=sum(v[0] in counted for v in actual_side.values()),
                qualifyingSideEdible7=sum(child in actual_side for child,_ in edible))

def view(c,a):
    x=root/f"r95-{c}-{a}"
    f0,h,start=CASES[c]
    expected={"allow","source","native.log","root-stages.json"}|({"layout.json"} if not f0 else set())
    assert validate(x,expected)==anchor
    d=marker(x/"native.log","R95_DAYS");d["layout"]=(x/"layout.json").read_text() if not f0 else None
    assert (d["case"],d["arm"],d["normalAge"],d["founders"])==(c,a,True,f0)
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
    assert d["days"][44]["small"]["lateralPromoted"]==z["committedSideAdults"]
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
    requirement=(
        (sums[3]["seeds"]>=1000 and sums[3]["edible7"]>sums[2]["edible7"] and events[3]["qualifyingSideEdible7"]>0)
        if CASES[c][0] else
        (events[2]["eligibleNaturalOpportunities"]>=2 and events[3]["eligibleSideAdults"]>=2
         and events[3]["qualifyingSideEdible7"]>=1 and sums[3]["edible7"]>sums[2]["edible7"])
    )
    return dict(case=c,metrics=sums,events=events,weeklyActualAndNominal=typed,regressions=faults,
                requirement=requirement,materialInvariant=stock["initialWN"])

values=[harmonize(c) for c in CASES]
good=all(v["requirement"] and not any(v["regressions"].values()) for v in values)
result={"label":"R95_LATERAL_OUTGROWTH_FIELD_ADMITTED_FOR_EXPANSION" if good else "R95_LATERAL_OUTGROWTH_FIELD_NOT_ADMITTED",
       "release":False,"modes":MODES,"provenance":anchor[0],"cases":values}
out.write_text(json.dumps(result,indent=2,sort_keys=True)+"\n")
print(result["label"])
for v in values:print(json.dumps(v,sort_keys=True))
