"""Archive-only preregistered 14-day settling screen; not release criteria."""
from hashlib import sha256
from pathlib import Path
import json
import re
import sys
from collections import Counter

P = "5e62d7b3daf299836c3140e0040eff2e1e09ad19"
D = 9600
CASES = ("f0-20","f0-21","m300-h1","m300-n3","m450-h1","m450-n3")
F = json.loads(Path(__file__).with_name("archived-meadow.json").read_text())["settle_baselines"]
ARM = ("stock","defer")


def digest(x):
    return sha256(json.dumps(x,separators=(",",":"),sort_keys=True).encode()).hexdigest()


def read(f, name, count):
    a = [json.loads(r[len(name)+1:]) for r in f.read_text().splitlines() if r.startswith(name+" ")]
    assert len(a)==count,(f,name,len(a),count)
    return a


def validate(path, files):
    assert {p.relative_to(path).as_posix() for p in path.rglob("*") if p.is_file()} == set(files)|{"evidence.sha256"}
    names = set()
    for x in (path/"evidence.sha256").read_text().splitlines():
        h,k=x.split("  ",1)
        assert k in files and k not in names and sha256((path/k).read_bytes()).hexdigest()==h
        names.add(k)
    assert names==set(files)


def arm(d,case,mode):
    f=d/mode/"run.log"
    assert read(f,"SETTLE_ARM",1)==[mode]
    assert "test result: ok. 1 passed; 0 failed;" in f.read_text()
    stock=F[case]; k=case.startswith("f0"); t0=stock["start"]["start"]
    h,=read(f,"GRF_START",1)
    assert h=={**stock["start"],"days":14,"end":t0+14*D}
    initial,=read(f,"SETTLE_INPUT",1)
    assert digest(initial)==stock["input_digest"]
    day=read(f,"GRF_DAY",14 if k else 15)
    if mode=="stock": assert digest(day)==stock["prefix_digest"],(case,"exact current stock dynamics")
    cash=read(f,"GRF_LEDGER",15)
    s=read(f,"SETTLE_DAILY",15)
    assert all(d["day"]==j and d["tick"]==t0+j*D for j,d in enumerate(s))
    assert all((l["day"],l["tick"],l["water"],l["mineral"])==(j,t0+j*D,h["water"],h["mineral"]) for j,l in enumerate(cash))
    assert all(x["bites"]==sum(x["meal_types"]) and len(x["meal_types"])==6 for x in s)
    for a,b in zip(s,s[1:]):
        assert b["attempts"]>=a["attempts"]
        assert all(i<=j for i,j in zip(a["meal_types"],b["meal_types"]))
    if k: assert day[0]["case"]==int(case[3:]) and 0<=day[0]["live_founders"]<=100
    n,=read(f,"GRF_FATE_COUNT",1)
    rows=read(f,"GRF_FATE",n)
    counts,=read(f,"GRF_EXPECTED",1)
    assert counts==[sum(r["generation"]==g for r in rows) for g in (1,2)]
    assert len({p["seed"] for p in rows})==n
    indexed={r["seed"]:r for r in rows if r["generation"]==(1 if k else 2)}
    kids={i:r["child"] for i,r in indexed.items() if r["child"] is not None}
    assert len(set(z["owner"] for z in kids.values()))==len(kids)
    for i,g in kids.items():
        r=indexed[i]
        assert r["seed_end"]==[g["birth"],"Germinated"] and g["birth"]>=r["emitted"]
    assert (k and counts[0]==day[-1]["F0_seeds"]) or (not k and counts[0]==0 and counts[1]<=day[-1]["true_new_family_seeds"])
    tot,=read(f,"SETTLE_TOTAL",1)
    assert not tot["anonymous"],(case,mode,tot)
    assert tot["defer"]==(mode=="defer")
    hits=read(f,"SETTLE_HIT",tot["unique"])
    assert tot["attempts"]==s[-1]["attempts"]==sum(r["hit"]["ticks"] for r in hits)
    keys={r["hit"]["id"] for r in hits}; assert len(keys)==len(hits)
    pred={}
    for r in hits:
        v=r["hit"];i=v["id"]
        assert t0<=r["emitted"]<=v["first"]<=v["last"]<=t0+14*D
        assert v["first_depth"] in (1,2) and v["first_image"][0]==19 and len(v["first_image"])==4
        assert len(v["depth_hist"])==2 and v["depth_hist"][v["first_depth"]-1]>0 and sum(v["depth_hist"])==v["ticks"]>=1
        assert v["first_birth"]>0 and (r["seed_end"] is None or r["seed_end"][0]>=v["last"])
        if not tot["defer"]: assert v["ticks"]==1 and r["seed_end"]==[v["first"],"Germinated"]
        if i not in indexed:continue
        original=indexed[i]
        assert not r["arrival"] and original["mother"]==r["parent"] and original["emitted"]==r["emitted"] and original["seed_end"]==r["seed_end"]
        if mode=="defer" and i in kids:assert kids[i]["birth"]>v["last"]
        pred[i]=r
    rooted1=lambda g:g["samples"]["root_1d"] is not None
    rooted7=lambda g:g["samples"]["age7_rooted"] is True
    edible7=lambda g:g["samples"]["age7_edible"] is True
    assert all(rooted7(g) for g in kids.values() if edible7(g))
    early=lambda g:g["end"] is not None and g["end"][1]=="Detached" and g["end"][0]-g["birth"]<=16
    timely=lambda g:g["birth"]<=t0+7*D
    rescued=[kids[i] for i in pred if i in kids]
    m,=read(f,"SETTLE_MITE_WEB",1);fun,=read(f,"SETTLE_FUNGAL_WEB",1)
    assert 0<=m["same_individual_alive_one_day"]<=m["all_direct"]
    state=(d/mode/"engine.sha256").read_text().splitlines()
    assert len(state)==1 and re.fullmatch("[0-9a-f]{64}",state[0])
    late=[y-x for x,y in zip(s[7]["meal_types"],s[14]["meal_types"])]
    return dict(start=h, initial=initial, sig=state[0], actual=len(indexed), germinated=len(kids),
        early_detach=sum(early(g) for g in kids.values()), early_detach_day7_matched=sum(timely(g) and early(g) for g in kids.values()),
        rooted1=sum(rooted1(g) for g in kids.values()), rooted7=sum(rooted7(g) for g in kids.values()),
        edible7=sum(edible7(g) for g in kids.values()), age7_measured=sum(g["samples"]["age7_sample"] is not None for g in kids.values()),
        still_germinable_seed_stock=sum(r["seed_alive_at_end"] for r in indexed.values()), physically_indexed_timing_cases=len(pred),
        true_hit_native_germination=len(rescued), true_indexed_hit_later_germinated=len(rescued) if mode=="defer" else 0,
        true_indexed_hit_later_root1=sum(rooted1(g) for g in rescued) if mode=="defer" else 0,
        true_indexed_hit_later_root1_7edible=sum(rooted1(g) and edible7(g) for g in rescued) if mode=="defer" else 0,
        true_hit_fates=dict(Counter(r["seed_end"][1] if r["seed_end"] else "still_alive" for r in pred.values())),
        second_week_food=sum(v["real_tiles"] for v in s[8:15]), second_week_typed_bites=late,
        real_mite_day1=m["same_individual_alive_one_day"], late_fungi_day_cells=sum(v["fungi"] for v in s[8:15]),
        fungal_true_births=fun["true_own_offspring"], all_hit=tot, hit_family=list(pred.values()))


def regress(a,b):
    harm=[]
    for k,n,pc in (("actual",20,90),("rooted1",10,75),("second_week_food",20,85),
                   ("real_mite_day1",20,70),("late_fungi_day_cells",8,50),("fungal_true_births",12,60)):
        if a[k]>=n and b[k]*100<a[k]*pc:harm.append(k)
    for k in ("rooted7","edible7"):
        if a[k]>=3 and b[k]+2<a[k]:harm.append(k)
    for t in [0,1]:
        x,y=a["second_week_typed_bites"][t],b["second_week_typed_bites"][t]
        if x>=20 and y*100<x*70:harm.append(("real_leaf_bites","real_seed_bites")[t])
    return harm


def main(raw,out,sha):
    assert re.fullmatch("[0-9a-f]{40}",sha)
    assert {p.name for p in raw.iterdir()}=={"settle-seed-guard"}|{"settle-seed-"+c for c in CASES}
    g=raw/"settle-seed-guard";validate(g,{"meta.txt","micro.log"})
    m=(g/"meta.txt").read_text().splitlines()
    assert m[:2]==[sha,P] and len(m)==3 and re.fullmatch("[0-9a-f]{64}  crate/Cargo.lock",m[2])
    assert "test result: ok. 1 passed; 0 failed;" in (g/"micro.log").read_text()
    assert read(g/"micro.log","SETTLE_MICRO",1)==[dict(defer_depths=[1,2],untouched_defaults=5,exact_draw=True,
       actual_normal_seed_and_litter_motion=True,same_seed_native_germinated_and_rooted=True,unchanged_WN_birth_identity_precommit=True)]
    p=[]
    for c in CASES:
        d=raw/("settle-seed-"+c);validate(d,{"meta.txt","setup.log"}|{a+"/"+x for a in ARM for x in ("run.log","engine.sha256")})
        assert (d/"meta.txt").read_text().splitlines()==[sha,P,c,m[2]]
        if c.startswith("m"):assert read(d/"setup.log","GRF_MAP_SETUP",1)==[F[c]["setup"]]
        else:assert (d/"setup.log").read_text()==f"registered stock founders {c}\n"
        a,b=(arm(d,c,x) for x in ARM)
        assert a["start"]==b["start"] and a["initial"]==b["initial"]
        p.append(dict(case=c,stock=a,defer=b,harm=regress(a,b)))
    group={}
    for n in (300,450):
        rows=[a for a in p if a["case"].startswith(f"m{n}")]
        def aggregate(k,mode):return sum(r[mode][k] for r in rows)
        before,after=(aggregate("early_detach",mode) for mode in ARM)
        fresh=next(r for r in rows if r["case"].endswith("-n3"))
        group[n]=dict(exposure=aggregate("physically_indexed_timing_cases","defer")>=6,
            actually_germinated=aggregate("true_indexed_hit_later_germinated","defer")>=2,
            later_edible=aggregate("true_indexed_hit_later_root1_7edible","defer")>=1,
            root1_gain=aggregate("rooted1","defer")>aggregate("rooted1","stock"),
            fewer_early_detach=before>=3 and (before-after)>=3 and after*100<=before*90,
            fresh_retains_real_roots=fresh["defer"]["true_indexed_hit_later_root1"]>0 and fresh["defer"]["rooted1"]>=fresh["stock"]["rooted1"])
    harm=any(q["harm"] for q in p)
    if harm: label="VALID_SETTLING_14D_MATERIAL_REGRESSION"
    elif all(all(a.values()) for a in group.values()): label="VALID_SETTLING_14D_INDEPENDENT_LONG_TEST_ONLY"
    else: label="VALID_SETTLING_14D_GATE_NOT_MET"
    for q in p:
        a,b=q["stock"],q["defer"]
        print(q["case"],"births",a["actual"],b["actual"],"early detach",a["early_detach"],b["early_detach"],
              "rooted1",a["rooted1"],b["rooted1"],"edible7",a["edible7"],b["edible7"],
              "actual defer/later germinated/edible",b["physically_indexed_timing_cases"],b["true_indexed_hit_later_germinated"],
              b["true_indexed_hit_later_root1_7edible"], "late week meals",a["second_week_typed_bites"],b["second_week_typed_bites"],q["harm"])
    print("RECEIPT_CLASS="+label)
    out.write_text(json.dumps(dict(label=label,groups=group,exact_head=sha,cases=p),sort_keys=True,indent=2)+"\n")
    return 0 if label=="VALID_SETTLING_14D_INDEPENDENT_LONG_TEST_ONLY" else 3

if __name__=="__main__":
    sys.exit(main(Path(sys.argv[1]),Path(sys.argv[2]),sys.argv[3]))
