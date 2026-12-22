from pathlib import Path
import json,math,statistics,sys
p=json.loads(Path(sys.argv[1]).read_text())
assert p["classifierInput"]=="R121_FOUR_RELEASE_WASM"
for k in ("actualPerTickParity","softwarePageNoNetwork","noMeasuredRender","notPhysicalHardwareOrRelease"):
    assert p[k] is True
names=["stock","fauna","climate","combo"]
sums=Path(sys.argv[2]).read_text().splitlines()
assert len(sums)==5
first=[x.split()[0] for x in sums]
assert first[0]==first[4]=="285e6e6eca46002e9aedc255a01440cca39a19775d4254cb5d9ce08dacfc684c"
assert first[1]=="f2853cd9780eb490bbdd24457672b66db4979b6a188a8948068a88c7fede9c48"
assert first[2]=="d4e57f2ffb89b4178aa2fc619a2578502423a9bd89bc110f23ef9601888a0d0a"
assert len(set(first[:4]))==4 and p["exactWasmSha256"]==dict(zip(names,first))
cases=[("grass300-day",300,1504,"day"),("grass300-night",300,7040,"night"),("wet450-day",450,288720,"day"),
 ("wet450-night",450,295960,"night"),("grass300-mixed",300,7040,"mixed"),("wet450-mixed",450,295960,"mixed"),
 ("empty300",300,1504,"control"),("active450",450,295784,"control"),("dense450",450,28800,"control")]
assert [(r["case"],r["size"],r["start"]) for r in p["parity"]]==[(k,n,t) for k,n,t,_ in cases]
assert [(r["case"],r["size"],r["phase"]) for r in p["timing"]]==[(k,n,ph) for k,n,_,ph in cases]
raw=["cells","temperatures","birth_stamps","burns"]
every=["simulation_random_state","weather_checkpoint","shared_bed_checkpoint"]
interval=["animal_birth_observation","animal_death_observation","grass_seed_birth_observation",
 "grass_germination_observation","ecology_stats","natural_colony_arrivals","water_flow_observation",
 "grass_mineral_flow_observation","wind_peak_vector"]
mixed_valid={}
for r in p["parity"]:
    assert (r["steps"],r["everyChecks"],r["intervalChecks"])==(1200,3603,453)
    assert r["raw"]==raw and r["every"]==every and r["interval"]==interval
    z=r["animalSamples"]
    assert [v["step"] for v in z]==[0,120,400,720,1200]
    if r["case"].endswith("mixed"):
        assert z[0]["count"]==16
        mixed_valid[r["case"]]=all(0<x["count"]<=128 and x["span"]*r["size"]>=8*x["count"] for x in z[1:3])
    if r["case"]=="dense450":assert z[0]["count"]==180
    if r["case"]=="empty300":assert all(v["count"]==0 for v in z)
ab=[]
seq=[[0,1,3,2],[1,2,0,3],[2,3,1,0],[3,0,2,1]]
for r in p["timing"]:
    z=r["pairsMs"]
    assert r["orders"]==seq+[x[::-1] for x in seq]
    assert len(z)==8 and r["stepsPerTiming"]==600 and all(len(x)==4 for x in z)
    assert all(math.isfinite(x) and x>0 for y in z for x in y)
    def rec(idx):
        return {"ratio":statistics.median(t[3]/t[idx] for t in z),"wins":sum(t[3]<t[idx] for t in z)}
    ab.append({"case":r["case"],"phase":r["phase"],
       "comboVs":dict(zip(names, [rec(0),rec(1),rec(2)])),
       "armMedianMs":dict(zip(names,[statistics.median(t[i] for t in z) for i in range(4)]))})
def both_at_mixed(x):
    return x["comboVs"]["stock"]["ratio"]<=.97 and x["comboVs"]["stock"]["wins"]>=6 and all(
      x["comboVs"][solo]["ratio"]<=.99 and x["comboVs"][solo]["wins"]>=6 for solo in ("fauna","climate"))
pos=all(both_at_mixed(x) for x in ab if x["phase"]=="mixed")
nonharm=all(y["ratio"]<=1.03 for x in ab for y in x["comboVs"].values())
assert [(x["name"],x["size"]) for x in p["ui"]]==[("desktop",450),("portrait",300),("landscape",450)]
assert all(x["defaultWindQueryOmitted"] is True and x["normalLocaleAndUndo"] is True and x["realLocalDist"] is True for x in p["ui"])
out={"classification":"R121_INCREMENTAL_COMBINED_SOFTWARE_GAIN_ONLY" if all(mixed_valid.values()) and pos and nonharm else "R121_COMBINED_SOFTWARE_NOT_ADMITTED",
     "mixedRealAnimalSamplesValid":mixed_valid,"combinedAdvantageAtBothSizes":pos,"noOverThreePercentRegression":nonharm,
     "exactParity":True,"rows":ab,"noPhysicalHardwareOrRelease":True,"evidence":p}
Path(sys.argv[3]).write_text(json.dumps(out,sort_keys=True,indent=2)+"\n")
print(json.dumps({k:v for k,v in out.items() if k!="evidence"},sort_keys=True))
