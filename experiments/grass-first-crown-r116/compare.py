import json,re,sys
from pathlib import Path
s=Path(sys.argv[1]).read_text()
assert s.count("test result: ok. 1 passed; 0 failed;")==1
line,=re.findall(r"(?m)^(?:test [A-Za-z0-9_:]+ \.\.\. )?R116_GUARD (\[[^\n]+\])$",s)
q=json.loads(line)
assert [r["label"] for r in q]==["low-energy-true-leaf","low-energy-no-draw-win","ordinary-paid-high","one-water","no-mineral","non-rooting-bed","upper-stone","side-plant","mature","frozen-bed","winter-tissue","dark","hazard"]
for i,r in enumerate(q):
    a,b=r["stock"],r["changed"]
    assert a["possible"]==b["possible"] and len(a["possible"])==int(i<2)
    assert a["actuallyCommitted"]==[] and len(b["actuallyCommitted"])==int(i==0)
    assert r["oldAboveBecamePlant"]==(i==2) and r["newAboveBecamePlant"]==(i in (0,2))
    assert r["identical"]==(i>=2) and r["rngChangedOnlyPotential"]==(i<2)
    assert len(r["wn"])==2
    p=r["physicalPayment"]
    if p is not None:
        row,=b["actuallyCommitted"]
        assert i==0 and row==b["possible"][0] and row[1]==p["sameRealOwner"] and row[2]==row[3]+1
        assert row[4]==p["oldE"] and 55<=row[4]<65
        assert p["newE"]+p["realLeafE"]==p["oldE"] and p["newE"]>=25 and p["realLeafE"]==30
        assert p["newMotherW"]>=1 and p["newLeafW"]==1 and p["sameBirth"]>0 and p["oneStructuralN"] is True
    else:assert i!=0
o=dict(classification="R116_PHYSICAL_MICRO_ONLY",noTrueSeedAtAction=True,notFieldOrRelease=True,guards=q)
Path(sys.argv[2]).write_text(json.dumps(o,sort_keys=True,indent=2)+"\n")
print(json.dumps(o,sort_keys=True))
