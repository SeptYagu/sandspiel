"""Analyze complete paired Actions logs. No game code is run by this script."""
import json, os, re, sys
from pathlib import Path
root=Path(sys.argv[1])
def read(arm,k):
    p=root/f"grass10-{arm}-{k}"/"full.log"
    lines=p.read_text().splitlines()
    def get(tag):
        return [dict(x.split("=",1) for x in s.split()[1:] if "=" in x) for s in lines if s.startswith(tag+" ")]
    ds,ps,stocks,results=map(get,["GRASS10_DAY","GRASS10_PARENT","GRASS10_STOCK","GRASS10_DONE"])
    assert all(int(row["case"])==k for row in ds+ps+stocks+results)
    assert len(stocks)==len(results)==1 and len(ds)==37 and len(ps)==100
    assert [int(x["day"]) for x in ds]==list(range(1,38))
    r,s=results[0],stocks[0]
    # Support finish=Some((tick, Outcome)) spaces separately; no need for that column here.
    assert int(r["founders"])==100 and len({p["id"] for p in ps})==100
    counts=[int(p["seeds"]) for p in ps];d=[int(x["F0_seeds"]) for x in ds]
    assert d==sorted(d) and sum(counts)==d[-1]==int(r["seeds"])
    assert (r["pass"]=="true")==(int(r["seeds"])>=1000)
    assert sum(n==0 for n in counts)==int(r["zero"])
    assert int(r["sampled_rooted_day"])<=int(r["F1_plants"])<=int(r["seeds"])
    assert int(s["F0_seed_live"])<=int(s["all_seeds_including_parked"])
    assert any(re.fullmatch(r"test result: ok\. 1 passed; 0 failed;.*",line) for line in lines)
    meta=(p.parent/"meta.txt").read_text().splitlines()
    assert meta[0]==os.environ["GITHUB_SHA"] and meta[1]==arm and int(meta[2])==k
    assert len(meta)>6 and re.fullmatch(r"[0-9a-f]{64}  crate/Cargo.lock",meta[3])
    return {**r,"toolchain":meta[3:6],"censored":int(s["F0_censored"]),"ids":sorted(int(row["id"]) for row in ps)}
evidence=[]
for case in [0,1]:
    b,c=[read(arm,case) for arm in ["control","candidate"]]
    assert all(b[x]==c[x] for x in ("rng","ids","water","mineral","toolchain"))
    del b["ids"];del c["ids"]
    delta=int(c["seeds"])-int(b["seeds"])
    evidence.append(dict(case=case,control=b,candidate=c,delta=delta))
print(json.dumps(evidence,sort_keys=True,indent=2))
positive=any(e["delta"]>0 for e in evidence)
quality=all(int(e["candidate"]["sampled_rooted_day"])>0 and
            int(e["candidate"]["sampled_rooted_day"])>=int(e["control"]["sampled_rooted_day"])
            for e in evidence)
print("COMPLETE_RECEIPTS=yes INCREMENTAL_CANDIDATE="+str(positive)+
      " SAMPLED_ROOT_EVIDENCE="+str(quality)+" PUBLISH_AUTHORIZED=no REMAINING_CASES=2,3,4,5")
# A passed first-wave comparison is not release authorization or achieved 10x.
# No synthetic green if receipts are absent/partial or both candidate arms are flat/worse.
if not positive:
    print("RECEIPT_CLASS=VALID_NO_POSITIVE_GAIN",flush=True)
    raise SystemExit("No observed positive F0 seed change in these two cases")
if any(e["delta"]<0 for e in evidence) or not quality:
    print("RECEIPT_CLASS=VALID_MIXED_OR_ROOT_REGRESSION",flush=True)
    raise SystemExit("Mixed change or no independently rooted continuation; review, not automatic acceptance")
print("RECEIPT_CLASS=VALID_PAIRED_POSITIVE_NOT_RELEASE",flush=True)
