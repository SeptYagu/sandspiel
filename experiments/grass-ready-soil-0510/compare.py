from hashlib import sha256
from pathlib import Path
import json,re,sys,os
from collections import Counter

P="3b6d1a27ec3a80f4096c6b5bb34bbed1d6b4e42b"
D=9600
F0=["f0-0","f0-5","f0-100","f0-101"]
M=["m300-n8","m450-n8","m300-n13","m450-n13"]
CASES=F0+M
ARMS=("stock","side")
LOCKED=json.loads(Path(__file__).with_name("archived-meadow.json").read_text())
FROZEN=LOCKED["stock_lineage_locks"]
FRESH={
 "m300-n13":(300,"R53-300-spring-wetland-ready-soil-v1","wetland",0),
 "m450-n13":(450,"R53-450-autumn-grassland-ready-soil-v1","grassland",20),
}


def digest(o):return sha256(json.dumps(o,sort_keys=True,separators=(",",":")).encode()).hexdigest()

def marked(p,k,n):
    rows=[json.loads(x[len(k)+1:]) for x in p.read_text().splitlines() if x.startswith(k+" ")]
    assert len(rows)==n,(p,k,len(rows),n)
    return rows

def read_group(p, wanted):
    seen=set()
    for x in (p/"evidence.sha256").read_text().splitlines():
        h,k=x.split("  ",1)
        assert k in wanted and k not in seen and sha256((p/k).read_bytes()).hexdigest()==h
        seen.add(k)
    assert seen==wanted
    assert {r.name for r in p.iterdir()}==wanted|{"evidence.sha256"}

def arm(path,c,a,head,lock):
    dd=path/f"ready-soil-{c}-{a}"
    f=dd/"run.log"; first=FROZEN.get(c)
    is_f=c in F0
    read_group(dd,{"run.log","engine.state","meta.txt"}| (set() if is_f else {"setup.log"}))
    meta=(dd/"meta.txt").read_text().splitlines()
    assert meta[:5]==[head,P,c,a,lock],(c,a,meta)
    if not is_f:
        setup,=marked(dd/"setup.log","GRF_MAP_SETUP",1)
        if first:assert setup==first["setup"]
        else:
            assert tuple(setup[k] for k in ("size","seed","habitat","startDay"))==FRESH[c]
            assert setup["short"]=="n13" and setup["fresh"] and 0<=setup["rngSeed"]<2**32
            assert all(re.fullmatch("[0-9a-f]{64}",setup[k]) for k in ("cells","heat"))
    assert "test result: ok. 1 passed; 0 failed;" in f.read_text()
    assert marked(f,"SIDE_ARM",1)==[a]
    h,=marked(f,"GRF_START",1); starting_vector,=marked(f,"SIDE_INPUT",1)
    if first:assert h==first["start"] and digest(starting_vector)==first["input_digest"]
    if not is_f:
        assert (h["start"],h["water"],h["mineral"],h["initial_seeds"])==(setup["startDay"]*D,setup["water"],setup["mineral"],setup["seeds"])
    days=37 if is_f else 35
    assert h["days"]==days and h["end"]==h["start"]+days*D
    daily=marked(f,"GRF_DAY",days if is_f else days+1)
    states=marked(f,"SIDE_DAILY",days+1)
    mat=marked(f,"GRF_LEDGER",days+1)
    t0=h["start"]
    for j,(s,w) in enumerate(zip(states,mat)):
        assert (s["day"],s["tick"])==(j,t0+j*D)
        assert (w["day"],w["tick"],w["water"],w["mineral"])==(j,t0+j*D,h["water"],h["mineral"])
        assert 0<=s["crowded_seeds"]<=s["physical_seeds"]
        nt=s["meal_types"]
        assert len(nt)==6 and sum(nt)==s["bites"]
        if j:
            prv=states[j-1]
            assert all(r<=k for r,k in zip(prv["meal_types"],nt))
    fcnt,=marked(f,"GRF_FATE_COUNT",1)
    allf=marked(f,"GRF_FATE",fcnt)
    exp,=marked(f,"GRF_EXPECTED",1)
    assert len({r["seed"] for r in allf})==len(allf)
    assert exp==[sum(r["generation"]==d for r in allf) for d in (1,2)]
    keys={r["seed"]:r for r in allf if r["generation"]==(1 if is_f else 2)}
    sprouts={i:r["child"] for i,r in keys.items() if r["child"] is not None}
    assert len(set(r["owner"] for r in sprouts.values()))==len(sprouts)
    assert all(keys[i]["seed_end"]==[r["birth"],"Germinated"] for i,r in sprouts.items())
    state=(dd/"engine.state").read_text().splitlines()
    assert len(state)==1 and re.fullmatch("[0-9a-f]{64}  -",state[0])
    state=[state[0][:64]]
    if first and a=="stock":assert [digest(daily),digest(allf),state[0]]==first["replay"],(c,"exact stock world drift")
    if is_f:
        assert h["initial_seeds"]==0 and exp[0]==daily[-1]["F0_seeds"] and daily[-1]["live_founders"]==0
        f0life,=marked(f,"SIDE_F0_LIFE",1)
        assert len(f0life)==100
        founder_ticks=sum(m[0] for m in f0life)
    else:
        assert exp[0]==0 and exp[1]<=daily[-1]["true_new_family_seeds"]
        founder_ticks=None
    totals,=marked(f,"GRASS_SOIL_TOTAL",1)
    assert totals["on"]==(a=="side") and (totals["start"],totals["end"])==(t0,h["end"])
    events=marked(f,"GRASS_SOIL_CONVERSION",totals["count"])
    by={z["seed"]:z for z in events}
    assert len(by)==len(events)==len({z["child"] for z in events})
    assert a=="side" or not events
    wt,ht=(301,17) if is_f else (int(c[1:4]),)*2
    for hit in events:
        at=hit["at"]
        assert 0<=at<wt*ht and at%ht<ht-1
        assert hit["child"]>hit["seed"] and max(t0,hit["birth"])<=hit["germinated"]<h["end"]
        assert len(hit["bed_before"])==len(hit["bed_after"])==2
        assert all(v>0 and v-w in (0,1) for v,w in zip(hit["bed_before"],hit["bed_after"]))
        k=keys.get(hit["seed"])
        if k is not None:
            assert not hit["arrival"] and k["mother"]==hit["mother"] and k["emitted"]==hit["birth"]
            assert k["seed_end"]==[hit["germinated"],"Germinated"]
            assert k["child"] is not None and k["child"]["owner"]==hit["child"]
    selected=set(keys)&set(by)
    roots=[sprouts[i] for i in selected]
    def reaches(g,key):return g["samples"][key] is True
    exposed_green=sum(reaches(r,"age7_edible") for r in roots)
    kcrowd=[sum(states[j]["crowded_seeds"] for j in range(l+1,r+1)) for l,r in ((1,14),(21,35))]
    seedload=[sum(states[j]["physical_seeds"] for j in range(l+1,r+1)) for l,r in ((1,14),(21,35))]
    meal=[[y-x for x,y in zip(states[l]["meal_types"],states[r]["meal_types"])]for l,r in ((21,28),(28,35))]
    light=[sum(states[j]["real_tiles"] for j in range(l+1,r+1))for l,r in ((21,28),(28,35))]
    fungi=[sum(states[j]["fungi"]>0 for j in range(l+1,r+1))for l,r in ((21,28),(28,35))]
    mites,=marked(f,"SIDE_MITE_WEB",1)
    founders,=marked(f,"SIDE_MITE_F0",1)
    fungal,=marked(f,"SIDE_FUNGAL_WEB",1)
    assert 0<=mites["same_individual_alive_one_day"]<=mites["all_direct"]
    return dict(case=c,start=h,initial=digest(starting_vector),state=state[0],trajectory=[digest(daily),digest(allf)],actual=len(keys),founder_ticks=founder_ticks,
      sprouted=len(sprouts),root7=sum(reaches(g,"age7_rooted") for g in sprouts.values()),
      edible7=sum(reaches(g,"age7_edible") for g in sprouts.values()),
      late_forage=light,late_typed=meal,late_bites=[sum(z) for z in meal],fungal_days=fungi,
      late_empty_days=sum(states[j]["real_tiles"]==0 for j in range(22,36)),
      terminal_fungi=states[days]["fungi"],used_mites=mites,mite_founders=founders,
      fungal_births=fungal["true_own_offspring"],
      opening=setup if not is_f else None,crowd=kcrowd,seedload=seedload,
      acceleration=dict(totals,cohort=len(selected),mothers=len({keys[i]["mother"] for i in selected}),
                 root7=sum(reaches(r,"age7_rooted") for r in roots),green7=exposed_green,
                 rows_with_actual_soil_water_debit=sum(e["bed_before"][1]>e["bed_after"][1] for e in events),
                 rows_with_actual_soil_mineral_debit=sum(e["bed_before"][0]>e["bed_after"][0] for e in events)))


def harms(s,a):
    out=[]
    def floor(metric,old,new,minimum,pct):
        if old>=minimum and new*100<old*pct:
            out.append(metric)
    def drop(metric,old,new,minimum,count):
        if old>=minimum and old-new>=count:out.append(metric)
    floor("true_seeds",s["actual"],a["actual"],20,95)
    drop("root7",s["root7"],a["root7"],5,4)
    drop("edible7",s["edible7"],a["edible7"],3,3)
    floor("late_forage",sum(s["late_forage"]),sum(a["late_forage"]),12,90)
    floor("real_late_mite_bites",sum(s["late_bites"]),sum(a["late_bites"]),30,85)
    for j in range(2):
        floor(f"week{j+4}_forage",s["late_forage"][j],a["late_forage"][j],12,75)
        floor(f"week{j+4}_mite_bites",s["late_bites"][j],a["late_bites"][j],20,67)
        for i,role in enumerate(("grass", "seed", "fungus")):
            floor(f"week{j+4}_{role}_bites",s["late_typed"][j][i],a["late_typed"][j][i],20,72)
        if s["fungal_days"][j]>=4 and a["fungal_days"][j]==0:out.append("fungal_week_disappearance")
    if a["late_empty_days"]>=s["late_empty_days"]+2 and sum(a["late_forage"])<sum(s["late_forage"]):
        out.append("extra_late_forageless_days")
    if s["founder_ticks"] is not None:
        floor("normal_grass_founder_life",s["founder_ticks"],a["founder_ticks"],1,95)
    q,r=s["mite_founders"],a["mite_founders"]
    assert q["founders"]==r["founders"]
    floor("placed_mite_founder_life",q["ticks"],r["ticks"],D,95)
    floor("placed_mite_direct_children",q["children"],r["children"],5,85)
    floor("one_day_mite_offspring",s["used_mites"]["same_individual_alive_one_day"],a["used_mites"]["same_individual_alive_one_day"],12,75)
    floor("terminal_fungi",s["terminal_fungi"],a["terminal_fungi"],5,50)
    floor("actual_fungal_offspring",s["fungal_births"],a["fungal_births"],5,50)
    return out

def main():
    raw,out=map(Path,sys.argv[1:]);head=os.environ["GITHUB_SHA"]
    assert re.fullmatch("[0-9a-f]{40}",head)
    assert {x.name for x in raw.iterdir()}=={"ready-soil-native-guard"}|{f"ready-soil-{c}-{a}" for c in CASES for a in ARMS}
    g=raw/"ready-soil-native-guard";read_group(g,{"micro.log","meta.txt","setup.log"})
    m=(g/"meta.txt").read_text().splitlines();assert m[:2]==[head,P] and re.fullmatch("[0-9a-f]{64}  crate/Cargo.lock",m[2])
    assert "test result: ok. 1 passed; 0 failed;" in (g/"micro.log").read_text()
    assert marked(g/"micro.log","GRASS_SOIL_GUARD",1)==[dict(positive=1,negatives=9,native_original_draw_rejected=True,
        rng_parity=True,soil_paid_individual=True,original_rules_elsewhere=True)]
    rows=[]
    for c in CASES:
        s,a=(arm(raw,c,x,head,m[2]) for x in ARMS)
        assert s["start"]==a["start"] and s["initial"]==a["initial"] and s["opening"]==a["opening"]
        if not a["acceleration"]["count"]:
            assert {k:v for k,v in s.items() if k!="acceleration"}=={k:v for k,v in a.items() if k!="acceleration"},(c,"treatment diverged without actual conversion")
        defects=harms(s,a)
        rows.append(dict(case=c,stock=s,candidate=a,harms=defects))
        print(c,"actual seeds",s["actual"],"->",a["actual"],"root7/edible7",s["root7"],"->",a["root7"],
          s["edible7"],"->",a["edible7"],"late foliage",s["late_forage"],"->",a["late_forage"],
          "late bites",s["late_bites"],"->",a["late_bites"],"accelerated conversions / true birth cohort / matched +7 edible",
          a["acceleration"]["count"],a["acceleration"]["cohort"],a["acceleration"]["green7"],defects)
    by={r["case"]:r for r in rows}
    fresh=[by[c] for c in ("f0-100","f0-101","m300-n13","m450-n13")]
    fresh_maps=fresh[2:];fresh_f0=fresh[:2]
    exposed=(all(r["candidate"]["acceleration"]["cohort"]>=8 and r["candidate"]["acceleration"]["mothers"]>=4
                 for r in fresh_f0) and all(r["candidate"]["acceleration"]["cohort"]>=8 and
                 r["candidate"]["acceleration"]["green7"]>=1 for r in fresh_maps))
    map_gain=all(r["candidate"]["root7"]>=r["stock"]["root7"] and r["candidate"]["edible7"]>=r["stock"]["edible7"] and
        r["candidate"]["actual"]>=r["stock"]["actual"] and
        sum(r["candidate"]["late_forage"])>=sum(r["stock"]["late_forage"]) for r in fresh_maps) and (
        sum(r["candidate"]["edible7"]-r["stock"]["edible7"] for r in fresh_maps)>=2)
    f0_gain=all(r["candidate"]["actual"]>=r["stock"]["actual"] and
        r["candidate"]["root7"]>=r["stock"]["root7"] and r["candidate"]["edible7"]>=r["stock"]["edible7"] for r in fresh_f0) and any(
        r["candidate"]["actual"]*100>=r["stock"]["actual"]*105 or
        r["candidate"]["edible7"]>=r["stock"]["edible7"]+2 for r in fresh_f0)
    ten=all(r["candidate"]["actual"]>=1000 for r in rows if r["case"] in F0)
    label=("VALID_GRASS_SOIL_MATERIAL_REGRESSION" if any(r["harms"] for r in rows) else
           "VALID_GRASS_SOIL_INSUFFICIENT_DURABLE_EXPOSURE" if not exposed else
           "VALID_GRASS_SOIL_NO_SAFE_REPEATABLE_BENEFIT" if not (map_gain and f0_gain) else
           "VALID_GRASS_SOIL_INCREMENT_REVIEW")
    data=dict(head=head,label=label,pairs=rows,gate=dict(exposed=exposed,map_gain=map_gain,f0_gain=f0_gain,grass_repro_10=ten))
    print("RECEIPT_CLASS="+label)
    out.write_text(json.dumps(data,sort_keys=True,indent=2)+"\n")
    return 0 if label=="VALID_GRASS_SOIL_INCREMENT_REVIEW" else 3

if __name__=="__main__":sys.exit(main())
