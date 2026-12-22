"""Frozen software gate. Classification is not production or physical TPS."""
import json,re,statistics,sys
from pathlib import Path
text=Path(sys.argv[1]).read_text()
assert text.count("test result: ok. 1 passed; 0 failed;")==1
raw,=re.findall(r"(?m)^(?:test [a-zA-Z0-9_:]+ \.\.\. )?R119_NATIVE (\{[^\n]+\})$",text)
r=json.loads(raw)
assert r["release"] is False and r["physicalHardware"] is False
cases=["grass300-day","grass300-night","wet450-day","wet450-night","empty300","active450"]
active=cases[:4]
assert [(x["depth"],x["transmission"]) for x in r["boundary"]]==[(b,n) for b in [False,True] for n in [0,92,100,140]]
for row in r["boundary"]:
    for k in ("trueColdPrecip","trueTrappedVapor","stillNoHeatUnderStone","postConversionLighting","trueLeafInterception","same"):
        assert row[k] is True
    assert row["warmingAfterDrop"]==(row["transmission"]!=0)
assert [x["case"] for x in r["parity"]]==cases
for i,row in enumerate(r["parity"]):
    assert row["size"]==[300,300,450,450,300,450][i]
    assert row["steps"]==1200 and row["same"] is True
    assert row["tick"][1]-row["tick"][0]==1200
    shadow,inert,dynamic=row["initialShadow"]
    assert 0<=inert<=shadow and 0<=dynamic<=shadow and inert+dynamic<=shadow<=row["size"]**2
    if row["case"]=="empty300":assert inert==0 and dynamic==0 and row["openingWn"]==[0,0]
    if row["case"] in active:assert inert>0 and all(n>0 for n in row["openingWn"])
    if row["case"]=="active450":assert dynamic>0
assert [(x["case"],x["mode"]) for x in r["timing"]]==[(k,m) for k in cases for m in ("climate-only","whole-native-tick")]
scores=[]
for row in r["timing"]:
    ts=row["pairsNs"]
    assert row["passesEach"]==384 and len(ts)==7
    assert all(type(a) is type(b) is int and 0<a and 0<b for a,b in ts)
    scores.append({**{k:v for k,v in row.items() if k!="pairsNs"},"pairedMedianRatio":statistics.median(b/a for a,b in ts),
                   "pairedWins":sum(b<a for a,b in ts)})
def row(key,mode):return next(x for x in scores if x["case"]==key and x["mode"]==mode)
climate_faster=all(row(k,"climate-only")["pairedMedianRatio"]<=.97 and row(k,"climate-only")["pairedWins"]>=5 for k in active)
engine_win=any(all(row(k,"whole-native-tick")["pairedMedianRatio"]<=.98
           and row(k,"whole-native-tick")["pairedWins"]>=5 for k in phases)
           for phases in (("grass300-day","wet450-day"),("grass300-night","wet450-night")))
no_regression=all(row(k,m)["pairedMedianRatio"]<=1.03 for k in cases for m in ("climate-only","whole-native-tick"))
checks={"allFourStockClimateFaster":climate_faster,"wholeTickBothSizesInOneFrozenPhaseFamily":engine_win,
        "noAboveThreePercentAnyContext":no_regression}
out={"classification":"R119_NATIVE_SOFTWARE_GAIN_ONLY" if all(checks.values()) else "R119_NO_STABLE_NATIVE_SOFTWARE_GAIN",
     "notPhysicalHardwareNotRelease":True,"sameNativeTrajectory":True,"checks":checks,"scores":scores,"evidence":r}
Path(sys.argv[2]).write_text(json.dumps(out,sort_keys=True,indent=2)+"\n")
print(json.dumps({k:v for k,v in out.items() if k!="evidence"},sort_keys=True))
