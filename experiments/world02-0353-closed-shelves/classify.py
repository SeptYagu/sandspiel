"""Audit native receipts; valid mixed or negative results remain explicit."""
from pathlib import Path
import json,os,re,sys

SIZES=(300,450)
WINDOWS=((8,14),(15,21),(22,28),(29,35))
GIT=os.environ["GITHUB_SHA"]
COUNT=4

def parse_text(file,key,count):
    z=[json.loads(line.removeprefix(key+" ")) for line in file.read_text().splitlines() if line.startswith(key+" ")]
    assert len(z)==count,(str(file),key,len(z))
    return z

def read(folder,size,i):
    seed=f"world02-closed-shelves-holdout-{i:02}"
    r=folder/f"world02-shelves-{size}-{i}"
    m=(r/"meta.txt").read_text().splitlines()
    assert m[:3]==[GIT,str(size),str(i)] and len(m)==7
    assert re.fullmatch(r"[0-9a-f]{64}  crate/Cargo.lock",m[3])
    z=parse_text(r/"layout.txt","WORLD02_LAYOUT",1)[0]
    assert z["size"]==size and z["seed"]==seed and z["startTick"]==0
    assert z["backupEnvelope"].startswith("legacy orientation")
    assert all(re.fullmatch("[0-9a-f]{64}",z[k]) for k in ("pairBase","pairAdjusted","heat","geometry","waterMask"))
    full={}
    receipt=z["totals"]
    assert z["status"] in ("two_shelves","no_v1_bounded_bank","no_two_separated_seeded_shelves")
    if z["status"]=="two_shelves":
        a,b=z["shelves"]
        assert a["end"]<b["start"] and all(g["seeds"]>=1 for g in (a,b))
        assert z["pairBase"]!=z["pairAdjusted"] and z["transferWater"]>0 and z["transferMineral"]>0
    else:
        assert z["shelves"]==[] and z["pairBase"]==z["pairAdjusted"]
        assert z["transferWater"]==z["transferMineral"]==0
    for arm in ("v1","shelves"):
        path=r/f"{arm}.log"
        assert re.search(r"^test result: ok. 1 passed; 0 failed;",path.read_text(),re.M)
        rows=parse_text(path,"WORLD02_DAY",36)
        assert [row["day"] for row in rows]==list(range(36))
        for row in rows:
            assert row["arm"]==arm and row["size"]==size and row["seed"]==seed
            assert row["tick"]==9600*row["day"]
            assert row["water"]==receipt["soilWater"]+receipt["liquid"]
            assert row["mineral"]==receipt["minerals"]+receipt["structureMinerals"]
            assert 0<=row["rooted_gen2"]<=row["alive_gen2"]
            assert 0<=row["wet_connected_sites"]<=row["wet_surface_sites"]
            assert 0<=row["daily_rewetted_sites"]<=row["wet_surface_sites"]
            assert 0<=row["mite_f1_one_day"]<=row["active_mite_f1"]
        for key in ("established_gen1_ids","established_gen2_ids","true_new_family_seeds",
                    "active_mite_f1","mite_f1_one_day","fungal_births"):
            arr=[row[key] for row in rows];assert arr==sorted(arr)
        full[arm]=rows
    if z["status"]!="two_shelves":
        def strip(a):return [{k:v for k,v in row.items() if k!="arm"} for row in a]
        assert strip(full["v1"])==strip(full["shelves"]),("no-plan-arm changed state",size,i)
    return z,full,m[3:]

def weekly(rows):
    out=[]
    for lo,hi in WINDOWS:
        x=rows[lo:hi+1]
        sum_fields=("rooted_edible","rooted_gen2","mite_meals","fungi_alive","daily_rewetted_sites","wet_connected_sites")
        v={k:sum(d[k] for d in x) for k in sum_fields}
        v["days_without_edible"]=sum(d["rooted_edible"]==0 for d in x)
        v["fungal_presence_days"]=sum(d["fungi_alive"]>0 for d in x)
        for key in ("alive_gen2","rooted_gen2","active_mite_f1","mite_f1_one_day","fungal_births","true_new_family_seeds"):
            v["end_"+key]=x[-1][key]
        out.append(v)
    return out

def decide(z,rows):
    a,b=(weekly(rows[k]) for k in ("v1","shelves"))
    reasons=[]
    late=a[2:],b[2:]
    if all(y["rooted_edible"]<x["rooted_edible"] for x,y in zip(*late)):
        reasons.append("both_late_weeks_rooted_forage_loss")
    if all(y["end_rooted_gen2"]<x["end_rooted_gen2"] for x,y in zip(*late)):
        reasons.append("both_late_checkpoints_rooted_successor_loss")
    if all(y["mite_meals"]<x["mite_meals"] for x,y in zip(*late)) and (
        b[-1]["end_active_mite_f1"]<a[-1]["end_active_mite_f1"] or
        b[-1]["end_mite_f1_one_day"]<a[-1]["end_mite_f1_one_day"]):
        reasons.append("actual_late_mite_feeding_and_demography_loss")
    # Distinguish repeat presence from a one-sample fluctuation and
    # never infer a direct cause for naturally arriving fungi.
    if all(x["fungal_presence_days"]>0 and y["fungal_presence_days"]==0 for x,y in zip(*late)):
        reasons.append("lost_established_late_fungal_presence")
    gains=z["status"]=="two_shelves" and all(
        y["rooted_edible"]>x["rooted_edible"] and y["days_without_edible"]<=x["days_without_edible"]
        for x,y in zip(*late)) and b[-1]["end_rooted_gen2"]>a[-1]["end_rooted_gen2"]
    return dict(weekly={"v1":a,"shelves":b},risks=reasons,continuous_grass_gain=gains,
                qualifying=gains and not reasons,
                wet_shelf_dynamic_delta=[y["wet_connected_sites"]-x["wet_connected_sites"] for x,y in zip(a,b)],
                rewet_site_delta=[y["daily_rewetted_sites"]-x["daily_rewetted_sites"] for x,y in zip(a,b)])

def main():
    folder,result=map(Path,sys.argv[1:])
    report=[]
    lock=None
    for size in SIZES:
        for i in range(1,COUNT+1):
            z,rows,key=read(folder,size,i)
            if lock is None: lock=key
            assert lock==key,("inconsistent lane toolchain or lock",size,i)
            measure=decide(z,rows)
            report.append(dict(size=size,seed=z["seed"],status=z["status"],layout=z,raw_day=rows,**measure))
    sizes=[]
    for n in SIZES:
        g=[row for row in report if row["size"]==n]
        sizes.append(dict(size=n,eligible=sum(r["status"]=="two_shelves" for r in g),
            multi_week_grass_gains=sum(r["continuous_grass_gain"] for r in g),qualifying=sum(r["qualifying"] for r in g),
            risks={r["seed"]:r["risks"] for r in g if r["risks"]}))
    ok=[s for s in sizes if s["eligible"]==COUNT and s["qualifying"]>=3 and not s["risks"]]
    if len(ok)==len(sizes): label="NATIVE_MATCHED_OPTIONAL_SHELF_EVIDENCE_ONLY_NOT_RELEASE"
    elif ok: label="NATIVE_ONE_SIZE_ONLY_NOT_RELEASE"
    elif any(s["risks"] for s in sizes): label="VALID_WORLD02_HABITAT_OR_FAUNA_GUARD_REGRESSION"
    else: label="VALID_WORLD02_SPARSE_OR_NO_REPLICATED_MULTI_WEEK_RENEWAL"
    result.write_text(json.dumps(dict(label=label,tools=lock,sizes=sizes,cases=report),indent=2)+"\n")
    for r in report:
        a,b=(r["weekly"][arm] for arm in ("v1","shelves"))
        print(r["size"],r["seed"],r["status"],"rooted edible w4/w5",[w["rooted_edible"] for w in a[2:]],"->",[w["rooted_edible"] for w in b[2:]],
            "day35 direct family G2+ grounded",a[-1]["end_rooted_gen2"],"->",b[-1]["end_rooted_gen2"],
            "late actual bites",[w["mite_meals"] for w in a[2:]],"->",[w["mite_meals"] for w in b[2:]],
            "F1",[a[-1]["end_active_mite_f1"],b[-1]["end_active_mite_f1"]],
            "late fungus days",[w["fungal_presence_days"] for w in a[2:]],"->",[w["fungal_presence_days"] for w in b[2:]],r["risks"])
    print("RECEIPT_CLASS="+label)
    if label.startswith("VALID_"): return 3
    if len(ok)!=len(sizes): return 2
    return 0

if __name__=="__main__":
    try:
        sys.exit(main())
    except (AssertionError,IndexError,KeyError,ValueError,FileNotFoundError) as exc:
        print("RECEIPT_CLASS=INVALID_OR_INCOMPLETE_WORLD02_EVIDENCE",repr(exc))
        raise
