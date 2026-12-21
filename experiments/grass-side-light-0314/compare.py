from hashlib import sha256
from pathlib import Path
import json,re,sys,os
from collections import Counter

P="264e9956c3b2d965cfe74569982e0b23db2e097b"
D=9600
F0=["f0-0","f0-5","f0-94","f0-95"]
M=["m300-n8","m450-n8","m300-n11","m450-n11"]
CASES=F0+M
ARMS=("stock","side")
LOCKED=json.loads(Path(__file__).with_name("archived-meadow.json").read_text())
FROZEN=LOCKED["stock_lineage_locks"]
FRESH={
 "m300-n11":(300,"R51-300-summer-grassland-side-v1","grassland",10),
 "m450-n11":(450,"R51-450-autumn-wetland-side-v1","wetland",20),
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
    dd=path/f"side-light-{c}-{a}"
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
            assert setup["short"]=="n11" and setup["fresh"] and 0<=setup["rngSeed"]<2**32
            assert all(re.fullmatch("[0-9a-f]{64}",setup[k]) for k in ("cells","heat"))
    assert "test result: ok. 1 passed; 0 failed;" in f.read_text()
    assert marked(f,"SIDE_ARM",1)==[a]
    h,=marked(f,"GRF_START",1); x,=marked(f,"SIDE_INPUT",1)
    if first:assert h==first["start"] and digest(x)==first["input_digest"]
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
    totals,=marked(f,"GRASS_SIDE_LIGHT_TOTAL",1)
    assert totals["on"]==(a=="side") and (totals["t0"],totals["end"])==(t0,h["end"])
    owners=marked(f,"GRASS_SIDE_LIGHT_OWNER",totals["owners"])
    assert len({u["owner"] for u in owners})==len(owners)
    by={o["owner"]:o for o in owners}
    assert all(type(k) is int and k>=0 for k in by)
    for o in owners:
        hits,gain,paid,early,late=o["values"]
        assert hits>0 and 0<=paid<=hits
        assert 24*paid+(hits-paid)<=gain<=24*paid+8*(hits-paid)
        assert max(t0,o["born"])<=early<=late<=h["end"] and (o["end"] is None or late<=o["end"][0])
    assert totals["events"]==totals["paid_vents"]+totals["closed_exchange"]
    assert totals["untracked"]==0 and sum(o["values"][0] for o in owners)==totals["events"]
    assert sum(o["values"][1] for o in owners)==totals["gain"] and sum(o["values"][2] for o in owners)==totals["paid_vents"]
    assert totals["events"]<=totals["probes"] and (a=="side" or not any(totals[k] for k in ("probes","events","gain","probe_cells_upper")))
    potential=(h["end"]-t0)//8*(301*17 if is_f else int(c[1:4])**2)
    recipients_before_seed={r["mother"] for r in keys.values() if r["mother"] in by and by[r["mother"]]["values"][3]<=r["emitted"]}
    photo_daughters=[r for i,r in sprouts.items() if r["owner"] in by and by[r["owner"]]["seed"] and by[r["owner"]]["seed"][0]==i]
    def reaches(g,key):return g["samples"][key] is True
    green_daughters=sum(reaches(r,"age7_edible") and by[r["owner"]]["values"][3]<=r["samples"]["age7_sample"]
                         for r in photo_daughters)
    meal=[[y-x for x,y in zip(states[l]["meal_types"],states[r]["meal_types"])]for l,r in ((21,28),(28,35))]
    light=[sum(states[j]["real_tiles"] for j in range(l+1,r+1))for l,r in ((21,28),(28,35))]
    fungi=[sum(states[j]["fungi"]>0 for j in range(l+1,r+1))for l,r in ((21,28),(28,35))]
    mites,=marked(f,"SIDE_MITE_WEB",1)
    founders,=marked(f,"SIDE_MITE_F0",1)
    fungal,=marked(f,"SIDE_FUNGAL_WEB",1)
    assert 0<=mites["same_individual_alive_one_day"]<=mites["all_direct"]
    return dict(case=c,start=h,initial=digest(x),state=state[0],trajectory=[digest(daily),digest(allf)],actual=len(keys),founder_ticks=founder_ticks,
      sprouted=len(sprouts),root7=sum(reaches(g,"age7_rooted") for g in sprouts.values()),
      edible7=sum(reaches(g,"age7_edible") for g in sprouts.values()),
      late_forage=light,late_typed=meal,late_bites=[sum(z) for z in meal],fungal_days=fungi,
      late_empty_days=sum(states[j]["real_tiles"]==0 for j in range(22,36)),
      terminal_fungi=states[days]["fungi"],used_mites=mites,mite_founders=founders,
      fungal_births=fungal["true_own_offspring"],
      opening=setup if not is_f else None,
      photo=dict(totals,price_bound=potential,matched_reproducing_owners=len(recipients_before_seed),
                 exposed_true_daughters=len(photo_daughters),exposed_green7=green_daughters))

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
    assert {x.name for x in raw.iterdir()}=={"side-light-native-guard"}|{f"side-light-{c}-{a}" for c in CASES for a in ARMS}
    g=raw/"side-light-native-guard";read_group(g,{"micro.log","meta.txt","setup.log"})
    m=(g/"meta.txt").read_text().splitlines();assert m[:2]==[head,P] and re.fullmatch("[0-9a-f]{64}  crate/Cargo.lock",m[2])
    assert "test result: ok. 1 passed; 0 failed;" in (g/"micro.log").read_text()
    assert marked(g/"micro.log","GRASS_SIDE_LIGHT_GUARD",1)==[dict(positive=2,negatives=8,closed_gain=8,
        vent_gain=24,water_to_real_vapor=1,unchanged_wn_and_rng=True,no_false_spectra=True)]
    rows=[]
    for c in CASES:
        s,a=(arm(raw,c,x,head,m[2]) for x in ARMS)
        assert s["start"]==a["start"] and s["initial"]==a["initial"] and s["opening"]==a["opening"]
        if not a["photo"]["events"]:
            assert {k:v for k,v in s.items() if k!="photo"}=={k:v for k,v in a.items() if k!="photo"},(c,"treatment diverged without actual additional photo gain")
        defects=harms(s,a)
        rows.append(dict(case=c,stock=s,candidate=a,harms=defects))
        print(c,"actual seeds",s["actual"],"->",a["actual"],"root7/edible7",s["root7"],"->",a["root7"],
          s["edible7"],"->",a["edible7"],"late foliage",s["late_forage"],"->",a["late_forage"],
          "late bites",s["late_bites"],"->",a["late_bites"],"side gains / actual vapor / matched +7 edible",
          a["photo"]["events"],a["photo"]["paid_vents"],a["photo"]["exposed_green7"],defects)
    by={r["case"]:r for r in rows}
    fresh=[by[c] for c in ("f0-94","f0-95","m300-n11","m450-n11")]
    fresh_maps=fresh[2:];fresh_f0=fresh[:2]
    exposed=(all(r["candidate"]["photo"]["events"]>=24 and r["candidate"]["photo"]["owners"]>=5 for r in fresh)
             and all(r["candidate"]["photo"]["matched_reproducing_owners"]>=3 for r in fresh_f0)
             and all(r["candidate"]["photo"]["exposed_green7"]>=1 for r in fresh_maps))
    # Estimate additional examined ray cells conservatively, not CPU time or hardware parity.
    scan=all(r["candidate"]["photo"]["probe_cells_upper"]*100<=r["candidate"]["photo"]["price_bound"] for r in rows)
    map_gain=all(r["candidate"]["root7"]>=r["stock"]["root7"] and r["candidate"]["edible7"]>=r["stock"]["edible7"] and
        sum(r["candidate"]["late_forage"])>=sum(r["stock"]["late_forage"]) for r in fresh_maps) and (
        sum(r["candidate"]["edible7"]-r["stock"]["edible7"] for r in fresh_maps)>=2 and
        any(sum(r["candidate"]["late_forage"])*100>=sum(r["stock"]["late_forage"])*105 and
            sum(r["candidate"]["late_forage"])>sum(r["stock"]["late_forage"]) for r in fresh_maps))
    f0_gain=all(r["candidate"]["actual"]>=r["stock"]["actual"] and
        r["candidate"]["founder_ticks"]>=r["stock"]["founder_ticks"] for r in fresh_f0) and any(
        r["candidate"]["actual"]>r["stock"]["actual"] or
        r["candidate"]["founder_ticks"]*100>=r["stock"]["founder_ticks"]*105 for r in fresh_f0)
    ten=all(r["candidate"]["actual"]>=1000 for r in rows if r["case"] in F0)
    label=("VALID_GRASS_SIDE_LIGHT_MATERIAL_REGRESSION" if any(r["harms"] for r in rows) else
           "VALID_GRASS_SIDE_LIGHT_COST_EXCEEDED" if not scan else
           "VALID_GRASS_SIDE_LIGHT_INSUFFICIENT_DURABLE_EXPOSURE" if not exposed else
           "VALID_GRASS_SIDE_LIGHT_NO_SAFE_REPEATABLE_BENEFIT" if not (map_gain and f0_gain) else
           "VALID_GRASS_SIDE_LIGHT_INCREMENT_REVIEW")
    data=dict(head=head,label=label,pairs=rows,gate=dict(exposed=exposed,scan=scan,map_gain=map_gain,f0_gain=f0_gain,grass_repro_10=ten))
    print("RECEIPT_CLASS="+label)
    out.write_text(json.dumps(data,sort_keys=True,indent=2)+"\n")
    return 0 if label=="VALID_GRASS_SIDE_LIGHT_INCREMENT_REVIEW" else 3

if __name__=="__main__":sys.exit(main())
