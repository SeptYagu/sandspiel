"""One genuine draining-cap correction; no release workflow. Frozen native comparisons."""
import json,os,re,runpy,sys
from pathlib import Path
from collections import defaultdict,Counter
H=Path(__file__).parent
C=runpy.run_path(str(H/'classify.py')); C["load"].__globals__["OFF"]=set()
A=json.loads((H/'archived-r29.json').read_text())
assert A["exactSha"]=="7a3010d99b5664b687362ca7a8723480f7f3b820" and A["artifact"]==17361194549
A=A["cases"]
P="5e62d7b3daf299836c3140e0040eff2e1e09ad19"; SHA=os.environ["GITHUB_SHA"];D=9600;Q=1200
RNG={"f0-0":16,"f0-1":73,"f0-4":73,"f0-5":191,"f0-16":3423217091,"f0-17":1195073049}
MIXED={"f0-4","f0-5","f0-17"}
FIELD={
    "m300-g1":"grassland","m300-w1":"wetland","m450-g2":"grassland","m450-w2":"wetland",
}
CASES=[*RNG,*FIELD]
LATE=((15,21),(22,28),(29,35))
def proof(base,k,arm):
    d=base/(( "grass-full-fate-" if arm=="stock" else "grass-draining-cap-")+k)
    m=(d/"meta.txt").read_text().splitlines()
    assert len(m)==7 and m[:3]==[SHA,P,k] and re.fullmatch(r"[0-9a-f]{64}  crate/Cargo.lock",m[3])
    assert (d/"arm.txt").read_text().strip()==arm
    for filename in ("micro.log","first-micro.log","rain-micro.log","on.log"):
        assert re.search(r"^test result: ok. 1 passed; 0 failed;",(d/filename).read_text(),re.M),(k,arm,filename)
    read=lambda key,n:C['items'](d/"on.log",key,n)
    micros=C["items"](d/"rain-micro.log","GSC_MICRO_RAIN",2)
    assert len({x["rng"] for x in micros})==2
    for x in micros:
        assert x["opened_native"] and x["stock_cap"]=="Plant" and x["kept_cap"]=="Water"
        assert x["root_material"]=="Soil" and x["root"]==x["src"]+1
        assert x["initial"][0]>0 and x["initial"][1]>0 and x["initial"][2]>=12
    st,=read("GRF_START",1); opening,=read("GSS_OPEN",1)
    wet=k in FIELD;days=35 if wet else 37
    start=10*D if k in ("f0-5","f0-17") else 0;end=start+days*D
    assert (st["label"],st["mode"],st["start"],st["days"],st["end"])==(k,"on",start,days,end)
    setup=C["items"](d/"setup.log","GRF_MAP_SETUP",1)[0] if wet else None
    if wet:
        assert (setup["size"],setup["habitat"],setup["water"],setup["mineral"],setup["seeds"])==(
            int(k[1:4]),FIELD[k],st["water"],st["mineral"],st["initial_seeds"])
        assert setup["seed"]==f"grass-draining-cap-stock-1150-{k[1:4]}-{k[5:]}"
    assert opening==dict(plants=0 if wet else 100,mites=10 if k in MIXED else 0,rng=[
        setup["rngSeed"] if wet else RNG[k],0x734f6b89,0])
    ledger=read("GRF_LEDGER",days+1);web=read("GSS_WEB",days+1)
    assert [(r["day"],r["tick"],r["water"],r["mineral"]) for r in ledger]==[
        (day,start+day*D,st["water"],st["mineral"]) for day in range(days+1)]
    assert [(r["arm"],r["tick"],r["day"]) for r in web]==[(arm,start+i*D,i) for i in range(days+1)]
    rain=read("GSC_RAIN",days+1)
    assert [r[0] for r in rain]==list(range(days+1)) and all(type(r[1]) is int and r[1]>=0 for r in rain)
    daily=read("GRF_DAY",days+int(wet))
    assert [r["day"] for r in daily]==list(range(0 if wet else 1,days+1))
    cnt,=read("GRF_FATE_COUNT",1);rows=read("GRF_FATE",cnt)
    nd,=read("GFR_FIRST_COUNT",1);first=read("GFR_FIRST",nd)
    counts,=read("GRF_EXPECTED",1)
    state=(d/"on.state").read_text().split()
    assert len(state)==2 and state[1]=="-" and re.fullmatch(r"[0-9a-f]{64}",state[0])
    assert counts==[sum(r["generation"]==z for r in rows) for z in (1,2)]
    assert len({r["seed"] for r in rows})==len(rows)
    if not wet:assert counts[0]==daily[-1]["F0_seeds"] and not first
    else:assert counts[0]==0
    ch={r["child"]["owner"]:r for r in rows if r["child"]}
    assert len(ch)==sum(bool(r["child"]) for r in rows)
    if wet:
        assert len(first)==len(ch) and {j["id"] for j in first}==set(ch)
        assert all(x["seed"]==ch[x["id"]]["seed"] and x["mother"]==ch[x["id"]]["mother"] for x in first)
    for r in rows:
        assert r["mother"]<r["seed"] and start<=r["emitted"]<=r["last"]==end
        c=r["child"]; se=r["seed_end"]
        assert r["seed_alive_at_end"]==(se is None) and bool(c)==bool(se and se[1]=="Germinated")
        if not c:continue
        assert c["owner"]>r["seed"] and c["birth"]==se[0] and r["emitted"]<=c["birth"]<=end
        if c["end"]:assert c["birth"]<=c["end"][0]<=end
        z=c["samples"]; root=z["root_1d"]; age=z["age7_sample"]
        if root is not None:assert z["first_root"]+D<=root and z["root_samples"]>=9 and (root-start)%Q==0
        if age is not None:assert c["birth"]+7*D<=age<c["birth"]+7*D+Q and age<=end
        assert not z["age7_edible"] or z["age7_rooted"]
    n,=read("GSC_CAP_COUNT",1);caps=read("GSC_CAP",n)
    events_by=defaultdict(list); unique=set()
    for x in caps:
        assert start<=x["birth"]<=x["at"]<=end and x["at"]%8==0
        assert (x["at"],x["src"]) not in unique;unique.add((x["at"],x["src"]))
        assert x["h"]==(int(k[1:4]) if wet else 17) and 2<=x["src"]%x["h"]<=x["h"]-3
        assert abs(x["air_side"]-(x["src"]-1))==x["h"] and x["cap_temp"]>0 and x["bed_w"]>0
        w,n,e=x["before"];assert min(w,n)>0 and e>=12
        assert x["held"]==(arm=="cap") and x["spent"]==(arm=="stock")
        assert x["after"]==([w,n,e] if x["held"] else [w-1,n-1,e-min(36,e-5)])
        events_by[x["owner"]].append(x)
    primary={i:v for i,v in ch.items() if v["generation"]==(2 if wet else 1)}
    actual={i:rows for i,rows in events_by.items() if i in primary}
    assert all(x["seed"]==primary[i]["seed"] and x["birth"]==primary[i]["child"]["birth"]
               for i,records in actual.items() for x in records)
    mothers,=read("GSS_MOTHERS",1)
    assert len({r["id"] for r in mothers})==len(mothers) and (wet or len(mothers)==100)
    assert all(x["alive"]==(x["end"] is None) and start<=x["birth"]<=end and
               (x["end"] is None or x["birth"]<=x["end"][0]<=end) for x in mothers)
    if arm=="stock" and k in RNG and k in A:
        c=C["load"](base,k); ref=A[k]["stock"]
        assert (state[0],opening,st)==(ref["state"],ref["opening"],ref["start"]) and c["rows"]==rows
        for key,raw in {"fates":rows,"first":first,"ledger":ledger,"daily":daily,"web":web}.items():
            assert C["dg"](raw)==ref["hash"][key],(k,key,"stock archive mismatch")
    sw=lambda key,a,b:sum(x[key] for x in web if a<=x["day"]<=b)
    win=lambda key:[sw(key,a,b) for a,b in LATE]
    keep=lambda i:primary[i]["child"]["samples"]
    timers=list(map(float,(d/"native-time.log").read_text().split()));assert len(timers)==4 and min(timers[0],timers[3])>0
    return dict(case=k,state=state[0],params=m[3:],setup=setup,st=st,opening=opening,expected=counts,rain=sum(r[1] for r in rain),
        root1=sum(keep(i)["root_1d"] is not None for i in primary),
        root7=sum(keep(i)["age7_rooted"] is True for i in primary), edible7=sum(keep(i)["age7_edible"] is True for i in primary),
        affected=len(actual),events=sum(map(len,actual.values())),
        affected_root1=sum(keep(i)["root_1d"] is not None for i in actual),
        affected_root7=sum(keep(i)["age7_rooted"] is True for i in actual),
        affected_edible7=sum(keep(i)["age7_edible"] is True for i in actual),
        affected_pre_day1=sum(min(r["at"] for r in records)-primary[i]["child"]["birth"]<D for i,records in actual.items()),
        late_forage=win("family_edible_contact"),late_bites=win("mite_meals"), late_fungi=win("fungi_alive"),
        late_presence=[sum(a<=x["day"]<=b and x["mite_alive"]>0 for x in web) for a,b in LATE],
        meals=sw("mite_meals",1,days), mite_f1=web[-1]["mite_f1_day"], mite_ticks=web[-1]["mite_founder_ticks"],
        founder_plant_ticks=sum((m["end"][0] if m["end"] else end)-m["birth"] for m in mothers),
        mother_causes=dict(Counter(m["end"][1] if m["end"] else "Censored" for m in mothers)),
        cpu=timers[1]+timers[2],rss=timers[3],
        raw=dict(rows=rows,first=first,web=web,rain=rain,caps=caps,mothers=mothers,ledger=ledger,daily=daily,micros=micros))
def compare(root):
    worlds=[]
    def worse(a,b,k,p):return a-b>=k and (a-b)*100>p*a
    for k in CASES:
        a=proof(root,k,"stock");b=proof(root,k,"cap")
        for field in ("params","setup","st","opening"):assert a[field]==b[field],(k,field)
        assert a["raw"]["micros"]==b["raw"]["micros"]
        gg=int(k in FIELD);bad=[]
        for key,n,pct in [("root1",3,20),("root7",3,25),("edible7",3,25),("meals",25,25),("mite_f1",3,25),("mite_ticks",D,8)]:
            if worse(a[key],b[key],n,pct):bad.append(key)
        if worse(a["expected"][gg],b["expected"][gg],8,12):bad.append("true_direct_emissions")
        if not gg and worse(a["founder_plant_ticks"],b["founder_plant_ticks"],D*4,8):bad.append("original_grass_ticks")
        for key,n,pct in [("late_forage",12,22),("late_bites",16,25),("late_fungi",14,30)]:
            if sum(worse(s,t,n,pct) for s,t in zip(a[key],b[key]))>=2:bad.append(key)
        if k in MIXED and any(s-t>=100 and 2*(s-t)>=s and min(ps,pt)>=3 for s,t,ps,pt in
            zip(a["late_bites"],b["late_bites"],a["late_presence"],b["late_presence"])):
            bad.append("single_severe_late_mixed_bite_week")
        print(k,"seed",a["expected"],b["expected"],"physical rain",a["rain"],b["rain"],"scoped exposures",
              a["affected"],b["affected"],"at+1/+7 edible",(a["root1"],a["root7"],a["edible7"]),
              (b["root1"],b["root7"],b["edible7"]),"real food/meals",a["late_forage"],b["late_forage"],a["late_bites"],b["late_bites"],bad)
        worlds.append(dict(case=k,stock=a,cap=b,material=bad))
    # Independent first test: prevalence among traceable newly germinated
    # first daughter IDs, not the total of repeated hits on the same cell.
    habitat=[w for w in worlds if w["case"] in FIELD]
    contexts={e:[w for w in habitat if FIELD[w["case"]]==e] for e in ("grassland","wetland")}
    supported={
        e:sum(w["stock"]["affected_pre_day1"] for w in group)>=12 and all(w["stock"]["affected_pre_day1"]>=3 for w in group)
        for e,group in contexts.items()
    }
    observed={e:sum(w["stock"]["rain"] for w in rows) for e,rows in contexts.items()}
    durable=sum(w["cap"]["affected_edible7"] for w in habitat)
    repeat=sum(w["cap"]["edible7"]>w["stock"]["edible7"] and w["cap"]["affected_edible7"]>0 for w in habitat)
    risk_cpu=[w["case"] for w in worlds if w["cap"]["cpu"]>1.5*w["stock"]["cpu"] and
              w["cap"]["cpu"]-w["stock"]["cpu"]>3]
    risk_rss=[w["case"] for w in worlds if w["cap"]["rss"]>1.2*w["stock"]["rss"] and
              w["cap"]["rss"]-w["stock"]["rss"]>16384]
    originals={"f0-0","f0-1","f0-4","f0-5"}
    pass10=all(w["cap"]["expected"][0]>=1000 for w in worlds if w["case"] in originals)
    if any(w["material"] for w in worlds):label="VALID_DRAINING_CAP_ECOLOGICAL_REGRESSION"
    elif len(risk_cpu)>=3 or len(risk_rss)>=3:label="VALID_DRAINING_CAP_NATIVE_COST_REVIEW"
    elif not all(supported.values()):label="VALID_DRAINING_CAP_SPARSE_OR_UNREPLICATED"
    elif repeat<2 or durable<2 or not observed["wetland"]>observed["grassland"]:label="VALID_DRAINING_CAP_NO_INDEPENDENT_DURABLE_GAIN"
    else:label="VALID_DRAINING_CAP_SCOPE_REVIEW_ONLY"
    print("RECEIPT_CLASS="+label)
    return dict(label=label,supported=supported,field_rain=observed,durable=durable,repeat=repeat,
                numeric_founder_seed_only=pass10,ci_cost_screen=dict(cpu=risk_cpu,rss=risk_rss),worlds=worlds)
if __name__=="__main__":
    a,b=map(Path,sys.argv[1:]);r=compare(a);b.write_text(json.dumps(r,indent=2)+chr(10))
    sys.exit(0 if r["label"]=="VALID_DRAINING_CAP_SCOPE_REVIEW_ONLY" else 3)
