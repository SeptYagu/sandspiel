"""Pre-registered stock / local grace ecology screen, not release approval."""
import json,os,sys
from collections import Counter
from hashlib import sha256
from pathlib import Path
P="5e62d7b3daf299836c3140e0040eff2e1e09ad19";SHA=os.environ["GITHUB_SHA"]
D=9600;Q=D//8
FROOT=(0,1,4,5)
M=[f"m{n}-{s}" for n in (300,450) for s in ("h1","n2","n3","n4")]
CASES=[f"f0-{k}" for k in FROOT]+M
H=Path(__file__).parent
OLD=json.loads((H/"archived-r32b.json").read_text())["rows"]
FOUND=json.loads((H/"archived-f0.json").read_text())["rows"]
def obj(x):return sha256(json.dumps(x,sort_keys=True,separators=(",",":")).encode()).hexdigest()
def log(path,key,count):
    l=[json.loads(x[len(key)+1:]) for x in path.read_text().splitlines() if x.startswith(key+" ")]
    assert len(l)==count,(path,key,len(l),count)
    return l
def group(day,a,b,key):
    return sum(x[key] for x in day if a<=x["day"]<=b)
def load(root,case,arm):
    d=root/f"gap-{case}-{arm}";meta=(d/"meta.txt").read_text().splitlines();p=d/"run.log"
    assert meta[:4]==[SHA,P,case,arm]
    assert "test result: ok. 1 passed; 0 failed;" in (d/"micro.log").read_text()
    assert "test result: ok. 1 passed; 0 failed;" in p.read_text()
    assert log(p,"GAP_ARM",1)==[arm]
    f=case.startswith("f0");suffix=case[5:]
    size=301 if f else int(case[1:4]);k=int(case[3:]) if f else None
    start=({5:10}.get(k,0) if f else {"n3":20,"n4":10}.get(suffix,0))*D
    days=37 if f else 35
    head,=log(p,"GRF_START",1)
    assert (head["label"],head["mode"],head["start"],head["days"],head["end"])==(case,"on",start,days,start+days*D)
    daily=log(p,"GRF_DAY",days if f else days+1)
    ledger=log(p,"GRF_LEDGER",days+1)
    g=log(p,"GAP_DAILY",days+1)
    assert [x["day"] for x in ledger]==[x["day"] for x in g]==list(range(days+1))
    assert all((l["tick"],l["water"],l["mineral"])==(start+l["day"]*D,head["water"],head["mineral"]) for l in ledger)
    assert all(x["tick"]==start+x["day"]*D for x in g)
    assert all(x["bites"]<=y["bites"] for x,y in zip(g,g[1:]))
    n0=log(p,"GRF_FATE_COUNT",1)[0]; family=log(p,"GRF_FATE",n0)
    expected=log(p,"GRF_EXPECTED",1)[0]
    assert expected==[sum(w["generation"]==i for w in family) for i in (1,2)]
    assert len(set(x["seed"] for x in family))==len(family)
    descendants={x["child"]["owner"]:x for x in family if x["child"]}
    assert len(descendants)==sum(x["child"] is not None for x in family)
    all_events=log(p,"GAP_ALL",1)[0]; c=log(p,"GAP_COUNT",1)[0]; ev=log(p,"GAP_OWNER",c)
    if arm=="stock":assert all_events==0 and c==0
    assert sum(x["steps"] for x in ev)<=all_events
    assert len(set(x["owner"] for x in ev))==len(ev)
    state=(d/"engine.state").read_text().split()[0]
    if f:
        assert head["initial_seeds"]==0 and expected[0]==daily[-1]["F0_seeds"]
        life,=log(p,"GAP_F0_LIFE",1)
        assert len(life)==100 and daily[-1]["live_founders"]==0
        alive=sum(x[0] for x in life)
        if arm=="stock":
            assert obj(daily)==FOUND[str(k)]["daily"],(case,"frozen stock F0 day parity")
            assert daily[-1]==FOUND[str(k)]["final"]
    else:
        setup,=log(d/"setup.log","GRF_MAP_SETUP",1)
        seed=(f"grass-support-opening-stock-20261220-{size}-n2" if suffix=="n2" else
            f"young-gap-heldout-20261220-{size}-{suffix}" if suffix in ("n3","n4") else "world02-closed-shelves-holdout-01")
        habitat="wetland" if suffix in ("n2","n4") else "grassland"
        assert (setup["size"],setup["seed"],setup["habitat"],setup["startDay"])==(size,seed,habitat,start//D)
        assert (head["initial_seeds"],head["water"],head["mineral"])==(setup["seeds"],setup["water"],setup["mineral"])
        assert expected[0]==0 and len(family)<=daily[-1]["true_new_family_seeds"]
        alive=None
        if case in OLD:
            assert {k:x for k,x in setup.items() if k!="startDay"}==OLD[case]["map"]
            if arm=="stock":
                assert state==OLD[case]["state"] and obj(daily)==OLD[case]["days"] and obj(family)==OLD[case]["fates"],(case,"frozen R32b stock parity")
    for x in ev:
        assert 0<x["steps"]==x["soil"]+x["organic"] and start<=x["first"]<=x["last"]<=head["end"]
        assert x["first_birth"]>0
        assert x["genuine_contact_after"] is None or x["first"]<x["genuine_contact_after"]<=head["end"]
    chosen=[x for x in family if x["generation"]==(1 if f else 2) and x["child"]]
    kids=[x["child"] for x in chosen]
    measure=[a for a in kids if a["samples"]["age7_sample"] is not None]
    food=[a for a in measure if a["samples"]["age7_edible"]]
    root7=sum(a["samples"]["age7_rooted"] for a in measure)
    res=[]
    for e in ev:
        a=descendants.get(e["owner"],{}).get("child")
        if a and descendants[a["owner"]]["generation"]==(1 if f else 2):
            assert e["first"]>=a["birth"] and e["last"]-a["birth"]<4*Q
            if e["genuine_contact_after"] and a["samples"]["age7_edible"]:
                res.append({"owner":a["owner"],"first":e["first"],"real_contact":e["genuine_contact_after"],"age7_sample":a["samples"]["age7_sample"]})
    starts={x["day"]:x for x in g}
    wk=[starts[b]["bites"]-starts[a]["bites"] for a,b in ((21,28),(28,35))]
    mite=log(p,"GAP_MITE_F0",1)[0]
    final=daily[-1]
    return dict(case=case,arm=arm,size=size,head=head,state=state,
        map=setup if not f else None,founders=life if f else None,founder_ticks=alive,
        seeds=expected[0] if f else expected[1],germinated=len(kids),eligible7=len(measure),root7=root7,edible7=len(food),
        uncounted_age7=len(kids)-len(measure),genuine_rescues=res,
        late_tiles=group(g,22,35,"real_tiles"),late_bites=sum(wk),late_week_bites=wk,mites=mite,
        terminal_real_edible=starts[days]["real_tiles"],terminal_mites=starts[days]["mites"],terminal_fungi=starts[days]["fungi"],
        founder_stays_alive=not f or final["live_founders"]!=0,grace_events=all_events,grace_owners=c)
def threshold(a,b):
    rejects=[];f=a["case"].startswith("f0")
    def guarded(key,ratio):
        if a[key] and 100*b[key] < ratio*a[key]:rejects.append(key)
    for k,v in (("late_tiles",90),("late_bites",85),("seeds",95)):guarded(k,v)
    for i,(x,y) in enumerate(zip(a["late_week_bites"],b["late_week_bites"]),1):
        if x>=20 and 3*y<2*x:rejects.append(f"late_week_{i}_bites")
    if a["edible7"]>=3 and b["edible7"]<a["edible7"]-2:
        rejects.append("age7_edible_absolute")
    if f and 100*b["founder_ticks"]<95*a["founder_ticks"]:rejects.append("normal_founder_lifetime")
    x,y=a["mites"],b["mites"]
    assert x["founders"]==y["founders"]
    if x["founders"] and x["ticks"] and 100*y["ticks"]<95*x["ticks"]:rejects.append("unchanged_mite_founder_survival")
    if x["founders"] and x["children"]>=5 and 100*y["children"]<85*x["children"]:rejects.append("unchanged_mite_founder_offspring")
    if a["terminal_fungi"]>=5 and 2*b["terminal_fungi"]<a["terminal_fungi"]:rejects.append("terminal_fungal_guard")
    return sorted(rejects)
def main():
    root,out=map(Path,sys.argv[1:]);pairs=[]
    for case in CASES:
        a,b=(load(root,case,arm) for arm in ("stock","gap"))
        assert a["head"]==b["head"] and a["map"]==b["map"]
        pairs.append({"case":case,"stock":a,"gap":b,"rejects":threshold(a,b)})
    held=[p for p in pairs if p["case"].endswith(("n3","n4"))]
    sizes={n:any(p["gap"]["size"]==n and len(p["gap"]["genuine_rescues"])>=1 for p in held) for n in (300,450)}
    def effect(group):
        count=lambda arm,k:sum(p[arm][k] for p in group)
        return [count("stock","edible7"),count("gap","edible7"),count("stock","eligible7"),count("gap","eligible7")]
    s,g,sn,gn=effect(held)
    durable=all(sizes.values()) and g>=s+2 and gn>0 and (sn==0 or g*sn>s*gn)
    any_harm=any(p["rejects"] for p in pairs)
    target=all(p["gap"]["seeds"]>=1000 for p in pairs if p["case"].startswith("f0"))
    label=("VALID_GRACE_MATERIAL_REGRESSION" if any_harm else "VALID_REPLICATED_DURABLE_GRASS_INCREMENT_REVIEW_ONLY" if durable
        else "VALID_NO_REPLICATED_DURABLE_GRASS_GAIN")
    for p in pairs:
        a,b=p["stock"],p["gap"]
        print(p["case"],"seeds",a["seeds"],b["seeds"],"age7 rooted/edible",a["root7"],a["edible7"],b["root7"],b["edible7"],
            "late exposed/bites",a["late_tiles"],a["late_bites"],b["late_tiles"],b["late_bites"],"rescue",len(b["genuine_rescues"]),p["rejects"])
    print("RECEIPT_CLASS="+label,"fresh edible",s,g,"eligible",sn,gn,"actual both sizes",sizes,"REPRO10",target)
    out.write_text(json.dumps(dict(label=label,pairs=pairs,fresh_age7=[s,g,sn,gn],fresh_real_rescues=sizes,repro10=target),indent=2)+"\n")
    return 0 if durable and not any_harm else 3
if __name__=="__main__":sys.exit(main())
