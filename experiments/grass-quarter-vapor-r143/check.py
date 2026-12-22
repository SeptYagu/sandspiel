from pathlib import Path
import json,sys
p,o=map(Path,sys.argv[1:]);v=json.loads(p.read_bytes())
x=v["actualCutoff"]
assert x["fixtureMaterialSwapOnly"] and x["trueLandLost"]=="Wall" and x["trueDeath"]=="Detached"
assert x["actualOpeningBudget"]==x["actualFinalBudget"]
assert x["actualQuarterVaporHeld"] in (1,2,3) and x["actualQuarterFreeHeld"]+x["actualQuarterVaporHeld"]==4
assert x["actualOneWholeToHull"][1:2]==[x["body"]] and x["actualOneWholeToHull"][-1]==1
cases=v["cases"];assert [a["evolution"] for a in cases]==[873722806,873722819]
out=[];T=9600
for ci,x in enumerate(cases):
    assert x["layout"]==ci
    a,b=x["whole"],x["quarter"]
    assert a["variant"] is False and b["variant"] is True
    assert a["initialPaidRealSeeds"]==b["initialPaidRealSeeds"] and len(set(a["initialPaidRealSeeds"]))==4
    assert a["budgetWNScaled"]==b["budgetWNScaled"] and a["opening"]==b["opening"]
    assert not(a["actualQuarterEvents"] or a["actualWholeRejoinedAtDeath"] or b["actualPlantVapor"])
    m=[]
    for q in (a,b):
        native=q["days"];assert len(native)==17 and all(w[-1]==q["budgetWNScaled"] and w[0]==q["opening"]+j*T for j,w in enumerate(native))
        r=q["trueOriginals"];ids={w[0] for w in r}
        assert len(ids)==len(r)<=4 and {w[1] for w in r}<=set(q["initialPaidRealSeeds"])
        orig={w[0] for w in r if w[4]}
        paid=set();rooted=edible=0
        for z in q["trueDirect"]:
            tick,parent,child,i,j,e,w,n,r0,r1=z["paid"]
            assert parent in ids and child>parent and child not in paid and j==i+1 and e>=55 and w>=2
            assert tick<=q["opening"]+9*T and r1==(r0-1 if r0 else 3) and (r0 or n>0)
            paid.add(child)
            if z["actualRoot"]:
                k=z["actualRoot"];assert k[0]==child and k[2]>tick and k[5]-k[6]==1;rooted+=1
                if z["rootedEdibleOwnDay7"]:
                    g=z["rootedEdibleOwnDay7"];assert g[:2]==[k[1],k[2]+7*T];edible+=1
            else:assert z["rootedEdibleOwnDay7"] is None
        by={}
        for e in q["actualQuarterEvents"]:
            body,tick,place,exit_,before,after,pending,remainder,emit,eb,ea,kind,tag=e
            assert after==before-1 and before>0 and ea-eb==6
            assert pending+1==4*emit+remainder and emit in (0,1) and 0<=pending<4 and 0<=remainder<4
            if emit:assert kind!=0 and tag==128
            else:assert kind==0
            by.setdefault(body,[]).append(emit)
        assert all(x[3]+x[4]==4 and x[5]==1 for x in q["actualWholeRejoinedAtDeath"])
        m.append(dict(realOriginalRoots=len(r),trueParentsEdibleDay7=len(orig),trueSeeds=len(paid),trueRoots=rooted,
             trueDescendantEdibleDay7=edible,realWholePlotsEvaporated=len(q["actualPlantVapor"]),
             realQuarterExchanges=sum(len(a) for a in by.values()),realQuarterVapors=sum(sum(a) for a in by.values()),
             trueQuarterSteamProducers=sum(sum(a)>0 for a in by.values()),
             wholeRemainderReturnedToRealHull=len(q["actualWholeRejoinedAtDeath"]),
             lateGrass=sum(r[1] for r in native[9:]),lateFungi=sum(r[2] for r in native[9:]),lateMites=sum(r[3] for r in native[9:])))
    old,new=m
    physical=old["realWholePlotsEvaporated"]>0 and new["trueQuarterSteamProducers"]>=1
    keys=("trueParentsEdibleDay7","trueSeeds","trueRoots","trueDescendantEdibleDay7")
    harmed=[k for k in keys if new[k]<old[k]]
    harmed.extend(k for k in ("lateGrass","lateFungi","lateMites") if new[k]<old[k]-1 and 5*new[k]<4*old[k])
    gain=(new["trueParentsEdibleDay7"]>old["trueParentsEdibleDay7"] or new["trueDescendantEdibleDay7"]>old["trueDescendantEdibleDay7"])
    out.append(dict(layout=ci,rng=x["evolution"],whole=old,quarter=new,physical=physical,harms=harmed,realRootedFoodGain=gain,
       eligible=physical and new["realOriginalRoots"]==old["realOriginalRoots"]==4 and not harmed))
ok=all(x["eligible"] for x in out) and any(x["realRootedFoodGain"] for x in out)
status="R143_NATIVE_QUANTIZED_WATER_SCOPE_POSITIVE_NOT_FIELD" if ok else "R143_NATIVE_SUBBODY_WATER_NOT_ADMITTED"
o.write_text(json.dumps(dict(status=status,cases=out,actualCutoff=v["actualCutoff"],notFieldOrRelease=True),indent=2,sort_keys=True)+"\n")
print(status)
sys.exit(0 if ok else 2)
