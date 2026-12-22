"""Independent scientific gate on exact real same-input native trajectories."""
import hashlib
import json
import re
import sys
from pathlib import Path

root,out=map(Path,sys.argv[1:3])
DAY=9600
MODES=("off","on")
CASES={"f0-autumn":(100,17,25),
       "m300-grass":(0,300,25),"m450-wetland":(0,450,5)}
SHA=re.compile(r"[a-f0-9]{64}")
BASE="0127a0eb063280737daaf1e87a01fd62d4c0063a"
assert {p.name for p in root.iterdir()}=={"r100-guard",*(f"r100-{c}-{a}" for c in CASES for a in MODES)}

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


g=root/"r100-guard"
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



def view(case,arm):
    p=root/f"r100-{case}-{arm}"
    f0,h,day=CASES[case]
    expected={"allow","source","native.log","root-stages.json"}|({"layout.json"} if not f0 else set())
    assert validate(p,expected)==anchor
    r=marker(p/"native.log","R100_DAYS")
    assert (p/"native.log").read_text().count("test result: ok. 1 passed; 0 failed;")==1
    assert (r["case"],r.pop("arm"),r["normalAge"],r["founders"])==(case,arm,True,f0)
    assert [x["d"] for x in r["days"]]==list(range(45))
    assert all(x["closed"]==[r["initialWN"][0],4*r["initialWN"][1]] for x in r["days"])
    if not f0:
        m=json.loads((p/"layout.json").read_bytes())
        assert (m["label"],m["size"],m["absoluteDay"],[m["W"],m["N"]])==(case,h,day,r["initialWN"])
        assert m["S"]>0 and SHA.fullmatch(m["cells"]) and SHA.fullmatch(m["heat"])
        r["exactLayoutData"]=(p/"layout.json").read_text()
    z=json.loads((p/"root-stages.json").read_bytes())
    led=z.pop("exitObservation")
    assert z["height"]==h and z["startTick"]==day*DAY
    if arm=="off":assert not any(led.values())
    return r,z,led

def adjudicate(case):
    off,low,_=view(case,"off")
    on,high,row=view(case,"on")
    assert off==on and low==high,"nonmutating source emitters must leave every native meter/architecture trajectory unchanged"
    known={}
    cases={}
    valid={0,1,2,3,4,5,6,7,8,9,11,12,13,14,15,16,17,18,19,20,21,22,23,24,25,26,27,28}
    h=high["height"];end=high["startTick"]+44*DAY
    roots={p[1]:(p[0],p[2],p[3]) for p in high["roots"]}
    grown=set(p[0] for p in high["grownFull"])
    ended=dict(high["rootEndTickOrCensored"])
    assert len(roots)==len(high["roots"]) and len(ended)==len(high["rootEndTickOrCensored"]) and set(ended)==set(roots)
    expected={id for id,when in ended.items() if when is not None and id not in grown}
    seeds=set(high["eligibleMicroSeedIDs"])
    for id,seed,tick,born,i,kind,coarse,rb,soil,heat,water,n,temp,vigor in row["ended"]:
        assert id in expected and id not in known and roots[id]==(seed,born,i)
        assert born<tick<=end and ended[id]==[tick,kind==0]
        assert kind in (0,1,2,3) and coarse in valid and (soil in valid or soil==-1)
        assert (soil==-1)==(i%h==h-1)
        assert 0<=rb<=255 and 0<=water<=255 and 0<=n<=255 and 0<=vigor<=100
        assert -32768<=heat<=32767 and -32768<=temp<=32767
        anchor=soil==22 and heat>0
        if kind==0:
            assert coarse==0 and anchor and vigor==0
            label="exhausted"
        elif kind==2:label="hazard"
        elif kind==3:label="expired"
        else:
            assert coarse!=0 or not anchor
            if not anchor and coarse!=0:
                label="coarse_and_bed_lost"
            elif not anchor:
                label="soil_cold" if soil==22 else "soil_type_lost"
            elif coarse==20 and rb==128:
                label="humid_vapor_own_species_and_tag"
            elif coarse==21:label="cloud"
            elif coarse in (4,20):label="other_gas_or_hot_vapor"
            elif coarse==3:label="liquid"
            elif coarse in (15,24):label="actual_mobile_animal"
            else:label="other_hard_or_tissue"
        known[id]=(tick,i,label,seed,coarse,soil,heat)
        if seed in seeds:cases[label]=cases.get(label,0)+1
    assert set(known)==expected
    replay={}
    by_active_close={}
    for id,tick,i in row["warmSoilAndEmptyWithin64"]:
        assert id in known and id not in replay
        old,j,label,seed,coarse,soil,heat=known[id]
        assert label not in ("exhausted","hazard","expired","coarse_and_bed_lost","soil_cold","soil_type_lost")
        assert coarse!=0 and soil==22 and heat>0 and old<tick<=min(end,old+64) and i==j
        replay[id]=(tick-old,label)
        if seed in seeds:by_active_close[label]=by_active_close.get(label,0)+1
    occurrence={}
    for group,components in {
          "ordinary_water_gas":("humid_vapor_own_species_and_tag","cloud"),
          "actual_mobile_animal":("actual_mobile_animal",),
      }.items():
        observed=sum(cases.get(k,0) for k in components)
        reopened=sum(by_active_close.get(k,0) for k in components)
        # Fully observed temporary material only. Small n or rare cells
        # cannot trigger a policy design on their own.
        unprotected_nonexhausted=sum(v for k,v in cases.items() if k not in ("exhausted","hazard","expired"))
        occurrence[group]=dict(actualTemporary=reopened,allPhysicalInterruption=observed,
            supportOnly=reopened>=10 and 4*reopened>=unprotected_nonexhausted)
    return dict(case=case,nativeByteEquivalent=True,rawTruePreWholeEndings=len(known),eligiblePhysicallyEnded=sum(cases.values()),
        exactMaterials=cases,reopenedWithinNative64=by_active_close,
        eligibleByPlacementAndObserver=occurrence,traceHighWater=sum(x[5]==1 and x[6]==3 for x in row["ended"]),
        initial=on["initial"],last=on["last"],initialWN=on["initialWN"],physicalDirectSeeds=on["days"][44]["seeds"],
        trueWholeRootEdible7=on["days"][44]["edible7"])

values=[adjudicate(x) for x in CASES]
natural=values[1:]
supported=[key for key in ("ordinary_water_gas","actual_mobile_animal") if all(v["eligibleByPlacementAndObserver"][key]["supportOnly"] for v in natural)]
result={"label":"R100_INTERVAL_TEMPORARY_MATERIAL_SCOPED_EVIDENCE_ONLY" if supported else "R100_NO_TEMPORARY_MATERIAL_REPAIR_SCOPE",
 "validForRelease":False,"supportedForIndependentGuardOnly":supported,"cases":values}
out.write_text(json.dumps(result,indent=2,sort_keys=True)+"\n")
print(result["label"])
for v in values:print(json.dumps(v,sort_keys=True))
