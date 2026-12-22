"""R120 frozen isolated product WASM software classification."""
from pathlib import Path
import json,math,statistics,sys
p=json.loads(Path(sys.argv[1]).read_text())
assert p["classifierInput"]=="R120_RELEASE_PROFILE_WASM"
assert p["actualPerTickParity"] is True and p["softwarePageNoNetwork"] is True
assert p["noMeasuredRender"] is True and p["notPhysicalHardwareOrRelease"] is True
a,b,c=Path(sys.argv[2]).read_text().splitlines()
assert p["exactWasmSha256"]==dict(zip(["rebuiltBaseline","candidate","publishedV296"],[a.split()[0],b.split()[0],c.split()[0]]))
assert c.split()[0]=="285e6e6eca46002e9aedc255a01440cca39a19775d4254cb5d9ce08dacfc684c"
assert a.split()[0]!=b.split()[0]
boards=[("grass300-day",300,1504),("grass300-night",300,7040),("wet450-day",450,288720),
        ("wet450-night",450,295960),("empty300",300,1504),("active450",450,295784)]
assert [(x["case"],x["size"],x["start"]) for x in p["parity"]]==boards
assert [(x["case"],x["size"]) for x in p["timing"]]==[(k,n) for k,n,_ in boards]
raw=["cells","temperatures","birth_stamps","burns"]
every=["simulation_random_state","weather_checkpoint","shared_bed_checkpoint"]
interval=["animal_birth_observation","animal_death_observation","grass_seed_birth_observation",
 "grass_germination_observation","ecology_stats","natural_colony_arrivals","water_flow_observation",
 "grass_mineral_flow_observation","wind_peak_vector"]
for v in p["parity"]:
    assert v["steps"]==1200 and v["everyChecks"]==2402 and v["intervalChecks"]==302
    assert v["raw"]==raw and v["every"]==every and v["interval"]==interval
sc=[]
for v in p["timing"]:
    z=v["pairsMs"]
    assert v["stepsPerTiming"]==600 and len(z)==9
    assert all(type(x) in (float,int) and math.isfinite(x) and x>0 for pair in z for x in pair)
    sc.append({"case":v["case"],"phase":v["phase"],"medianRatio":statistics.median(b/a for a,b in z),
        "wins":sum(b<a for a,b in z),"medianBaselineMs":statistics.median(a for a,b in z),
        "medianCandidateMs":statistics.median(b for a,b in z)})
assert [(x["name"],x["size"]) for x in p["ui"]]==[("desktop",450),("portrait",300),("landscape",450)]
assert all(x["defaultWindQueryOmitted"] is True and x["normalLocaleAndUndo"] is True and x["realLocalDist"] is True for x in p["ui"])
for x,k in zip(sc,["day","night","day","night","control","control"]):assert x["phase"]==k
pos=any(all(x["medianRatio"]<=.98 and x["wins"]>=7 for x in sc if x["phase"]==phase) for phase in ("day","night"))
nonharm=all(x["medianRatio"]<=1.03 for x in sc)
summary={"classification":"R120_WASM_SOFTWARE_GAIN_ONLY" if pos and nonharm else "R120_NO_STABLE_WASM_SOFTWARE_GAIN",
 "bothSizesWholeLoopInOnePhase":pos,"noAboveThreePercentAnyContext":nonharm,"exactPassed":True,
 "scores":sc,"notPhysicalHardwareOrRelease":True,"wasm":p["exactWasmSha256"],"expectedEvidence":p}
Path(sys.argv[3]).write_text(json.dumps(summary,sort_keys=True,indent=2)+"\n")
print(json.dumps({k:v for k,v in summary.items() if k!="expectedEvidence"},sort_keys=True))
