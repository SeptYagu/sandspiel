from collections import Counter,defaultdict
from hashlib import sha256
from pathlib import Path
import json,sys
LABELS=("visits","resting","dry","maintenance","no_mites","mites_distant","visible_no_route","route_available","adjacent_hungry","meals","meal_energy","adjacent_not_hungry","route_taken")
DAY=9600
D=json.JSONDecoder()
def load(path):return [D.raw_decode(x.split(" ",1)[1])[0] for x in Path(path).read_text().splitlines() if x.startswith("BASIN_COOL_RESERVE ")]
def key(r):return (r["season"],r["off"],r["seed"],r["arm"])
def digest(r):return sha256(json.dumps(r,sort_keys=True,separators=(",",":")).encode()).hexdigest()
if len(sys.argv)==3 and sys.argv[1]=="--make-oracle":
 rows={str(key(r)):digest(r) for r in load(sys.argv[2])};assert len(rows)==96
 print(json.dumps(rows,sort_keys=True,indent=1));sys.exit(0)
obs=load(sys.argv[1]);assert len(obs)==96
gold=json.loads(Path(__file__).with_name("basin-predator-trace-oracle.json").read_text())
groups=defaultdict(dict)
for rec in obs:
 k=key(rec);pk=rec.pop("predator")
 assert digest(rec)==gold[str(k)],k
 pred=[y for y in rec["animals"] if y["species"]=="Predator"]
 assert len(pred)==1 and pk["id"]==pred[0]["id"],k
 assert len(pk["days"])==18 and all(len(d)==13 and d[8]==d[9] for d in pk["days"]),k
 groups[k[:3]][k[3]]=(pred[0],pk["days"])
assert len(groups)==48
for off in (False,True):
 by_fate={label:{"paired_worlds":0,"before_comparable_endpoints_days":0,"worlds_with_common_days":0,"old":Counter(),"new":Counter()} for label in ("shorter","longer","unchanged")}
 for k,p in groups.items():
  if k[1]!=off:continue
  a,b=p[0],p[1];assert a[0]["id"]==b[0]["id"],k
  delta=b[0]["ticks"]-a[0]["ticks"]
  label="shorter" if delta<0 else "longer" if delta>0 else "unchanged"
  dst=by_fate[label];dst["paired_worlds"]+=1
  upto=min(a[0]["ticks"],b[0]["ticks"])//DAY
  if upto>2:
   dst["before_comparable_endpoints_days"]+=upto-2
   dst["worlds_with_common_days"]+=1
   for arm,pred in (("old",a),("new",b)):
    dst[arm].update({name:sum(x[j] for x in pred[1][2:upto]) for j,name in enumerate(LABELS)})
 for label,vals in by_fate.items():
  for arm in ("old","new"):
   v=vals[arm];v["hungry"]=sum(v[l] for l in LABELS[4:9])
  print(json.dumps({"age_off":off,"outcome":label,**vals},sort_keys=True))
