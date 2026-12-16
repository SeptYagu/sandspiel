from collections import Counter,defaultdict
from hashlib import sha256
from pathlib import Path
import json,sys
cols=("eligible","known_r14","guided48","guided72","guided_full")
def load(p):return [json.JSONDecoder().raw_decode(x.split(" ",1)[1])[0] for x in Path(p).read_text().splitlines() if x.startswith("BASIN_COOL_RESERVE ")]
def key(r):return (r["season"],r["off"],r["seed"],r["arm"])
def digest(r):return sha256(json.dumps(r,sort_keys=True,separators=(",",":")).encode()).hexdigest()
if len(sys.argv)==3 and sys.argv[1]=="--make-oracle":
 rows={str(key(r)):digest(r) for r in load(sys.argv[2])};assert len(rows)==96
 print(json.dumps(rows,sort_keys=True,indent=1));sys.exit(0)
gold=json.loads(Path(__file__).with_name("basin-guided-route-oracle.json").read_text())
obs=load(sys.argv[1]); assert len(obs)==96
groups=defaultdict(dict)
for r in obs:
 k=key(r); rows=r.pop("guided")
 assert digest(r)==gold[str(k)],k
 assert len(rows)==18
 assert rows[0]==rows[1]==[0]*len(cols)
 assert all(x[0]==y[0] for x,y in zip(rows,r["scent"]))
 assert all(0<=a[2]<=a[3]<=a[4]<=min(a[1],g[1]) and a[1]==s[1]+s[2] for a,g,s in zip(rows,r["geometry"],r["scent"]))
 rows=[a+g[1:2]+s[5:6] for a,g,s in zip(rows,r["geometry"],r["scent"])]
 pred=[x for x in r["animals"] if x["species"]=="Predator"]
 assert len(pred)==1
 groups[k[:3]][k[3]]=(rows,pred[0])
assert len(groups)==48
cols+=("uncapped_geometry_r14","breadth48_r14")
for off in (False,True):
 for label in ("shorter","longer","unchanged","all"):
  worlds=aggr_days=comparable=0; ctr=[Counter(),Counter()]
  world_opportunity=[Counter(),Counter()]
  for k,pair in groups.items():
   if k[1]!=off:continue
   a,b=pair[0][1],pair[1][1];assert a["id"]==b["id"]
   delta=b["ticks"]-a["ticks"]
   if label!="all" and label!=("shorter" if delta<0 else "longer" if delta>0 else "unchanged"):continue
   worlds+=1
   end=min(a["ticks"],b["ticks"])//9600
   if end<=2:continue
   comparable+=1;aggr_days+=end-2
   for arm,(rows,_) in pair.items():
    for j,name in enumerate(cols):
     value=sum(row[j] for row in rows[2:end])
     ctr[arm][name]+=value
     world_opportunity[arm][name]+=value>0
  print(json.dumps({"age_off":off,"label":label,"world_pairs":worlds,"common_window_pairs":comparable,"common_days":aggr_days,
                    "original_rules":ctr[0],"upkeep_relief":ctr[1],"worlds_with_opportunity":[*world_opportunity]},sort_keys=True))
