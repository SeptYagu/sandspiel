import json,re,sys
from pathlib import Path
text=Path(sys.argv[1]).read_text()
assert text.count("test result: ok. 1 passed; 0 failed;")==1
tag,=re.findall(r"(?m)^(?:test [a-zA-Z0-9_:]+ \.\.\. )?R98_NATIVE (\{[^\n]+\})$",text)
data=json.loads(tag)
assert [r["rng"] for r in data["night"]]==[53021,73973]
assert [r["rng"] for r in data["controls"]]==[53021,73973]
for n in data["night"]:
    seed,child,born,i,j,w0,w1,_=n["actualSameOriginallyPaidRoot"]
    assert child>seed and j==i+1 and w0-w1==1
    deadline=n["oldActualExhausted"]
    assert deadline-born==19*64 and n["retainedEnergyAtDeadline"]==16
    seen=n["actualNonChargingTicks"]
    assert len(seen)==16
    assert [x[2] for x in seen]==[age*64 for age in range(1,20) if age%5]
    for child1,tick,age,e,sky,j1 in seen:
        assert (child1,j1,tick)==(child,i,born+age) and 0<=sky<35 and 16<=e<=19
    pp=n["actualLightVaporPulses"]
    assert len(pp)>=2 and all(p[0]==child and p[1]>deadline and p[2]==i and p[4]-p[5]==1 for p in pp)
    grown=n["realSoilPaidAdult"]
    assert grown[:3]==[child,seed,born] and grown[3]>=max(p[1] for p in pp) and grown[4:6]==[i,j] and grown[6]-grown[7]==1
    assert n["currentRealRootedVigorous7"] is True and n["absoluteDay7Tick"]==born+7*9600
    assert all(type(v) is int and v>0 for v in n["budget"])
for c,shaded in zip(data["controls"],(False,True)):
    assert c["authoredOpaqueDaytimeCover"] is shaded and c["actualDaytimeShadeStillExhausted"] is shaded and c["actualOrdinarySunRoot"] is not shaded
    assert c["equalFullStateThroughTick"]-c["root"][2]==(19*64 if shaded else 320)
o=dict(classification="R98_NATIVE_WARM_NIGHT_SURVIVAL_FEASIBILITY_ONLY",native=data)
Path(sys.argv[2]).write_text(json.dumps(o,sort_keys=True,indent=2)+"\n")
print(json.dumps(o,sort_keys=True))
