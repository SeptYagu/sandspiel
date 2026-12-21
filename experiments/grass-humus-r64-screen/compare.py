from hashlib import sha256
from pathlib import Path
import json,re,sys,os

P="a3104a287d2fbb19a3cfc22de6814cbf7bfdd4a0"
D=9600
F0=["f0-0","f0-120","f0-231","f0-232"]
M=["m300-n20","m450-n20","m300-n64","m450-n64"]
CASES=F0+M
ARMS=("stock","side")
LOCKED=json.loads(Path(__file__).with_name("archived.json").read_text())
FROZEN=LOCKED["stock_lineage_locks"]
FRESH=LOCKED["fresh"]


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
    dd=path/f"humus-{c}-{a}"
    f=dd/"run.log"; first=FROZEN.get(c)
    is_f=c in F0
    read_group(dd,{"run.log","engine.state","prefix.state","meta.txt"}| (set() if is_f else {"setup.log"}))
    meta=(dd/"meta.txt").read_text().splitlines()
    assert meta[:5]==[head,P,c,a,lock],(c,a,meta)
    if not is_f:
        setup,=marked(dd/"setup.log","GRF_MAP_SETUP",1)
        if first:assert setup==first["setup"]
        else:
            assert tuple(setup[k] for k in ("size","seed","habitat","startDay"))==tuple(FRESH[c])
            assert setup["short"]==c[5:] and setup["fresh"] and 0<=setup["rngSeed"]<2**32
            assert all(re.fullmatch("[0-9a-f]{64}",setup[k]) for k in ("cells","heat"))
    assert "test result: ok. 1 passed; 0 failed;" in f.read_text()
    assert marked(f,"SIDE_ARM",1)==[a]
    h,=marked(f,"GRF_START",1); starting_vector,=marked(f,"SIDE_INPUT",1)
    old_days=37 if is_f else 35
    assert h["label"]==c and h["mode"]=="on"
    if is_f:
        pair={"f0-0":(0,16,0,False),"f0-120":(120,2615305587,20,True),"f0-231":(231,1956295781,10,True),"f0-232":(232,682944617,30,False)}[c]
        assert marked(f,"ENERGY_FIXED",1)==[list(pair)] and h["start"]==pair[2]*D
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
    audit,=marked(f,"BRANCH_ENERGY_BIRTH_AUDIT",1)
    assert audit["start"]==t0 and audit["physical"]==sum(audit["sum"]) and len(audit["sum"])==2 and audit["physical"]>=len(keys)
    totals,=marked(f,"R64_FIELD_TOTAL",1)
    assert totals["on"]==(a=="side") and (totals["start"],totals["end"])==(t0,h["end"])
    events=marked(f,"R64_FORMED",totals["formations"])
    wt,ht=(301,17) if is_f else (int(c[1:4]),)*2
    prev=t0
    first_by_parent={}
    assert totals["extra_steps"]>=len(events)
    if a=="stock":assert not events and totals["extra_steps"]==0
    for ev in events:
        t,identity,root,site=[ev[k] for k in ("tick","id","root","site")]
        assert t0<=prev<=t<=h["end"] and 0<=root<site<wt*ht and site-root==1 and root//ht==site//ht and identity>=0
        assert ev["progress"] in (93,94) and 0<=ev["formed_w"]<=6 and 1<=ev["formed_n"]<=15
        assert 0<=ev["water_to_root"]<=1 and 0<=ev["mineral_to_root"]<=1
        prev=t
        if ev["mineral_to_root"]:first_by_parent.setdefault(identity,t)
    assert all(totals[k]==sum(x[k0] for x in events) for k,k0 in [
        ("water_to_same_root","water_to_root"),("mineral_to_same_root","mineral_to_root")])
    assert totals["roots_paid_n"]==sorted(first_by_parent)
    ep=totals["first"]
    assert ep is None or (len(ep)==3 and t0<=ep[0]<=h["end"] and 0<=ep[1]<wt*ht and ep[2]>=0)
    if ep is None:assert not events and not totals["extra_steps"]
    if events:assert ep[0]<=events[0]["tick"]
    later=[q for q in keys.values() if q["mother"] in first_by_parent and q["emitted"]>first_by_parent[q["mother"]]]
    kept=sorted({q["mother"] for q in later})
    selected={q["seed"] for q in later}
    after=[sprouts[i] for i in selected if i in sprouts]
    def reaches(g,key):return g["samples"][key] is True
    exposed_green=sum(reaches(r,"age7_edible") for r in after)
    focal={q["mother"] for q in keys.values()}&set(first_by_parent)
    original=set(totals["paid_original_founders"])
    assert original<=set(first_by_parent) and len(original)<=(100 if is_f else 0)
    if is_f:focal|=original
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
      establishment=dict(totals=totals,logged=len(events),first=ep,focal_records=len(focal),
          renewed_mothers=len(kept),later_seed_ids=sorted(selected),later_edible7=exposed_green,
          mined_same_coordinate=totals["mineral_to_same_root"],root_water_from_new_soil=totals["water_to_same_root"],
          donor_sites=len({ev["site"] for ev in events}),distinct_owner_ids=sorted(first_by_parent)))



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
    for j,(before,after) in enumerate(zip(s["late_litter"],a["late_litter"])):
        if before>=40 and after*100<75*before and a["fungal_days"][j]<s["fungal_days"][j]:
            out.append(f"week{j+4}_both_litter_and_fungal_presence_loss")
    return out

def main():
    raw,out=map(Path,sys.argv[1:]);head=os.environ["GITHUB_SHA"]
    assert re.fullmatch("[0-9a-f]{40}",head)
    assert {x.name for x in raw.iterdir()}=={"humus-native-guard"}|{f"humus-{c}-{a}" for c in CASES for a in ARMS}
    g=raw/"humus-native-guard";read_group(g,{"micro.log","meta.txt","setup.log","guard.json"})
    m=(g/"meta.txt").read_text().splitlines();assert m[:2]==[head,P] and re.fullmatch("[0-9a-f]{64}  crate/Cargo.lock",m[2])
    assert "test result: ok. 1 passed; 0 failed;" in (g/"micro.log").read_text()
    gproof=json.loads((g/"guard.json").read_text())
    assert gproof["positive"] is True and len(gproof["negatives"])==10
    rows=[]
    for c in CASES:
        s,a=(arm(raw,c,x,head,m[2]) for x in ARMS)
        assert s["start"]==a["start"] and s["initial"]==a["initial"] and s["opening"]==a["opening"]
        first=a["establishment"]["first"]
        assert s["establishment"]["first"]==first,(c,"first opportunity must be same before mutation")
        if first is None:
            assert {k:v for k,v in s.items() if k!="establishment"}=={k:v for k,v in a.items() if k!="establishment"},(c,"no-opportunity divergence")
        else:
            assert all(v==w for v,w in zip(s["day_states"],a["day_states"]) if v["tick"]<first[0])
        issues=harms(s,a)
        rows.append(dict(case=c,stock=s,candidate=a,harms=issues))
        print(c,"actual seeds",s["actual"],"->",a["actual"],"root7/edible7",s["root7"],"->",a["root7"],
          s["edible7"],"->",a["edible7"],"late foliage",s["late_forage"],"->",a["late_forage"],
          "late bites",s["late_bites"],"->",a["late_bites"],
          "real same-tick mineral / focal families / later edible",a["establishment"]["mined_same_coordinate"],
          a["establishment"]["focal_records"],a["establishment"]["later_edible7"],issues)
    by={r["case"]:r for r in rows}
    fresh_maps=[by[c] for c in M if c in FRESH]
    fresh_f0=[by[c] for c in F0 if c in ("f0-231","f0-232")]
    fresh=fresh_maps+fresh_f0
    exposed=all(r["candidate"]["establishment"]["mined_same_coordinate"]>=12 and
                r["candidate"]["establishment"]["focal_records"]>=4 for r in fresh) and any(
                    r["candidate"]["establishment"]["later_edible7"]>=1 for r in fresh_f0) and any(
                    r["candidate"]["establishment"]["later_edible7"]>=1 for r in fresh_maps)
    def stable(r):
        a,s=r["candidate"],r["stock"]
        return all(a[k]>=s[k] for k in ("actual","root7","edible7")) and sum(a["late_forage"])>=sum(s["late_forage"])
    map_gain=all(stable(r) for r in fresh_maps) and sum(r["candidate"]["edible7"]-r["stock"]["edible7"] for r in fresh_maps)>=2
    f0_gain=all(stable(r) and r["candidate"]["founder_ticks"]>=r["stock"]["founder_ticks"] for r in fresh_f0) and any(
        (r["stock"]["actual"]>0 and r["candidate"]["actual"]*100>=r["stock"]["actual"]*105) or
        (r["candidate"]["founder_ticks"]*100>=r["stock"]["founder_ticks"]*105 and r["candidate"]["edible7"]>r["stock"]["edible7"])
        for r in fresh_f0)
    ten=all(r["candidate"]["actual"]>=1000 for r in rows if r["case"] in F0)
    label=("VALID_HUMUS_ECOLOGY_REGRESSION" if any(r["harms"] for r in rows) else
           "VALID_HUMUS_INSUFFICIENT_DURABLE_EXPOSURE" if not exposed else
           "VALID_HUMUS_NO_SAFE_REPEATABLE_GAIN" if not (map_gain and f0_gain) else
           "VALID_HUMUS_SCREEN_ADVANCE_REVIEW")
    data=dict(head=head,label=label,pairs=rows,gate=dict(exposed=exposed,map_gain=map_gain,f0_gain=f0_gain,
        grass_repro_10_in_screen_only=ten,release_authorized=False))
    print("RECEIPT_CLASS="+label)
    out.write_text(json.dumps(data,sort_keys=True,indent=2)+"\n")
    return 0 if label=="VALID_HUMUS_SCREEN_ADVANCE_REVIEW" else 3

if __name__=="__main__":sys.exit(main())
