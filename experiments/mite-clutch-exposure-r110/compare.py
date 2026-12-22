import hashlib,json,os,re,sys
from pathlib import Path
D=9600
PARENT="0127a0eb063280737daaf1e87a01fd62d4c0063a"
CASES=["mites100-spring","mites100-summer","mites100-autumn","mites100-winter",
 "wild300-grass","wild450-wet","wild300-wet-fresh","wild450-grass-fresh"]
NAT={
 "wild300-grass":("spring",300,"grassland"),"wild450-wet":("autumn",450,"wetland"),
 "wild300-wet-fresh":("summer",300,"wetland"),"wild450-grass-fresh":("spring",450,"grassland")}
sha=lambda b:hashlib.sha256(b).hexdigest()
def flag(b):return isinstance(b,str) and re.fullmatch("[a-f0-9]{64}",b)
def log(src,tag):
    s=src.read_text()
    assert s.count("test result: ok. 1 passed; 0 failed;")==1
    s,=re.findall(r"(?m)^(?:test [a-zA-Z0-9_:]+ \.\.\. )?"+tag+r" (\{[^\n]+\})$",s)
    return json.loads(s)
def finish(o,d):
    Path(d).write_text(json.dumps(o,sort_keys=True,indent=2)+"\n")
    print(json.dumps(o,sort_keys=True))
def event(q,w,h):
    a,b,c=q["source"],q["first"],q["second"]
    assert len({a,b,c})==3 and all(0<=x<w*h for x in [a,b,c])
    assert all(abs(a//h-o//h)<=1 and abs(a%h-o%h)<=1 for o in [b,c])
    assert q["child"]>q["parent"]>=0 and 72<=q["parent_e"]<=100 and 3<=q["parent_w"]<=6 and 2<=q["parent_n"]<=14
    stamp=q["age_stamp"];assert 0<=q["unused_second_stamp"]<=65535
    assert stamp>0 and q["tick"]%(D//8)==((stamp-1)*37*8)%(D//8)
def guard(o):
    assert o["neverWritesSimulation"] and not o["newEcologyRule"]
    cases=o["cases"];assert [x["mode"] for x in cases]==["valid","water","mineral","room"]
    for k,q in enumerate(cases):
        a=q["count"];assert q["parity"]
        assert (a["actualPaidStockBirths"],a["actualExtraBudget"],a["actualSecondSite"],a["both"])==[
            (1,1,1,1),(1,0,1,0),(1,0,1,0),(1,1,0,0)][k]
        if k==0:
            e,=a["events"]
            event(e,a["width"],a["height"]);assert e["original"] and a["eligibleOriginalOwners"]==[e["parent"]]
        else:assert a["events"]==[]
if sys.argv[1]=="guard":
    a=log(Path(sys.argv[2]),"R110_GUARD");guard(a);finish(a,sys.argv[3]);sys.exit(0)
w=Path(sys.argv[1]); exact=os.environ["GITHUB_SHA"]
ex={"r110-guard"}|{f"r110-{c}-{a}" for c in CASES for a in ["off","on"]}
assert {p.name for p in w.iterdir()}==ex
def validate(d):
    hits={}
    for l in (d/"evidence.sha256").read_text().splitlines():
        h,k=l.split("  ./",1);assert re.fullmatch(r"[a-zA-Z0-9_.-]+",k) and ".." not in k and k not in hits
        assert h==sha((d/k).read_bytes());hits[k]=h
    assert set(hits)=={x.name for x in d.iterdir()}-{"evidence.sha256"}
    s=(d/"source").read_text().splitlines()
    assert s[0]==exact and s[2]==PARENT
    return s[:3]
a=validate(w/"r110-guard")
g=(w/"r110-guard/guard.json").read_bytes()
guard(json.loads(g));assert json.loads(g)==log(w/"r110-guard/native.log","R110_GUARD")
def field(c,arm):
    d=w/f"r110-{c}-{arm}";assert validate(d)==a
    f=log(d/"native.log","R110_CASE");q=json.loads((d/"events.json").read_text())
    assert (f.pop("arm"),f["case"],f["originalNormal"],q["enabled"])==(arm,c,True,arm=="on")
    assert [z["d"] for z in f["days"]]==list(range(29))
    assert all(z["wn"]==f["initialWN"] and flag(z["state"]) for z in f["days"])
    figs={r["owner"]:r for r in f["roster"]}
    assert len(figs)==len(f["roster"])==(0 if c in NAT else 100)
    orig={}
    for i,r in figs.items():
        assert r["trueBirthTick"]==f["start"] and f["start"]<=r["end"][0]<=f["start"]+8*D
        for j,t in r["realDirectChildren"]:
            assert j not in orig and j>i and f["start"]<=t<=r["end"][0]
            orig[j]=(i,t)
    assert len(orig)<=f["days"][-1]["newMite"]
    if c in NAT:
        f["layout"]=m=json.loads((d/"layout.json").read_text())
        assert (m["startSeason"],m["size"],m["environment"])==NAT[c]
        assert (q["width"],q["height"])==(m["size"],m["size"])
        assert m["openingTicks"]==f["start"] and [m["W"],m["N"]]==f["initialWN"] and m["S"]>0
        assert flag(m["cells"]) and flag(m["heat"])
    else:
        assert (q["width"],q["height"])==(501,19)
    eligible=q["both"];paid=q["actualExtraBudget"];room=q["actualSecondSite"];all_b=q["actualPaidStockBirths"]
    assert 0<=eligible<=min(paid,room)<=max(paid,room)<=all_b and eligible==len(q["events"])
    assert q["eligibleAllOwners"]==sorted({z["parent"] for z in q["events"]})
    assert q["eligibleOriginalOwners"]==sorted({z["parent"] for z in q["events"] if z["original"]})
    if arm=="off":
        assert not all_b and q["actualTrackedOriginalChildren"]==[]
    else:
        assert all_b==f["days"][-1]["newMite"] and q["actualTrackedOriginalChildren"]==sorted(orig)
        old=f["start"]
        seen=set()
        for z in q["events"]:
            assert old<=z["tick"]<=f["start"]+28*D and z["child"] not in seen
            old=z["tick"];seen.add(z["child"])
            assert z["original"]==(z["child"] in orig)
            if z["original"]:assert orig[z["child"]]==(z["parent"],z["tick"])
            event(z,q["width"],q["height"])
    return f,q,len(orig)
rows=[]
for c in CASES:
    (a1,_,d1),(a2,q,d2)=[field(c,arm) for arm in ("off","on")]
    assert a1==a2 and d1==d2
    n=q["actualPaidStockBirths"];both=q["both"];owners=len(q["eligibleAllOwners"])
    rows.append(dict(case=c,matchedPhysicalStock=True,founders=len(a2["roster"]),
      actualOriginalChildren=d2 if c not in NAT else None,actualTotalStockBirths=n,
      stockWithExtraMineralAndWater=q["actualExtraBudget"],stockWithSecondPhysicalSite=q["actualSecondSite"],eligibleBoth=both,
      distinctOriginalParents=len(q["eligibleOriginalOwners"]),distinctAllParents=owners,
      provisionalMapExposure=(owners>=8 and n>0 and both*10>=n) if c in NAT else None))
maps=[x["case"] for x in rows if x["provisionalMapExposure"]]
passed=all(any(NAT[k][1]==size for k in maps) for size in (300,450)) and any(k.endswith("fresh") for k in maps)     and sum(x["distinctOriginalParents"]>=5 for x in rows if x["founders"]==100)>=2
finish(dict(allEightMatchedStock=True,actualOffspringRuleChanged=False,classification="R110_ACTUAL_PAID_SCOPE_TO_TEST" if passed else "R110_ACTUAL_PAID_SCOPE_INSUFFICIENT",
    neverAdditionalBirths=True,notFullReproductionOrRelease=True,rows=rows),sys.argv[2])
