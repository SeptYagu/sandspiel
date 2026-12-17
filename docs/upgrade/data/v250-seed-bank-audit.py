import csv,json,statistics as st
from collections import Counter,defaultdict
from pathlib import Path
from zipfile import ZipFile
SHA="473a7c59bdf7ee918c660afec5af852f9806135e"
SEEDS=([1009,1013,1019,1021,1031],[1033,1039,1049,1051,1061],[1063,1069,1087,1091,1093],[1097,1103,1109,1117,1123])
SUB=("stone","sand")
SPEC={"grass-seed":(863400,1036080),"tree-seed":(1919400,2303280)}
files=sorted(Path("archives").glob("*.zip"))
assert len(files)==8
rows={}
audit=set()
for p in files:
 with ZipFile(p) as z:
  inf=z.infolist()
  assert len(inf)==1 and inf[0].filename=="seed-bank.ndjson" and 0<inf[0].file_size<100000
  data=[json.loads(l) for l in z.read(inf[0]).splitlines()]
 assert len(data)==40
 loc={(r['substrate'],r['season']) for r in data}
 assert len(loc)==1 and not (loc&audit);audit|=loc
 for r in data:
  assert r["sha"]==SHA and r["substrate"] in SUB and 0<=r["season"]<4 and r["seed"] in SEEDS[r["season"]]
  assert r["id"] in range(4) and type(r["noExpiry"]) is bool
  assert r["kind"]==("grass-seed" if r["id"]%2==0 else "tree-seed")
  m,t=SPEC[r["kind"]];assert r["designMeanTicks"]==m and r["targetTicks"]==t and 5*t==6*m
  assert r["birth"]==r["season"]*96000
  assert 0<=r["observedTicks"]<=t and (r["cause"] is None)==r["alive"]
  assert r["cause"]!="Germinated" and (not r["noExpiry"] or r["cause"]!="Expired")
  if r["alive"]:assert r["observedTicks"]==t
  assert 0<=r["probeFailures"]<=r["probes"] and r["probes"]>0
  if (i:=r["lastSuccessfulProbe"]) is not None:assert 0<=i<=r["observedTicks"]
  assert (r["firstFailedProbe"] is None)==(r["probeFailures"]==0)
  key=(r["substrate"],r["season"],r["seed"],r["id"],r["noExpiry"])
  assert key not in rows
  rows[key]=r
assert len(rows)==320 and audit==set((s,i) for s in SUB for i in range(4))
for k,v in rows.items():
 assert rows[k[:-1]+(not k[-1],)]["waterMinerals"]==v["waterMinerals"]
 assert rows[k[:-1]+(not k[-1],)]["assignedTicks"]==v["assignedTicks"]
def aggregate():
 for substrate in SUB:
  for sea in range(4):
   for kind,(mean,target) in SPEC.items():
    norm,active=([r for r in rows.values() if r["substrate"]==substrate and r["season"]==sea and r["kind"]==kind and r["noExpiry"]==flag] for flag in [False,True])
    for cohort in [norm,active]:
     assert len(cohort)==10
    total=sum(r["observedTicks"] for r in active)
    failed=sum(r["probeFailures"] for r in active)
    alive=sum(r["alive"] for r in active)
    col={"substrate":substrate,"season":sea,"kind":kind,"n":len(active),
     "normalDays":st.mean(r["observedTicks"] for r in norm)/9600,
     "observedDays":total/len(active)/9600,"thresholdDays":target/9600,
     "normalDeathCauses":dict(Counter(r["cause"] or "ObservedAlive" for r in norm)),
     "deathCauses":dict(Counter(r["cause"] or "ObservedAlive" for r in active)),
     "alive":alive,"normalProbeFailures":sum(r["probeFailures"] for r in norm),"activeProbeFailures":failed,
     "activeProbes":sum(r["probes"] for r in active),"verifiedAtHorizon":sum(r["lastSuccessfulProbe"]==target for r in active),
     "possibleLowerBoundPass":5*total>=6*len(active)*mean and not failed}
    yield col
result=list(aggregate())
for row in result:print(json.dumps(row,sort_keys=True,ensure_ascii=False))
with Path("summary.csv").open("w",newline="") as f:
 w=csv.DictWriter(f,fieldnames=result[0].keys())
 w.writeheader();w.writerows(result)
