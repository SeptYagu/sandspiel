from pathlib import Path
from hashlib import sha256
from fractions import Fraction
from statistics import mean
import json, os, sys

ROOT=Path(sys.argv[1]);O=Path(sys.argv[2]);T=9600
CASES={"m300-a":300,"m300-b":300,"m450-a":450,"m450-b":450}
ARMS=("stock","algae","normal","age-off")
def read(f):return json.loads(f.read_bytes())
def checked(d):
    pieces={}
    manifest=d/"evidence.sha256"
    for line in manifest.read_text().splitlines():
        h,k=line.split("  ",1);f=d/k
        assert not f.is_symlink() and f.resolve().is_relative_to(d.resolve()) and ".." not in Path(k).parts and f not in pieces
        assert sha256(f.read_bytes()).hexdigest()==h;pieces[f]=h
    assert set(pieces)=={p for p in d.rglob("*") if p.is_file() and p!=manifest}
    source=(d/"source").read_text().splitlines()
    assert len(source)==3 and source[0]==os.environ["GITHUB_SHA"] and len(source[1])==40
    assert source[2]=="0127a0eb063280737daaf1e87a01fd62d4c0063a"
    assert sha256((d/"Cargo.lock").read_bytes()).hexdigest()=="d9da96469540b2ca4a8849c567ef226e497addfd6c091976cdddef195b525dff"
    assert (d/"rustc.txt").read_text().strip()=="rustc 1.100.1 (20ddd0171 2026-11-25)"
    return source,sha256(manifest.read_bytes()).hexdigest()

g=ROOT/"r140-guard";source,guard=checked(g)
for name,expected in {'native.json': 'ab68f69afca77acb0bf3642786673c44fd89b9a6ae11c1c3454f7c6ee5133a72', 'food-edge.json': '0316274dca0a9ff3350b8ad46e40619002d85484c6ae83b6c70d5d4b1da0b492', 'generation.json': 'cc62d349e5a91316fe0c8f898a3783373d2bfe454ea909fc314771d5ad406ac2', 'sediment.json': '6beb37c99adfe64d8be1305387633f869c37eb624a8e4e859509c1fb3a167f66'}.items():
    assert sha256((g/name).read_bytes()).hexdigest()==expected
assert read(g/"native.json")["verdict"]["passedTestOnly"]
assert read(g/"food-edge.json")["verdict"]["passedPhysicalFeedingOnly"]
assert read(g/"generation.json")["verdict"]["nativePaidIndependentGeneration"]
sg=read(g/"sediment.json")
assert sg["verdict"]["actualNativeSedimentPass"]
assert len(sg["settled"]["realSoilSettlement"])==1 and len(sg["solid-separation"]["stillPhysicallyHeld"])==1
assert set(p.name for p in ROOT.iterdir())=={"r140-guard"}|{f"r140-{c}-{a}" for c in CASES for a in ARMS}

def parse(c,a,n):
    d=ROOT/f"r140-{c}-{a}";s,h=checked(d);assert s==source
    v=read(d/"field.json");o=v["opening"];ds=v["days"]
    assert v["label"]==o["label"]==c and v["arm"]==a and o==read(d/"open.json")
    assert o["n"]==n and o["openingTick"]==0 and o["season"]=="spring" and len(o["picked"])==8
    geo=read(d/"geometry-attempts.json");attempts=geo["attempts"]
    assert geo["label"]==c and 0<len(attempts)<=24 and attempts[-1]["seed"]==o["seed"] and attempts[-1]["cohort"]==8
    assert all(w["seed"]==f"eco07-fresh-r140-{c}-{i:02}" for i,w in enumerate(attempts,1))
    assert all(w["largest"]<100 or w["cohort"]<8 or w["openingSeed"]==0 for w in attempts[:-1])
    assert o["largest"]>=100 and o["openingSeed"]>0
    assert len(ds)==43 and len(v["phases"])==337
    for j,w in enumerate(v["phases"]):assert w==[j*T//8,[o["W"],o["N"]]]
    prev=[0]*6
    for j,w in enumerate(ds):
        p=w["producer"];z=w["grazer"]
        assert w["day"]==j and w["tick"]==j*T and w["nativeW"]==o["W"] and w["terrestrialNormalAge"] is True
        assert w["nativeN"]+p["alive"]+p["stranded"]+z["heldN"]+z["residueN"]==o["N"]
        assert 0<=p["wet"]<=p["alive"] and 0<=z["wet"]<=z["alive"] and len(w["oldState"])==64
        assert len(w["typedMeals"])==6 and all(x>=y for x,y in zip(w["typedMeals"],prev))
        prev=w["typedMeals"]
    algae=v["algae"];algae_pay=v["algaePayments"];algae_ret=v["algaeReturns"];algae_lost=v["algaeResidue"]
    fish=v["grazer"];fish_pay=v["grazerDebits"];fish_food=v["grazerMeals"];broods=v["grazerClutches"];fish_ret=v["grazerReturns"]
    starts=v["grazerFixedSites"];i0=len(starts) if a in ("normal","age-off") else 0
    assert i0<=2 and len(fish_pay)==i0 and len(set(starts))==len(starts)
    assert len(algae_pay)==len(algae) and len(set(p[1] for p in algae_ret))==len(algae_ret)
    assert len(set(p[1] for p in fish_ret))==len(fish_ret) and len(algae)>= (0 if a=="stock" else 8)
    assert all(hh[4]-hh[3]==1 for hh in algae_ret)
    assert len({p["alga"] for p in fish_food})==len(fish_food)
    eaten={r["alga"]:r for r in fish_food}
    for j,b in enumerate(algae):
        p=algae_pay[j];assert p[:4]==[b["birth"],b["parent"],j,b["anchor"]] and p[4]-p[5]==1
        if j<8:assert b["site"]==o["picked"][j] and b["birth"]==0 and b["parent"] is None
        else:
            k=b["parent"];assert 0<=k<j and algae[k]["birth"]+T//2<=b["birth"]<=(algae[k]["end"] if algae[k]["end"] is not None else 42*T)
        assert b["end"] is None or b["birth"]<=b["end"]<=42*T
        sink=[r[0] for r in algae_ret if r[1]==j]+[r[0] for r in algae_lost if r[1]==j]+([eaten[j]["tick"]] if j in eaten else [])
        assert sink==([] if b["end"] is None else [b["end"]])
        assert ((j in eaten)==(b["status"]=="eaten_by_aquatic_grazer"))
    assert all(0<=r["grazer"]<len(fish) and 0<=r["alga"]<len(algae) and r["source"]==algae[r["alga"]]["site"]
        and r["transferred_mineral"]==1 and 0<r["transferred_energy"]<=16
        and r["transferred_energy"]==min(16,r["algae_energy_before"])
        and r["grazer_energy_after"]-r["grazer_energy_before"]==r["transferred_energy"]
        and fish[r["grazer"]]["birth"]<r["tick"]<=(fish[r["grazer"]]["end"] if fish[r["grazer"]]["end"] is not None else 42*T)
        for r in fish_food)
    assert len(fish)==i0+len(broods)
    for j,b in enumerate(fish):
        assert b["end"] is None or b["birth"]<=b["end"]<=42*T
        if j<i0:
            f,k,bef,aft=fish_pay[j]
            assert f==j and starts[j]+1==k and bef-aft==1 and b["birth"]==T and b["parent"] is None
        else:
            p=broods[j-i0];k=p["parent"]
            assert 0<=k<j and p["child"]==j and p["tick"]==b["birth"] and b["parent"]==k
            assert p["tick"]-fish[k]["birth"]>=T and p["tick"]<=(fish[k]["end"] if fish[k]["end"] is not None else 42*T)
            assert p["parent_e"]-p["after_e"]==p["child_e"]==8 and p["parent_n"]-p["after_n"]==1
        meal=[z for z in fish_food if z["grazer"]==j]
        spent=[p for p in broods if p["parent"]==j]
        mine=1+len(meal)-len(spent)
        assert 1<=mine<=2
        sinks=[(r[0],r[4]-r[3]) for r in fish_ret if r[1]==j]+[(r[0],r[2]) for r in v["grazerResidue"] if r[1]==j]
        if b["end"] is None:assert not sinks and b["reserve"]==mine-1
        else:assert len(sinks)==1 and sinks[0][0]>=b["end"] and sinks[0][1]==mine and b["reserve"]==0
    for row in ds:
        tick=row["tick"];pa=row["producer"];pg=row["grazer"]
        live=lambda rows:[r for r in rows if r["birth"]<=tick and (r["end"] is None or r["end"]>tick)]
        assert pa["alive"]==len(live(algae)) and pg["alive"]==len(live(fish))
        assert pa["paid"]==sum(r["birth"]<=tick for r in algae)
        assert pa["stranded"]==sum(r[0]<=tick for r in algae_lost)
        assert pg["paid"]==sum(r["tick"]<=tick for r in broods)
        assert pg["meals"]==sum(r["tick"]<=tick for r in fish_food)
        assert pg["returned"]==sum(r[0]<=tick for r in fish_ret)
    sed=v["sediment"];length=n*n
    assert len({x[1] for x in sed["settlements"]})==len(sed["settlements"])
    for tick,j,front,target,mass,pre,post in sed["settlements"]:
        assert 0<=front<target<length and front+1==target and front%n+1<n and mass==post-pre
        assert [tick,j,target,pre,post] in fish_ret and tick>=fish[j]["end"]
    marks=v["grazerDirectWetDay1"]
    for j,tick,site,class_,temp in marks:
        assert j>=i0 and fish[j]["parent"]<i0 and tick-fish[j]["birth"]==T and 0<=site<length and class_=="Water" and 3<=temp<=42
        assert fish[j]["end"] is None or fish[j]["end"]>tick
    roots=v["grassDirectRootedDay7"]
    assert len({r[1] for r in roots})==len(roots) and all(0<r[2]<=35*T and 7*T<=r[3]-r[2]<8*T for r in roots)
    algae_direct=[(j,r) for j,r in enumerate(algae) if j>=8 and r["parent"]<8]
    assert set(v["algaeDirectWetDay1"])<={j for j,r in algae_direct}
    direct=[p for p in broods if p["parent"]<i0]
    durable_fed={k for k,_,_,_,_ in marks if any(r["grazer"]==k for r in fish_food)}
    lifetimes=[(r["end"] if r["end"] is not None else 42*T)-r["birth"] for r in fish[:i0]]
    if a=="normal":assert all(r["end"] is not None for r in fish[:i0])
    if a=="age-off":assert all(r["status"]!="expired" for r in fish)
    if a=="stock":assert not algae and not fish and not starts and v["preGrazerOldState"] is None
    if a=="algae":assert not fish and not fish_food
    out=dict(archiveManifest=h,originalGrazer=len(lifetimes),durationTicks=lifetimes,censored=sum(r["end"] is None for r in fish[:i0]),
       observedMeanDays=mean(lifetimes)/T if lifetimes else None,trueGrazerDirect=len(direct),realGrazerFamilies=len({p["parent"] for p in direct}),
       durableAndFedDirect=len(durable_fed),realAquaticMeals=len(fish_food),lateAquaticMeals=sum(r["tick"]>35*T for r in fish_food),
       lateWetGrazerDays=sum(w["grazer"]["wet"]>0 for w in ds[35:]),lateWetAlgaeDays=sum(w["producer"]["wet"]>0 for w in ds[35:]),
       lateWetAlgae=sum(w["producer"]["wet"] for w in ds[35:]),algaeDirect=len(algae_direct),
       algaeDirectWetDay1=len(v["algaeDirectWetDay1"]),algaeResidue=len(algae_lost),grazerResidueN=sum(r[2] for r in v["grazerResidue"]),
       settledN=sum(r[4] for r in sed["settlements"]),grassDirectSeed=ds[-1]["grassDirectSeed"],grassRooted7=len(roots),grassEdible7=sum(r[4] for r in roots),
       laterGrass=sum(w["grassFoliage"] for w in ds[35:]),laterFungus=sum(w["fungi"] for w in ds[35:]),
       laterMite=sum(w["mites"] for w in ds[35:]),trueMites=ds[-1]["trueMiteBirths"],laterLiquid=sum(w["water"] for w in ds[35:]))
    return v,out

def retained(x,y):return y>=x-1 or 5*y>=4*x
K=("grassDirectSeed","grassRooted7","grassEdible7","laterGrass","laterFungus","laterMite","trueMites","laterLiquid")
results=[]
for c,n in CASES.items():
    z={a:parse(c,a,n) for a in ARMS};s,p,b,f=[z[k][0] for k in ARMS]
    stock,prod,normal,age=[z[k][1] for k in ARMS]
    assert s["opening"]==p["opening"]==b["opening"]==f["opening"] and len({w["startHash"] for w in (s,p,b,f)})==1
    assert p["grazerFixedSites"]==b["grazerFixedSites"]==f["grazerFixedSites"]
    assert p["preGrazerOldState"]==b["preGrazerOldState"]==f["preGrazerOldState"] and len(p["preGrazerOldState"])==64
    assert p["days"][0]==b["days"][0]==f["days"][0] and b["days"][:8]==f["days"][:8]
    harms=[]
    for arm,q,metrics in [("algae",p,prod),("normal",b,normal),("age-off",f,age)]:
        for base in ("stock",) if arm=="algae" else ("stock","algae"):
            v0,m0=z[base]
            harms.extend(f"{arm}/{base}:{k}" for k in K if not retained(m0[k],metrics[k]))
            for day in (7,14,21,28,35,42):
                for i in range(6):
                    x=v0["days"][day]["typedMeals"][i]-v0["days"][day-7]["typedMeals"][i]
                    y=q["days"][day]["typedMeals"][i]-q["days"][day-7]["typedMeals"][i]
                    if not retained(x,y):harms.append(f"{arm}/{base}:actualMealWeek{day//7}#{i}")
    for arm,m in (("normal",normal),("age-off",age)):
        for k in ("lateWetAlgae","algaeDirect","algaeDirectWetDay1"):
            if not retained(prod[k],m[k]):harms.append(f"{arm}/algae:{k}")
    complete=normal["originalGrazer"]==age["originalGrazer"]==2
    life=complete and 5*sum(age["durationTicks"])>=6*sum(normal["durationTicks"]) and sum(normal["durationTicks"])>0
    ratio=(Fraction(sum(age["durationTicks"]),sum(normal["durationTicks"])) if complete and sum(normal["durationTicks"]) else None)
    biological=(complete and prod["algaeDirect"]>=8 and prod["algaeDirectWetDay1"]>=4
       and min(prod["lateWetAlgaeDays"],normal["lateWetAlgaeDays"],age["lateWetAlgaeDays"])>=4
       and normal["trueGrazerDirect"]>=2 and normal["realGrazerFamilies"]==2 and normal["durableAndFedDirect"]>=1
       and normal["lateWetGrazerDays"]>=4 and normal["lateAquaticMeals"]>=1)
    finite=all(not(m["algaeResidue"] or m["grazerResidueN"]) for m in (prod,normal,age))
    results.append(dict(label=c,n=n,stock=stock,algae=prod,normal=normal,ageOff=age,allFoundersPresent=complete,
       ratioLowerBound=float(ratio) if ratio is not None else None,life=life,biological=biological,finite=finite,
       harms=harms,qualified=biological and life and finite and not harms))
ok=all(r["qualified"] for r in results)
out=dict(source=source,priorGuardManifest=guard,cases=results,
    status="R140_REAL_SPRING_NEW_AQUATIC_PAIR_ADMITTED_FOR_FURTHER_TEST_ONLY" if ok else "R140_REAL_SPRING_NEW_AQUATIC_PAIR_NOT_ADMITTED")
O.write_text(json.dumps(out,indent=2,sort_keys=True)+"\n");print(out["status"]);sys.exit(0 if ok else 2)
