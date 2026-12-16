from collections import Counter,defaultdict
from hashlib import sha256
from pathlib import Path
from statistics import mean
import json,sys
report_root=Path(__file__).parent
oracle=json.loads((report_root/"basin-founder-cool-reserve-oracle.json").read_text())
dec=json.JSONDecoder()
rows=[dec.raw_decode(l.split(" ",1)[1])[0] for l in Path(sys.argv[1]).read_text().splitlines() if l.startswith("BASIN_COOL_RESERVE ")]
groups=defaultdict(dict)
fields=("initial","half","one","fungi","animals","coexist","days")
for r in rows:
 k=(r["season"],r["off"],r["seed"])
 assert r["arm"] not in groups[k]
 groups[k][r["arm"]]=r
 assert r["ledger"] and len(r["fungi"])==4 and len(r["animals"])==5 and len(r["counts"])==4
 assert len({f["id"] for f in r["fungi"]+r["animals"]})==9
 assert all(row[0]>=row[1]>=row[2] for row in r["counts"]+[r["untracked"]])
 assert not r["off"] or all(f["cause"]!="Expired" for f in r["fungi"]+r["animals"])
assert len(rows)==96 and set(map(str,groups))==set(oracle)
for k,p in groups.items():
 assert set(p)=={0,1}
 a,b=p[0],p[1]
 assert all(a[field]==b[field] for field in ["initial","half","one","two","ledger"])
 assert a["two"]==oracle[str(k)]["2"] and a["three"]==oracle[str(k)]["3"],k
 assert [f["id"] for f in a["fungi"]+a["animals"]]==[f["id"] for f in b["fungi"]+b["animals"]]
 assert all(c[2]==0 for c in a["counts"]+[a["untracked"]])
 assert all(c[1]==c[2] for c in b["counts"]+[b["untracked"]])
 payload=json.dumps({x:a[x] for x in fields},sort_keys=True,separators=(",",":")).encode()
 assert sha256(payload).hexdigest()==oracle[str(k)]["digest"],k
def data(season,off,arm):
 selected=[p[arm] for k,p in sorted(groups.items()) if k[0]==season and k[1]==off]
 life=defaultdict(list)
 for r in selected:
  for x in r["fungi"]+r["animals"]:life[x["species"]].append(x)
 counts=[d for r in selected for d in r["counts"]]
 return dict(season=season,off=off,arm=arm,worlds=len(selected),
    founder_qualifying=sum(d[0] for d in counts),
    founder_cost_opportunity=sum(d[1] for d in counts),founder_saved=sum(d[2] for d in counts),
    affected_founders=sum(d[2]>0 for d in counts),outside_founder_saved=sum(r["untracked"][2] for r in selected),
    offspring=[sum(r["offspring"][i] for r in selected) for i in range(3)],
    coexist=[sum(r["coexist"][i] for r in selected) for i in range(3)],
    life={sp:dict(count=len(xs),mean_observed_ticks=mean(x["ticks"] for x in xs),
                  causes=dict(Counter(x["cause"] for x in xs))) for sp,xs in sorted(life.items())})
for season in range(4):
 for arm in range(2):
  a,b=[data(season,off,arm) for off in (False,True)]
  print(json.dumps(dict(normal=a,age_off=b,observed_only_ratio={
      sp:round(b["life"][sp]["mean_observed_ticks"]/a["life"][sp]["mean_observed_ticks"],5) for sp in a["life"]
  }),sort_keys=True))
