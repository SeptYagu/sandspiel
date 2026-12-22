import hashlib,json,re,statistics,sys
from pathlib import Path
b=Path(sys.argv[1]).read_bytes();r=json.loads(b)
assert r["classifierInput"]=="R102_BROWSER_NATIVE_ABI" and r["notRealHardwareOrBrowserFPS"] is True and r["softwarePageNoNetwork"] is True
raw=[line.split() for line in Path(sys.argv[2]).read_text().splitlines()]
assert len(raw)==3
assert all(re.fullmatch(r"[a-f0-9]{64}",x[0]) for x in raw)
assert [r["exactWasmSha256"][k] for k in ("rebuiltBaseline","candidate","publishedV296")]==[x[0] for x in raw]
assert raw[0][0]!=raw[1][0]
assert [x[1].split("/",1)[0] for x in raw]==["stock-source","dist","stock-published"]
keys=[(300,"sparse"),(450,"sparse"),(450,"dense"),(300,"empty")]
assert [(x["size"],x["pattern"]) for x in r["parity"]]==keys
assert all(x["steps"]==1200 and x["exactComparisons"]==300 and
    x["raw"]==["cells","temperatures","birth_stamps","burns"] and len(x["vectors"])==9 for x in r["parity"])
assert [(x["size"],x["pattern"]) for x in r["timing"]]==keys
metrics=[]
for z in r["timing"]:
    assert z["stepsPerTiming"]==600 and len(z["pairsMs"])==9 and all(0<a and 0<c for a,c in z["pairsMs"])
    metrics.append(dict(case=[z["size"],z["pattern"]],baselineBrowserMedianMs=statistics.median(x[0] for x in z["pairsMs"]),
      candidateBrowserMedianMs=statistics.median(x[1] for x in z["pairsMs"]),
      ratio=statistics.median(c/a for a,c in z["pairsMs"]),wins=sum(c<a for a,c in z["pairsMs"])))
assert [(x["name"],x["size"]) for x in r["ui"]]==[("desktop",450),("portrait",300),("landscape",450)]
assert all(x["realLocalDist"] and x["defaultWindQueryOmitted"] and x["normalLocaleAndUndo"] for x in r["ui"])
pass_cpu=all(x["ratio"]<=.98 and x["wins"]>=7 for x in metrics[:2]) and all(x["ratio"]<=1.03 for x in metrics[2:])
out=dict(classification="R102_PACKAGED_WASM_SOFTWARE_GAIN_NOT_HARDWARE_PASS" if pass_cpu else "R102_PACKAGED_WASM_NO_STABLE_SOFTWARE_GAIN",
     publicDeployment=False,sha256BrowserProof=hashlib.sha256(b).hexdigest(),recentSoftwareChromiumWasm=metrics,nativeCasesPassed=len(keys),trueRealHardwareOrFPS=False)
Path(sys.argv[3]).write_text(json.dumps(out,sort_keys=True,indent=2)+"\n")
print(json.dumps(out,sort_keys=True))
