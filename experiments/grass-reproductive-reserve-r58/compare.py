from hashlib import sha256
from pathlib import Path
import json,re,sys,os

P="30be792a37a0270ab733377e0355cc38b12d1383"
D=9600
F0=["f0-0","f0-5","f0-114","f0-115"]
M=["m300-n8","m450-n8","m300-n18","m450-n18"]
CASES=F0+M
ARMS=("stock","side")
LOCKED=json.loads(Path(__file__).with_name("archived-meadow.json").read_text())
FROZEN=LOCKED["stock_lineage_locks"]
FRESH={
 "m300-n18":(300,"R58-300-spring-grassland-reserve-v1","grassland",0),
 "m450-n18":(450,"R58-450-autumn-wetland-reserve-v1","wetland",20),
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
    dd=path/f"reproductive-reserve-{c}-{a}"
    f=dd/"run.log"; first=FROZEN.get(c)
    is_f=c in F0
    read_group(dd,{"run.log","engine.state","prefix.state","meta.txt"}| (set() if is_f else {"setup.log"}))
    meta=(dd/"meta.txt").read_text().splitlines()
    assert meta[:5]==[head,P,c,a,lock],(c,a,meta)
    if not is_f:
        setup,=marked(dd/"setup.log","GRF_MAP_SETUP",1)
        if first:assert setup==first["setup"]
        else:
            assert tuple(setup[k] for k in ("size","seed","habitat","startDay"))==FRESH[c]
            assert setup["short"]=="n18" and setup["fresh"] and 0<=setup["rngSeed"]<2**32
            assert all(re.fullmatch("[0-9a-f]{64}",setup[k]) for k in ("cells","heat"))
    assert "test result: ok. 1 passed; 0 failed;" in f.read_text()
    assert marked(f,"SIDE_ARM",1)==[a]
    h,=marked(f,"GRF_START",1); starting_vector,=marked(f,"SIDE_INPUT",1)
    old_days=37 if is_f else 35
    assert h["label"]==c and h["mode"]=="on"
    if is_f:
        pair={"f0-0":(0,16,0,False),"f0-5":(5,191,10,True),
              "f0-114":(114,1621072718,0,False),"f0-115":(115,2005556842,20,True)}[c]
        assert marked(f,"RESERVE_FIXED",1)==[list(pair)] and h["start"]==pair[2]*D
        assert starting_vector[-2:]==[h["water"],h["mineral"]]
    if first:
        assert {**h,"days":old_days,"end":h["start"]+old_days*D}==first["start"]
        assert digest(starting_vector)==first["input_digest"]
    if not is_f:
        assert (h["start"],h["water"],h["mineral"],h["initial_seeds"])==(setup["startDay"]*D,setup["water"],setup["mineral"],setup["seeds"])
    days=46 if is_f else 49
    assert h["days"]==days and h["end"]==h["start"]+days*D
    daily=marked(f,"GRF_DAY",days if is_f else days+1)
    states=marked(f,"SIDE_DAILY",days+1)
    mat=marked(f,"GRF_LEDGER",days+1)
    t0=h["start"]
    for j,(s,w) in enumerate(zip(states,mat)):
        assert (s["day"],s["tick"])==(j,t0+j*D)
        assert (w["day"],w["tick"],w["water"],w["mineral"])==(j,t0+j*D,h["water"],h["mineral"])
        assert 0<=s["crowded_seeds"]<=s["physical_seeds"]
        wet=s["water_phases"];rx=s["weather_paid"]
        assert len(wet)==8 and all(isinstance(x,int) and x>=0 for x in wet) and sum(wet)==h["water"]
        assert len(rx)==2 and all(isinstance(x,int) and x>=0 for x in rx)
        if j:assert all(k<=l for k,l in zip(states[j-1]["weather_paid"],rx))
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
    prefix_state=(dd/"prefix.state").read_text().splitlines()
    assert len(prefix_state)==1 and re.fullmatch("[0-9a-f]{64}  -",prefix_state[0])
    old_fate,=marked(f,"GRF_OLD_HORIZON_FATES",1)
    if first and a=="stock":
        assert [digest(daily[:old_days+int(not is_f)]),digest(old_fate),prefix_state[0][:64]]==first["replay"],(c,"exact former stock horizon drift")
    founder_endpoints=None
    if is_f:
        assert h["initial_seeds"]==0 and exp[0]==daily[-1]["F0_seeds"] and daily[-1]["live_founders"]==daily[old_days-1]["live_founders"]==0
        f0life,=marked(f,"SIDE_F0_LIFE",1)
        assert len(f0life)==100
        founder_endpoints=f0life
        founder_ticks=sum(m[0] for m in f0life)
    else:
        assert exp[0]==0 and exp[1]<=daily[-1]["true_new_family_seeds"]
        founder_ticks=None
    audit,=marked(f,"REPRO_RESERVE_BIRTH_AUDIT",1)
    assert audit["start"]==t0 and audit["physical"]==sum(audit["sum"]) and len(audit["sum"])==2 and audit["physical"]>=len(keys)
    totals,=marked(f,"REPRO_RESERVE_TOTAL",1)
    assert totals["on"]==(a=="side") and (totals["start"],totals["end"])==(t0,h["end"])
    events=marked(f,"REPRO_RESERVE_BRANCH",totals["count"])
    later=marked(f,"REPRO_RESERVE_ORDINARY",totals["ordinary"])
    earliest={}
    true_same={}
    wt,ht=(301,17) if is_f else (int(c[1:4]),)*2
    prev=t0
    for ev in events:
        i,j,mom,upper=map(ev.get,("i","j","owner","crown"))
        assert all(isinstance(x,int) and x>=0 for x in (i,j,mom,upper))
        assert 0<i<wt*ht and 0<j<wt*ht and 0<i%ht<ht-1 and i%ht==j%ht
        assert abs(i//ht-j//ht)==1 and ev["stamp"]>0
        assert prev<=ev["tick"]<=h["end"];prev=ev["tick"]
        earliest.setdefault(mom,ev["tick"])
        if mom==upper:true_same.setdefault(mom,ev["tick"])
        e,w,n=ev["before"]
        assert 65<=e<=100 and 0<=w<=15 and n==1 and ev["deferred"]==(a=="side")
        if a=="side":
            assert ev["after"]==[e,w,1] and ev["chosen_leaf"][0]==0
        else:
            wet=int(w>0)
            assert ev["after"]==[e-30,w-wet,0] and ev["chosen_leaf"]==[11,30,wet]
    assert totals["untracked"]==0 and totals["unique"]==len(earliest)
    assert totals["same_crown"]==sum(ev["owner"]==ev["crown"] for ev in events)
    assert totals["first"]==(events[0]["tick"] if events else None)
    assert len({r["seed"] for r in later})==len(later)
    for r in later:
        assert earliest[r["mother"]]<r["tick"]<=h["end"] and r["mother"]<r["seed"]
    joined={r["seed"]:r for r in later if r["seed"] in keys and
            r["mother"] in true_same and r["tick"]>true_same[r["mother"]]}
    for k,r in joined.items():
        assert r["mother"]==keys[k]["mother"] and r["tick"]==keys[k]["emitted"]
    selected=set(joined)
    roots=[sprouts[i] for i in selected if i in sprouts]
    def reaches(g,key):return g["samples"][key] is True
    exposed_green=sum(reaches(r,"age7_edible") for r in roots)
    kcrowd=[sum(states[j]["crowded_seeds"] for j in range(l+1,r+1)) for l,r in ((1,14),(21,35))]
    seedload=[sum(states[j]["physical_seeds"] for j in range(l+1,r+1)) for l,r in ((1,14),(21,35))]
    windows=((21,28),(28,35),(35,42),(42,days))
    early=((0,7),(7,14),(14,21))
    early_food=[sum(states[j]["real_tiles"] for j in range(l+1,r+1)) for l,r in early]
    early_meals=[[y-x for x,y in zip(states[l]["meal_types"],states[r]["meal_types"])] for l,r in early]
    meal=[[y-x for x,y in zip(states[l]["meal_types"],states[r]["meal_types"])]for l,r in windows]
    light=[sum(states[j]["real_tiles"] for j in range(l+1,r+1))for l,r in windows]
    fungi=[sum(states[j]["fungi"]>0 for j in range(l+1,r+1))for l,r in windows]
    litter=[sum(states[j]["decomposable_litter"] for j in range(l+1,r+1)) for l,r in windows]
    rain=[[z-u for u,z in zip(states[l]["weather_paid"],states[r]["weather_paid"])]for l,r in windows]
    shallow=[sum(states[j]["water_phases"][4]for j in range(l+1,r+1))for l,r in windows]
    air=[max(states[j]["water_phases"][2]+states[j]["water_phases"][3]for j in range(l,r+1))for l,r in windows]
    mites,=marked(f,"SIDE_MITE_WEB",1)
    founders,=marked(f,"SIDE_MITE_F0",1)
    fungal,=marked(f,"SIDE_FUNGAL_WEB",1)
    assert 0<=mites["same_individual_alive_one_day"]<=mites["all_direct"]
    return dict(case=c,start=h,initial=digest(starting_vector),state=state[0],trajectory=[digest(daily),digest(allf)],actual=len(keys),founder_ticks=founder_ticks,
      sprouted=len(sprouts),root7=sum(reaches(g,"age7_rooted") for g in sprouts.values()),
      edible7=sum(reaches(g,"age7_edible") for g in sprouts.values()),
      early_forage=early_food,early_typed=early_meals,early_bites=[sum(z) for z in early_meals],
      late_forage=light,late_typed=meal,late_bites=[sum(z) for z in meal],fungal_days=fungi,
      late_empty_days=sum(states[j]["real_tiles"]==0 for j in range(22,days+1)),late_litter=litter,
      founder_endpoints=founder_endpoints,day_states=states,prefix_state=prefix_state[0][:64],
      terminal_fungi=states[days]["fungi"],used_mites=mites,mite_founders=founders,
      fungal_births=fungal["true_own_offspring"],
      opening=setup if not is_f else None,crowd=kcrowd,seedload=seedload,seed_history=audit,
      wet_weather=rain,actual_shallow=shallow,peak_air=air,
      establishment=dict(totals,cohort=len(selected),mothers=len({keys[i]["mother"] for i in selected}),
                 root7=sum(reaches(r,"age7_rooted") for r in roots),green7=exposed_green,
                 germinated=len(roots),first_branch=events[0] if events else None,
                 mature_total=len(later),true_same_mothers=len(true_same),
                 uncensored_cohort_at_seven=sum(keys[i]["child"] is not None and keys[i]["child"]["samples"]["age7_sample"] is not None for i in selected)))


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
    floor("original_late_forage_window",sum(s["late_forage"][:2]),sum(a["late_forage"][:2]),12,90)
    floor("original_late_bite_window",sum(s["late_bites"][:2]),sum(a["late_bites"][:2]),30,85)
    floor("early_forage",sum(s["early_forage"]),sum(a["early_forage"]),20,90)
    floor("real_early_mite_bites",sum(s["early_bites"]),sum(a["early_bites"]),30,85)
    for j in range(3):
        floor(f"week{j+1}_forage",s["early_forage"][j],a["early_forage"][j],12,75)
        floor(f"week{j+1}_mite_bites",s["early_bites"][j],a["early_bites"][j],20,67)
        for i,role in enumerate(("grass","seed","fungus")):
            floor(f"week{j+1}_{role}_bites",s["early_typed"][j][i],a["early_typed"][j][i],20,72)
    for j in range(len(s["late_forage"])):
        floor(f"week{j+4}_forage",s["late_forage"][j],a["late_forage"][j],12,75)
        floor(f"week{j+4}_mite_bites",s["late_bites"][j],a["late_bites"][j],20,67)
        for i,role in enumerate(("grass", "seed", "fungus")):
            floor(f"week{j+4}_{role}_bites",s["late_typed"][j][i],a["late_typed"][j][i],20,72)
        if s["fungal_days"][j]>=4 and a["fungal_days"][j]==0:out.append("fungal_week_disappearance")
        for index,precip in enumerate(("liquid_rain","snow")):
            x,y=s["wet_weather"][j][index],a["wet_weather"][j][index]
            floor(f"week{j+4}_{precip}",x,y,30,67)
            if y-x>=30 and y>max(2*x,60):out.append(f"week{j+4}_excess_{precip}")
        floor(f"week{j+4}_shallow_soil_water",s["actual_shallow"][j],a["actual_shallow"][j],50,85)
        raw_air,new_air=s["peak_air"][j],a["peak_air"][j]
        if new_air-raw_air>=35 and new_air>max(raw_air*2,60):
            out.append(f"week{j+4}_air_water_buildup")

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
    assert {x.name for x in raw.iterdir()}=={"reproductive-reserve-native-guard"}|{f"reproductive-reserve-{c}-{a}" for c in CASES for a in ARMS}
    g=raw/"reproductive-reserve-native-guard";read_group(g,{"micro.log","meta.txt","setup.log"})
    m=(g/"meta.txt").read_text().splitlines();assert m[:2]==[head,P] and re.fullmatch("[0-9a-f]{64}  crate/Cargo.lock",m[2])
    assert "test result: ok. 1 passed; 0 failed;" in (g/"micro.log").read_text()
    assert marked(g/"micro.log","REPRO_RESERVE_GUARD",1)==[dict(positive=1,negative=11,
        same_stamp_distinct_owner_detected=True,stock_actual_leaf_and_retained_present_n=True,
        same_pre_cost_site_and_rng=True,real_later_ordinary_seed_parentage=True,no_first_step_birth=True,
        root_crown_and_clock_unchanged=True,water_mineral_closed=True,fixture_time_jump_no_ecology_claim=True)]
    rows=[]
    for c in CASES:
        s,a=(arm(raw,c,x,head,m[2]) for x in ARMS)
        assert s["start"]==a["start"] and s["initial"]==a["initial"] and s["opening"]==a["opening"]
        first=a["establishment"]["first"]
        assert s["establishment"]["first"]==first,(c,"first real branch opportunity diverged")
        if first is not None:
            core=lambda r:{k:v for k,v in r["establishment"]["first_branch"].items()
                if k not in ("after","chosen_leaf","deferred")}
            assert core(s)==core(a),(c,"different physical first branch or starting payment")
        if first is None:
            assert {k:v for k,v in s.items() if k!="establishment"}=={k:v for k,v in a.items() if k!="establishment"},(c,"unexplained no-opportunity divergence")
        else:
            # Changes downstream of the first real different allocation may change later world history.
            assert all(x==y for x,y in zip(s["day_states"],a["day_states"]) if x["tick"]<first)
        defects=harms(s,a)
        rows.append(dict(case=c,stock=s,candidate=a,harms=defects))
        print(c,"actual seeds",s["actual"],"->",a["actual"],"root7/edible7",s["root7"],"->",a["root7"],
          s["edible7"],"->",a["edible7"],"late foliage",s["late_forage"],"->",a["late_forage"],
          "early leaf/meal",s["early_forage"],"->",a["early_forage"],s["early_bites"],"->",a["early_bites"],
          "late bites",s["late_bites"],"->",a["late_bites"],"real deferrals / true later ordinary offspring / actual +7 edible",
          a["establishment"]["count"],a["establishment"]["cohort"],a["establishment"]["green7"],"real rain and snow",s["wet_weather"],a["wet_weather"],defects)
    by={r["case"]:r for r in rows}
    fresh=[by[c] for c in ("f0-114","f0-115","m300-n18","m450-n18")]
    fresh_maps=fresh[2:];fresh_f0=fresh[:2]
    own=all(not q["establishment"]["count"] or
        q["establishment"]["same_crown"]*100>=q["establishment"]["count"]*95
        for row in rows for q in (row["stock"],row["candidate"]))
    exposed=(all(r["candidate"]["establishment"]["true_same_mothers"]>=12 for r in fresh_f0) and
             all(r["candidate"]["establishment"]["true_same_mothers"]>=8 for r in fresh_maps) and
             all(r["candidate"]["establishment"]["cohort"]>=1 for r in fresh) and
             any(r["candidate"]["establishment"]["green7"]>=1 for r in fresh_f0) and
             any(r["candidate"]["establishment"]["green7"]>=1 for r in fresh_maps))
    map_gain=all(r["candidate"]["root7"]>=r["stock"]["root7"] and r["candidate"]["edible7"]>=r["stock"]["edible7"] and
        r["candidate"]["actual"]>=r["stock"]["actual"] and
        sum(r["candidate"]["late_forage"])>=sum(r["stock"]["late_forage"]) for r in fresh_maps) and (
        sum(r["candidate"]["edible7"]-r["stock"]["edible7"] for r in fresh_maps)>=2)
    f0_gain=all(r["candidate"]["actual"]>=r["stock"]["actual"] and
        r["candidate"]["root7"]>=r["stock"]["root7"] and r["candidate"]["edible7"]>=r["stock"]["edible7"] for r in fresh_f0) and any(
        r["candidate"]["actual"]*100>=r["stock"]["actual"]*105 or
        r["candidate"]["edible7"]>=r["stock"]["edible7"]+2 for r in fresh_f0)
    ten=all(r["candidate"]["actual"]>=1000 for r in rows if r["case"] in F0)
    label=("VALID_GRASS_REPRO_RESERVE_MATERIAL_REGRESSION" if any(r["harms"] for r in rows) else
           "VALID_GRASS_REPRO_RESERVE_INSUFFICIENT_OWNERSHIP" if not own else
           "VALID_GRASS_REPRO_RESERVE_INSUFFICIENT_DURABLE_EXPOSURE" if not exposed else
           "VALID_GRASS_REPRO_RESERVE_NO_SAFE_REPEATABLE_BENEFIT" if not (map_gain and f0_gain) else
           "VALID_GRASS_REPRO_RESERVE_INCREMENT_REVIEW")
    data=dict(head=head,label=label,pairs=rows,gate=dict(exposed=exposed,own=own,map_gain=map_gain,f0_gain=f0_gain,grass_repro_10=ten))
    print("RECEIPT_CLASS="+label)
    out.write_text(json.dumps(data,sort_keys=True,indent=2)+"\n")
    return 0 if label=="VALID_GRASS_REPRO_RESERVE_INCREMENT_REVIEW" else 3

if __name__=="__main__":sys.exit(main())
