from pathlib import Path
from hashlib import sha256
from statistics import mean
import json, os, sys

P=Path(sys.argv[1]);O=Path(sys.argv[2]);T=9600
cases={"m300-s":(300,0),"m300-u":(300,10),"lake450-s":(450,0),"m450-u":(450,10)}
arms=("stock","normal","age-off")
def load(f):return json.loads(f.read_bytes())
def checked(d):
    m={}
    for line in (d/"evidence.sha256").read_text().splitlines():
        h,k=line.split("  ",1);p=d/k
        assert not p.is_symlink() and p.resolve().is_relative_to(d.resolve()) and ".." not in Path(k).parts and p not in m
        assert sha256(p.read_bytes()).hexdigest()==h;m[p]=h
    assert set(m)=={f for f in d.rglob("*") if f.is_file() and f.name!="evidence.sha256"}
    s=(d/"source").read_text().splitlines()
    assert len(s)==3 and s[0]==os.environ["GITHUB_SHA"] and len(s[1])==40 and s[2]=="0127a0eb063280737daaf1e87a01fd62d4c0063a"
    assert sha256((d/"Cargo.lock").read_bytes()).hexdigest()=="d9da96469540b2ca4a8849c567ef226e497addfd6c091976cdddef195b525dff"
    assert (d/"rustc.txt").read_text().strip()=="rustc 1.100.1 (20ddd0171 2026-11-25)"
    return s,sha256((d/"evidence.sha256").read_bytes()).hexdigest()

g=P/"r136-guard";source,guard=checked(g);lab=load(g/"guard.json")
assert lab["verdict"]["passedTestOnly"] and lab["physicalPhase"]["actualThawTemperature"]==0
assert 3<=lab["physicalPhase"]["nativeWarmTemperature"]<=42 and lab["reference"]["exactEmptyState"]
assert set(x.name for x in P.iterdir())=={"r136-guard"}|{f"r136-{c}-{a}" for c in cases for a in arms}
def parse(c,a,n,d0):
    d=P/f"r136-{c}-{a}";s,h=checked(d);assert s==source
    v=load(d/"native.json");o=v["opening"];pts=v["days"]
    assert v["label"]==o["label"]==c and v["arm"]==a and o==load(d/"open.json")
    assert o["n"]==n and o["openingTick"]==d0*T and len(pts)==29 and len(o["picked"])==8
    geo=load(d/"geometry-attempts.json")
    assert geo["label"]==c and geo["attempts"][-1]["seed"]==o["seed"] and geo["attempts"][-1]["cohort"]==8
    assert all(x["largest"]<100 or x["cohort"]<8 or x["openingSeed"]==0 for x in geo["attempts"][:-1])
    assert o["largest"]>=100 and o["openingSeed"]>0
    start=pts[0]["tick"];prior=[0]*6
    for j,x in enumerate(pts):
        assert x["day"]==j and x["tick"]==start+j*T and x["budget"]==[o["W"],o["N"]]
        assert x["nativeW"]==o["W"] and x["nativeN"]+x["algae"]["alive"]+x["algae"]["stranded"]==o["N"]
        assert x["nontestingAge"] is True and len(x["oldState"])==64
        assert len(x["typedActualMeals"])==6 and all(q>=z for q,z in zip(x["typedActualMeals"],prior))
        prior=x["typedActualMeals"]
    born=v["payments"];bod=v["bodies"];ret=v["returns"];lost=v["stranded"]
    assert len(v["parents"])==(0 if a=="stock" else 8)
    assert v["parents"]==bod[:len(v["parents"])]
    assert len(born)==len(bod) and all(i==p[2] and p[4]-p[5]==1 for i,p in enumerate(born))
    assert len({r[1] for r in ret})==len(ret) and all(r[4]-r[3]==1 for r in ret)
    assert len({p[1] for p in lost})==len(lost)
    for j,b in enumerate(bod):
        p=born[j];assert p[0]==b["birth"] and p[1]==b["parent"] and p[3]==b["anchor"]
        if j<8:assert b["parent"] is None and b["site"]==o["picked"][j] and b["birth"]==start
        else:
            i=b["parent"];assert 0<=i<j and bod[i]["birth"]+T//2<=b["birth"]<=(bod[i]["end"] or pts[-1]["tick"])
        if b["end"] is not None:
            matches=[r for r in ret if r[1]==j]+[r for r in lost if r[1]==j]
            assert len(matches)==1 and matches[0][0]==b["end"]
    for row in pts:
        tick=row["tick"];al=row["algae"]
        bodies=[b for b in bod if b["birth"]<=tick]
        living=[b for b in bodies if b["end"] is None or b["end"]>tick]
        paid=sum(q[0]<=tick for q in born);returned=sum(q[0]<=tick for q in ret);stranded=sum(q[0]<=tick for q in lost)
        assert al["paidBodies"]==len(bodies)==paid
        assert al["returned"]==returned and al["stranded"]==stranded and al["alive"]==len(living)==paid-returned-stranded
        assert 0<=al["physicalWetOriginal"]<=al["physicalWet"]<=al["alive"]
        assert al["physicalWetOriginal"]<=sum(b["parent"] is None for b in living)
    leads=[(j,b) for j,b in enumerate(bod) if j>=8 and b["parent"]<8]
    assert all(j in {j for j,_ in leads} for j in v["algaeDirectWetOwnAge1"])
    if a=="stock":assert not born and not ret and not lost
    if a=="normal":assert all(r["end"] is not None for r in v["parents"])
    if a=="age-off":assert all(r["status"]!="expired" for r in bod)
    roots=v["directGrassOwnAge7"]
    assert len({r[1] for r in roots})==len(roots) and all(start<r[2]<=start+21*T and 7*T<=r[3]-r[2]<8*T for r in roots)
    duration=[(p["end"] or pts[-1]["tick"])-p["birth"] for p in v["parents"]]
    metrics=dict(realOriginalIndividuals=len(duration),durationObservedTick=duration,meanObservedTick=mean(duration) if duration else None,
        censored=sum(p["end"] is None for p in v["parents"]),revivedWetDirect1=len(v["algaeDirectWetOwnAge1"]),
        trueDirect=len(leads),distinctAlgalParentsWithChildren=len({b["parent"] for _,b in leads}),
        laterWetWithAlgae=sum(pts[j]["algae"]["physicalWet"]>0 for j in range(21,29)),stranded=len(lost),
        trueGrassSeed=pts[-1]["seed"],trueGrassRooted7=len(roots),trueGrassEdible7=sum(q[4] for q in roots),
        lateFoliage=sum(x["foliage"] for x in pts[21:]),lateFungi=sum(x["fungi"] for x in pts[21:]),
        lateMites=sum(x["mites"] for x in pts[21:]),trueNewMites=pts[-1]["mitesTrue"],
        lateLiquid=sum(x["water"] for x in pts[21:]))
    return v,metrics,h

def retained(c,n):return n>=c-1 or 5*n>=4*c
result=[]
for c,(n,d0) in cases.items():
    z={a:parse(c,a,n,d0) for a in arms}
    (a,stock,ha),(b,normal,hb),(d,noage,hd)=[z[k] for k in arms]
    assert a["opening"]==b["opening"]==d["opening"] and a["startHash"]==b["startHash"]==d["startHash"]
    assert b["days"][:3]==d["days"][:3]  # until first possibly different original 3-day death
    keys=("trueGrassSeed","trueGrassRooted7","trueGrassEdible7","lateFoliage","lateFungi","lateMites","trueNewMites","lateLiquid")
    def harm(arm,trial):
        h=[f"{arm}:{k}" for k in keys if not retained(stock[k],z[arm][1][k])]
        for day in (7,14,21,28):
            for i in range(6):
                x=a["days"][day]["typedActualMeals"][i]-a["days"][day-7]["typedActualMeals"][i]
                y=trial["days"][day]["typedActualMeals"][i]-trial["days"][day-7]["typedActualMeals"][i]
                if not retained(x,y):h.append(f"{arm}:actualMealWeek{day//7}#{i}")
        return h
    harms=harm("normal",b)+harm("age-off",d)
    biological=(normal["trueDirect"]>=8 and normal["distinctAlgalParentsWithChildren"]>=4
        and normal["revivedWetDirect1"]>=4 and normal["laterWetWithAlgae"]>=4)
    life=5*noage["meanObservedTick"]>=6*normal["meanObservedTick"] and normal["meanObservedTick"]>0
    qualified=biological and life and not normal["stranded"] and not noage["stranded"] and not harms
    result.append(dict(case=c,size=n,stock=stock,normal=normal,ageOff=noage,lifespanLowerBoundRequirement=life,
        qualified=qualified,biological=biological,harms=harms,archives=[ha,hb,hd]))
pass_all=all(x["qualified"] for x in result)
out=dict(status="R136_NATURAL_PRODUCER_ADMITTED_NOT_RELEASE" if pass_all else "R136_NATURAL_PRODUCER_NOT_ADMITTED",
    cases=result,source=source,guard=guard)
O.write_text(json.dumps(out,indent=2,sort_keys=True)+"\n")
print(out["status"]);sys.exit(0 if pass_all else 2)
