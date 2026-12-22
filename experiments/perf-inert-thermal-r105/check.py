import json,re,statistics,sys
from pathlib import Path
t=Path(sys.argv[1]).read_text()
assert t.count("test result: ok. 1 passed; 0 failed;")==1
x,=re.findall(r"(?m)^(?:test [a-zA-Z0-9_:]+ \.\.\. )?R105_NATIVE (\{[^\n]+\})$",t)
r=json.loads(x)
assert r["hardwareOrBrowserTiming"] is False and r["boundaryCases"]==80
scopes=[(300,"terrain"),(450,"terrain"),(450,"dense_sand"),(300,"empty"),(450,"water")]
for k in ["parity","timing"]:
    assert [(v["width"],v["case"]) for v in r[k]]==scopes
for v in r["parity"]:
    assert v["steps"]==1200 and v["same"] is True
    assert all(type(v[k]) is int and v[k]>=0 for k in ["actualInitiallyInertGroups","actualW","actualN","seed"])
    if v["case"] in ("terrain","dense_sand"):assert v["actualInitiallyInertGroups"]>v["width"]*3
    if v["case"]=="empty":assert not v["actualInitiallyInertGroups"]
rows=[]
for v in r["timing"]:
    p=v["pairsNs"]
    assert v["stepsEach"]==420 and len(p)==9 and all(type(a) is type(b) is int and 0<a and 0<b for a,b in p)
    rows.append(dict(width=v["width"],case=v["case"],ratio=statistics.median(b/a for a,b in p),wins=sum(b<a for a,b in p)))
good=all(v["ratio"]<=.98 and v["wins"]>=7 for v in rows[:2]) and all(v["ratio"]<=1.03 for v in rows[2:])
out=dict(verdict="R105_EXACT_SOFTWARE_GAIN_FOR_NEXT_GATE" if good else "R105_NO_STABLE_SOFTWARE_GAIN",actualWholeNativeTick=rows,exactPhysics=True,notHardwareOrRelease=True,evidence=r)
Path(sys.argv[2]).write_text(json.dumps(out,sort_keys=True,indent=2)+"\n")
print(json.dumps(out,sort_keys=True))
