from hashlib import sha256
from pathlib import Path
import json,os,sys
R=Path(sys.argv[1]);OUT=Path(sys.argv[2]);T=9600
SPECS={"g300-u":(300,"grassland","summer",10),"w300-a":(300,"wetland","autumn",20),
       "g450-a":(450,"grassland","autumn",20),"w450-u":(450,"wetland","summer",10)}
def read(p):return json.loads(p.read_bytes())
def checked(d):
    p=d/"evidence.sha256";seen={}
    for ln in p.read_text().splitlines():
        h,r=ln.split("  ",1);f=d/r
        assert not f.is_symlink() and f.resolve().is_relative_to(d.resolve()) and f not in seen
        assert sha256(f.read_bytes()).hexdigest()==h;seen[f]=h
    assert set(seen)=={f for f in d.rglob("*") if f.is_file() and f!=p}
    source=(d/"source").read_text().splitlines()
    assert len(source)==3 and source[0]==os.environ["GITHUB_SHA"] and len(source[1])==40
    assert source[2]=="0127a0eb063280737daaf1e87a01fd62d4c0063a"
    assert sha256((d/"Cargo.lock").read_bytes()).hexdigest()=="d9da96469540b2ca4a8849c567ef226e497addfd6c091976cdddef195b525dff"
    assert (d/"rustc.txt").read_text().strip()=="rustc 1.100.1 (20ddd0171 2026-11-25)"
    return source,sha256(p.read_bytes()).hexdigest()
source,guard=checked(R/"r144-guard")
g=read(R/"r144-guard"/"guard.json")
assert g["noPhysicsChange"] and g["nativeLiveLastSupport"]["native"]["events"][0]["sameOwnerNativeDetachedWithin8"][1]=="Detached"
assert g["nativeAlternativeStillAttached"]["native"]["events"][0]["sameOwnerNativeDetachedWithin8"] is None
assert g["nativeBareSwap"]["native"]["bareAbove"]==1
assert {p.name for p in R.iterdir()}=={"r144-guard"}|{f"r144-world-{c}-{a}" for c in SPECS for a in ("on","off")}
results=[]
for c,(n,env,season,d0) in SPECS.items():
    z={}
    for a in ("on","off"):
        d=R/f"r144-world-{c}-{a}";sg,h=checked(d);assert sg==source
        v=read(d/"native.json");o=v["opening"]
        assert v["case"]==c and v["arm"]==a and v["normalAge"] and o==read(d/"opening.json")
        assert [o[k] for k in ("n","env","season","openingTick")]==[n,env,season,d0*T]
        assert o["Seed"]>0 and (o["Water"]>0 if env=="wetland" else o["Water"]>=0) and o["seed"].startswith("R144-fresh-bank-soil-root-coupling-")
        assert len(v["checkpoints"])==43
        for j,(tick,q,r,wn) in enumerate(v["checkpoints"]):
            assert tick==(d0+j)*T and len(q)==64 and 0<=r and wn==[o["W"],o["N"]]
        assert (v["nativeObserver"] is None)==(a=="off")
        z[a]=(v,h)
    b,k=z["off"];m,h=z["on"]
    assert b["opening"]==m["opening"] and b["checkpoints"]==m["checkpoints"]
    trace=m["nativeObserver"];events=trace["events"]
    assert trace["allTrueSwaps"]==trace["bareAbove"]+trace["abovePlant"]
    assert len(events)==trace["abovePlant"]
    seen=set();with_opening=set();with_two=set();with_minimal=set();lost=set();eligible=set();eligible_days=set()
    for e in events:
        i=e["from"];j=e["to"];id=e["owner"];t=e["tick"];alt=e["structuralAlternatives"];root=e["actualOwnerFinish"]
        mN,w,heat=e["realSoil"]
        assert i+1==j and 0<=i<j<n*n and 0<e["depth"]==i%n<n-1
        assert e["shoot"]==i-1 and 0<=alt and 0<=mN<=15 and 0<=w<=6 and -1000<=heat<=1000
        assert e["rootedPlantBirth"]<=t and d0*T<=t<=(d0+42)*T
        assert (t,i,id) not in seen;seen.add((t,i,id))
        assert not e["sideOverSoil"] or e["sideSoil"]
        d=e["sameOwnerNativeDetachedWithin8"]
        if d is not None:
            assert d==root and d[1]=="Detached" and 0<=d[0]-t<=8
            lost.add(id)
        if not e["sameOpeningSeedFamily"]:continue
        with_opening.add(id)
        if e["sideOverSoil"]:with_two.add(id)
        if alt==0:with_minimal.add(id)
        if e["sideOverSoil"] and alt==0 and heat>0 and w>0 and d is not None:
            eligible.add(id);eligible_days.add((t-d0*T)//T)
    # Witness a meaningful stock opportunity before any rooted-cohesion test.
    ok=len(eligible)>=6 and len(eligible_days)>=2 and 4*len(eligible)>=len(with_opening)
    results.append(dict(case=c,size=n,seed=m["opening"]["seed"],nativeByteEquivalent=True,actualOverall=trace["allTrueSwaps"],
       actualGrassContact=trace["abovePlant"],openingFamilyIdentities=len(with_opening),sideSoilWithSupportingSoil=len(with_two),
       noOtherReachableSubstrate=len(with_minimal),measuredOwnerDetachedWithin8=len(lost),eligibleIdentities=len(eligible),
       eligibleNativeDays=len(eligible_days),wetlandPrecondition=ok,archives=[k,h]))
ok=all(x["wetlandPrecondition"] for x in results if x["case"].startswith("w"))
status="R144_PHYSICAL_ROOT_COHESION_HAS_ORDINARY_EXPOSURE" if ok else "R144_NO_BROAD_ROOTED_SOIL_SCOPE"
OUT.write_text(json.dumps(dict(status=status,cases=results,source=source,rawGuard=guard,
    noPhysicsChange=True,notCounterfactualSurvivalOrRelease=True),sort_keys=True,indent=2)+"\n")
print(status)
