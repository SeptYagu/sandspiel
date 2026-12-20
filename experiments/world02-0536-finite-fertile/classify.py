"""Optional finite starter resource evidence; no shipping or reproduction attainment."""
from pathlib import Path
from hashlib import sha256
import json,os,re,sys

SHA=os.environ["GITHUB_SHA"]
BASE=json.loads(Path(__file__).with_name("closed-reference.json").read_bytes())
SIZES=(300,450)
WINDOWS=((8,14),(15,21),(22,28),(29,35))
OLD_DONT_COMPARE=("initial_seed_germinations","rooted_gen2_consecutive")
STATES=("two_shelves","no_v1_bounded_bank","no_two_separated_seeded_shelves")

def parsed(file,key,count):
    out=[json.loads(l.removeprefix(key+" ")) for l in file.read_text().splitlines() if l.startswith(key+" ")]
    assert len(out)==count,(file,key,len(out))
    return out
def canon_sha(x):
    return sha256(json.dumps(x,sort_keys=True,separators=(",",":")).encode()).hexdigest()
def seed_for(case):
    return f"world02-closed-shelves-holdout-{case:02}" if case<=4 else f"world02-fertile-fresh-{case-4:02}"

def read(folder,n,case):
    name=seed_for(case)
    r=folder/f"world02-fertile-{n}-{case}"
    m=(r/"meta.txt").read_text().splitlines()
    assert len(m)==7 and m[:3]==[SHA,str(n),str(case)]
    assert re.fullmatch(r"[0-9a-f]{64}  crate/Cargo.lock",m[3])
    z=parsed(r/"layout.txt","WORLD02_LAYOUT",1)[0]
    assert (z["size"],z["seed"],z["startTick"])==(n,name,0)
    assert z["variant"]=="finite-fertile-starter-meadow-evidence-v1" and z["status"] in STATES
    assert z["backupEnvelope"].startswith("legacy orientation")
    assert all(re.fullmatch(r"[0-9a-f]{64}",z[k]) for k in ("pairBase","pairAdjusted","redistributedBytes","heat","geometry","waterMask"))
    yes=z["status"]=="two_shelves"
    if yes:
        a,b=z["shelves"]
        width=(n*6+99)//100
        assert a["end"]<b["start"] and all(g["seeds"]>0 and len(g["columns"])==width for g in (a,b))
        assert a["end"]+width<=b["start"]
        assert len({z["pairBase"],z["pairAdjusted"],z["redistributedBytes"]})==3
        assert (z["creditWater"],z["creditMineral"])==(12*width,6*width)
    else:
        assert not z["shelves"] and z["pairBase"]==z["pairAdjusted"]==z["redistributedBytes"]
        assert z["creditWater"]==z["creditMineral"]==0
    sums=z["totals"];s={}
    for arm in ("v1","fertile"):
        p=r/f"{arm}.log"
        assert re.search(r"^test result: ok\. 1 passed; 0 failed;",p.read_text(),re.M)
        data=parsed(p,"WORLD02_DAY",36)
        assert [d["day"] for d in data]==list(range(36))
        for d in data:
            assert (d["arm"],d["size"],d["seed"])==(arm,n,name) and d["tick"]==9600*d["day"]
            assert d["water"]==sums["liquid"]+sums["soilWater"]+(z["creditWater"] if arm=="fertile" else 0)
            assert d["mineral"]==sums["minerals"]+sums["structureMinerals"]+(z["creditMineral"] if arm=="fertile" else 0)
            assert 0<=d["rooted_gen2_consecutive"]<=d["rooted_gen2"]<=d["alive_gen2"]
            assert 0<=d["alive_gen1"]<=d["initial_seed_germinations"]<=sums["seeds"]
            assert 0<=d["wet_connected_sites"]<=d["wet_surface_sites"] and 0<=d["daily_rewetted_sites"]<=d["wet_surface_sites"]
            assert 0<=d["mite_f1_one_day"]<=d["active_mite_f1"]
        for k in ("established_gen1_ids","initial_seed_germinations","established_gen2_ids","true_new_family_seeds",
                  "active_mite_f1","mite_f1_one_day","fungal_births"):
            vals=[d[k] for d in data];assert vals==sorted(vals)
        s[arm]=data
    archived=BASE["cases"].get(f"{n}:{name}")
    if case<=4:
        assert archived is not None
        assert z["pairBase"]==archived["base_cell_sha"] and z["redistributedBytes"]==archived["old_redistributed_cell_sha"]
        assert z["status"]==archived["old_allocator_status"]
        assert canon_sha([{k:v for k,v in d.items() if k not in OLD_DONT_COMPARE} for d in s["v1"]])==archived["control_state"]
    else:assert archived is None
    if not yes:
        both=lambda x:[{k:v for k,v in d.items() if k!="arm"} for d in x]
        assert both(s["v1"])==both(s["fertile"]),"unchanged unqualified board must be exactly same ecology"
    return z,s,archived,m[3:]

def week(rows):
    rec=[]
    for lo,hi in WINDOWS:
        x=rows[lo:hi+1]
        v={k:sum(d[k] for d in x) for k in (
            "rooted_edible","rooted_gen2","mite_meals","fungi_alive","daily_rewetted_sites","wet_connected_sites")}
        v["days_without_edible"]=sum(d["rooted_edible"]==0 for d in x)
        v["fungal_presence_days"]=sum(d["fungi_alive"]>0 for d in x)
        for k in ("alive_gen2","rooted_gen2","rooted_gen2_consecutive","alive_gen1","initial_seed_germinations",
                  "active_mite_f1","mite_f1_one_day","fungal_births","true_new_family_seeds"):
            v["end_"+k]=x[-1][k]
        rec.append(v)
    return rec

def decide(layout,rows):
    a,b=(week(rows[x]) for x in ("v1","fertile"))
    late=tuple(zip(a[2:],b[2:]));risks=[]
    if all(y["rooted_edible"]<x["rooted_edible"] for x,y in late):
        risks.append("both_late_weeks_rooted_forage_loss")
    if any(y["days_without_edible"]>=x["days_without_edible"]+2 and y["rooted_edible"]<x["rooted_edible"] for x,y in late):
        risks.append("recurrent_food_empty_days")
    if all(y["end_rooted_gen2"]<x["end_rooted_gen2"] for x,y in late):
        risks.append("both_late_checkpoints_rooted_successor_loss")
    if all(y["mite_meals"]<x["mite_meals"] for x,y in late) and (
       b[-1]["end_active_mite_f1"]<a[-1]["end_active_mite_f1"] or b[-1]["end_mite_f1_one_day"]<a[-1]["end_mite_f1_one_day"]):
        risks.append("actual_late_mite_feeding_and_demography_loss")
    x,y=(j[-1]["end_mite_f1_one_day"] for j in (a,b))
    if x-y>=4 and 4*y<=3*x:risks.append("material_one_day_mite_offspring_loss")
    if all(x["fungal_presence_days"]>0 and y["fungal_presence_days"]==0 for x,y in late):
        risks.append("lost_repeated_late_living_fungi")
    if all(rows["fertile"][d]["alive_gen1"]<rows["v1"][d]["alive_gen1"] for d in (4,12)):
        risks.append("both_early_checkpoints_fewer_living_first_seed_descendants")
    gains=layout["status"]=="two_shelves" and all(y["rooted_edible"]>x["rooted_edible"] and
       y["days_without_edible"]<=x["days_without_edible"] for x,y in late)
    successors=b[-1]["end_rooted_gen2"]>a[-1]["end_rooted_gen2"] and (
        b[-1]["end_rooted_gen2_consecutive"]>0 and
        b[-1]["end_rooted_gen2_consecutive"]>=a[-1]["end_rooted_gen2_consecutive"])
    return dict(weekly={"v1":a,"fertile":b},risks=risks,late_grass_gain=bool(gains),
      rooted_second_gen_gain=bool(successors),qualifying=bool(gains and successors and not risks))

def main():
    folder,out=map(Path,sys.argv[1:])
    cases=[];scopes=[];lock=None
    for n in SIZES:
        local=[]
        for case in range(1,9):
            z,rows,arch,tool=read(folder,n,case)
            if lock is None:lock=tool
            assert tool==lock
            d=decide(z,rows)
            item=dict(size=n,case=case,seed=z["seed"],status=z["status"],layout=z,
                archived_redistribution=arch,raw=rows,**d)
            local.append(item);cases.append(item)
            x,y=(d["weekly"][k] for k in ("v1","fertile"))
            ar=[l["rooted_edible"] for l in arch["redistributed"][2:]] if arch else None
            print(n,case,z["status"],"true opening W/N",z["creditWater"],z["creditMineral"],
                  "late forage v1→fertile old redistributed", [v["rooted_edible"] for v in x[2:]], [v["rooted_edible"] for v in y[2:]],ar,
                  "day35 rooted true G2+",x[-1]["end_rooted_gen2"],y[-1]["end_rooted_gen2"],
                  "mite F1 day1",x[-1]["end_mite_f1_one_day"],y[-1]["end_mite_f1_one_day"],d["risks"])
        ready=[q for q in local if q["qualifying"]];fresh=[q for q in ready if q["case"]>4]
        bad={q["seed"]:q["risks"] for q in local if q["risks"]}
        eligible=sum(q["status"]=="two_shelves" for q in local)
        scopes.append(dict(size=n,eligible=eligible,qualifying=len(ready),fresh=len(fresh),risks=bad,
            scope_signal=eligible==8 and len(ready)>=6 and len(fresh)>=3 and not bad))
    ok=[q["size"] for q in scopes if q["scope_signal"]]
    label=("NATIVE_FINITE_MEADOW_SIZE_SCOPE_ONLY_NOT_RELEASE" if ok else "VALID_FERTILE_MEADOW_ECOLOGICAL_REGRESSION"
           if any(s["risks"] for s in scopes) else "VALID_FERTILE_MEADOW_NO_REPLICATED_SCOPE")
    print("RECEIPT_CLASS="+label)
    out.write_text(json.dumps(dict(label=label,eligible_size_scopes=ok,old_redistribution_ref=BASE["old_source"],
        scopes=scopes,tools=lock,cases=cases),indent=2)+"\n")
    return 0 if ok else 3

if __name__=="__main__":sys.exit(main())
