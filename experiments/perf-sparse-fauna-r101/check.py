import json,re,statistics,sys
from pathlib import Path
t=Path(sys.argv[1]).read_text()
assert t.count("test result: ok. 1 passed; 0 failed;")==1
x,=re.findall(r"(?m)^(?:test [a-zA-Z0-9_:]+ \.\.\. )?R101_NATIVE (\{[^\n]+\})$",t)
r=json.loads(x)
assert r["noUserDevice"] is True and r["notWasmBrowserTpsOrRealHardwareAcceptance"] is True
names=[(300,"sparse"),(450,"sparse"),(450,"dense"),(300,"empty")]
for k in ("actualParity","linuxSoftwareTiming"):assert [(v["size"],v["pattern"]) for v in r[k]]==names
for i,v in enumerate(r["actualParity"]):
    assert v["stepDiffs"]==0 and v["ticks"]==1200 and re.fullmatch(r"[0-9a-f]{64}",v["stateSha256"])
    a,b=v["baseline"],v["candidate"]
    assert a[0]==a[1]==b[0] and 0<=b[1]<=b[0] and a[2:4]==[0,0] and a[4]==b[4]
    if i in (0,1):assert b[2]>0 and a[1]>b[1]
    if i==2:assert b[3]>0
    if i==3:assert a==b==[0,0,0,0,0]
cpu=[]
for row in r["linuxSoftwareTiming"]:
    p=row["pairsNs"]
    assert row["ticksEach"]==400 and len(p)==9 and all(0<a and 0<b for a,b in p)
    med=statistics.median(b/a for a,b in p)
    wins=sum(b<a for a,b in p)
    cpu.append(dict(size=row["size"],pattern=row["pattern"],medianNewVsOld=med,actualPairsWins=wins,
                    baselineMedianNs=statistics.median(a for a,b in p),candidateMedianNs=statistics.median(b for a,b in p)))
go=all(x["medianNewVsOld"]<=0.98 and x["actualPairsWins"]>=7 for x in cpu[:2]) and all(x["medianNewVsOld"]<=1.03 for x in cpu[2:])
o=dict(classification="R101_NATIVE_SOFTWARE_GAIN_FOR_FURTHER_VALIDATION" if go else "R101_NO_STABLE_NATIVE_SOFTWARE_GAIN",
       knownLiteralParity=True,explicitNotRelease=True,wholeTickCpu=cpu,native=r)
Path(sys.argv[2]).write_text(json.dumps(o,sort_keys=True,indent=2)+"\n")
print(json.dumps(o,sort_keys=True))
