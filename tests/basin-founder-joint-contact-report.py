from pathlib import Path
from collections import defaultdict
import hashlib,json,statistics,sys
decoder=json.JSONDecoder()
prefix="BASIN_JOINT_CONTACT "
rows=[decoder.raw_decode(l[len(prefix):])[0] for l in Path(sys.argv[1]).read_text().splitlines() if l.startswith(prefix)]
key=lambda r:(r["season"],r["seed"],r["off"],r["arm"])
base=[{k:v for k,v in r.items() if k not in {"contact","peak_gap_with_tail"}} for r in sorted(rows,key=key)]
assert len(base)==48 and {key(r) for r in base}=={(s,e,o,0) for s in range(4) for e in [257,263,269,271,277,281] for o in [False,True]}
digest=hashlib.sha256(json.dumps(base,sort_keys=True,separators=(",",":")).encode()).hexdigest()
assert digest=="2fc420ac1b90dd3ea02521e4c0398447c1f643549fbe35ca7f18cce577f76d9f",digest
print(json.dumps({"baseline":digest,"worlds":len(rows)}))
groups=defaultdict(list)
for r in rows:
 assert all(len(r[k])==4 for k in ["fungi","first_last_feed","days","contact","peak_gap_with_tail"])
 for f,days,c,e,gap in zip(r["fungi"],r["days"],r["contact"],r["first_last_feed"],r["peak_gap_with_tail"]):
  assert len(days)==len(c["masks"])==len(c["joint_ticks"])==len(c["wood_eligible"])==len(c["litter_eligible"])==18
  assert 0<=gap<=f["ticks"]
  n=0
  for d,ms,u,w,l in zip(days,c["masks"],c["joint_ticks"],c["wood_eligible"],c["litter_eligible"]):
   assert len(ms)==16 and sum(ms)==d[0]
   assert sum(ms[i] for i in range(16) if i&1)==d[1]
   assert sum(ms[i] for i in range(16) if i&4)==d[4]
   assert sum(ms[i] for i in range(16) if i&8)==d[5]
   assert 0<=u<=min(9600,ms[7]+ms[11]+ms[15])
   assert d[10]<=w<=sum(ms[i] for i in [3,7,11,15])
   assert d[12]<=l<=sum(ms[i] for i in [3,7,11,15])
   n+=u
  if n: assert 0<=c["first"]<=c["last"]<=f["ticks"] and n<=c["last"]-c["first"]+1
  else: assert c["first"] is None and c["last"] is None and gap==f["ticks"]
  groups[(r["season"],r["off"])].append((f,days,c,e,gap))
for (s,o),rs in sorted(groups.items()):
 med=lambda v:statistics.median(v) if v else None
 end=[f["ticks"]/(9600) for f,_,_,_,_ in rs]
 tail=[(f["ticks"]-(c["last"] or 0))/9600 for f,_,c,_,_ in rs]
 def by_day(indexes):
  pairs=[(d,c["masks"][i],c["joint_ticks"][i],c["wood_eligible"][i],c["litter_eligible"][i])
    for _,days,c,_,_ in rs for i,d in enumerate(days) if i in indexes]
  sums=[sum(m[i] for _,m,_,_,_ in pairs) for i in range(16)]
  return {"visits":sum(sums),"mask_histogram":sums,"joint_tick_sum":sum(u for _,_,u,_,_ in pairs),
          "eligible_visits":[sum(w for _,_,_,w,_ in pairs),sum(l for _,_,_,_,l in pairs)],
          "meals":[sum(d[i] for d,_,_,_,_ in pairs) for i in (10,12)],
          "energy":[sum(d[i] for d,_,_,_,_ in pairs) for i in (11,13,15)]}
 print(json.dumps({"season":s,"expiry_off":o,"founders":len(rs),"lower_mean_days":statistics.mean(end),
  "joint_day1":sum(c["joint_ticks"][0]>0 for _,_,c,_,_ in rs),"joint_later":sum(sum(c["joint_ticks"][1:])>0 for _,_,c,_,_ in rs),
  "fed_later":sum(e[1] is not None and e[1]>9600 for _,_,_,e,_ in rs),"no_joint":sum(c["last"] is None for _,_,c,_,_ in rs),
  "median_final_no_joint_days":med(tail),"median_peak_gap_days":med([g/9600 for *_,g in rs]),
  "day1":by_day([0]),"days2_18":by_day(range(1,18))},sort_keys=True))
