import json,re,sys
from pathlib import Path
text=Path(sys.argv[1]).read_text()
assert text.count("test result: ok. 1 passed; 0 failed;")==1
value,=re.findall(r"(?m)^(?:test [a-zA-Z0-9_:]+ \.\.\. )?R96_NATIVE (\{[^\n]+\})$",text)
r=json.loads(value)
assert r["dryStillCannotAttach"] is True and r["noNewSeedsFromPulsesOrMaturation"] is True
assert [a["rng"] for a in r["dark"]]==[53021,73973]
assert [a["rng"] for a in r["lit"]]==[53021,73973]
for a in r["dark"]:
    old,new=a["oldRoots"],a["sameDeferredRoots"]
    assert len(old)==len(new)==2
    assert len({x[0] for x in old})==len({x[1] for x in old})==2
    assert all(x[:5]==y[:5] and x[5]-x[6]==1 and y[5]==y[6] for x,y in zip(old,new))
    assert a["actualLocalSoilAtAnchoring"][1]-a["actualLocalSoilAtAnchoring"][0]==2
    assert a["end"][1]-a["end"][0]==320 and a["truePulseCount"]==0 and a["physicallyRootedInBoth"]==[2,2]
for a in r["lit"]:
    old,new=a["sameOwnerAdults"]
    assert all(old[i]==new[i] for i in (0,1,2,3,4,5,8))
    assert old[6]-old[7]==new[6]-new[7]==1
    av0,av1=a["actualNewUseClearing"]
    assert av0[0]==av1[0]==new[0] and av0[1]<av1[1]<=new[3] and new[3]==a["afterAdult320Tick"]-320
    assert (av0[5],av0[6],av0[7]-av0[8])==(1,0,0)
    assert (av1[5],av1[6],av1[7]-av1[8])==(0,0,1)
    row=a["actualWaterAtAdult"]
    assert row[:4]==[new[0],new[3],new[4],new[5]]
    assert row[4]-row[5]==1 and row[6:]==[0,1]
    assert a["birthTimeAndWholeBytesMatched"] is True and a["actualNativeRootedVigorous7"]==[True,True]
o=dict(classification="R96_NATIVE_DEFERRED_REAL_WATER_FEASIBILITY_ONLY",native=r)
Path(sys.argv[2]).write_text(json.dumps(o,sort_keys=True,indent=2)+"\n")
print(json.dumps(o,sort_keys=True))
