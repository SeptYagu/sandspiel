from hashlib import sha256
from pathlib import Path
import json,re,sys,os
from collections import Counter

P="ad9f802dac9bd1da8d805ca994fcfdc8b4a48b3d"
D=9600
F0=["f0-0","f0-5","f0-88","f0-89"]
M=["m300-n8","m450-n8","m300-n9","m450-n9"]
CASES=F0+M
ARMS=("stock","side")
LOCKED=json.loads(Path(__file__).with_name("archived-meadow.json").read_text())
FROZEN=LOCKED["stock_lineage_locks"]
FRESH=LOCKED["r49_fresh_opening"]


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
    dd=path/f"mature-root-{c}-{a}"
    f=dd/"run.log"; first=FROZEN.get(c)
    is_f=c in F0
    read_group(dd,{"run.log","engine.state","meta.txt"}| (set() if is_f else {"setup.log"}))
    meta=(dd/"meta.txt").read_text().splitlines()
    assert meta[:5]==[head,P,c,a,lock],(c,a,meta)
    if not is_f:
        setup=first["setup"] if first else FRESH[c]
        assert marked(dd/"setup.log","GRF_MAP_SETUP",1)==[setup]
    assert "test result: ok. 1 passed; 0 failed;" in f.read_text()
    assert marked(f,"SIDE_ARM",1)==[a]
    h,=marked(f,"GRF_START",1); x,=marked(f,"SIDE_INPUT",1)
    if first:assert h==first["start"] and digest(x)==first["input_digest"]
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
    totals,=marked(f,"DEEP_ROOT_TOTAL",1)
    assert totals["on"]==(a=="side")
    paid=marked(f,"DEEP_ROOT_PAY",totals["owners_donors"])
    width,height=(301,17) if is_f else (int(c[1:4]),int(c[1:4]))
    tally=0;people=set();donors=set();seen=set();depths=[0,0,0]
    for line in paid:
        o,k,r=line["owner"],line["donor"],line["details"]
        assert o>=0 and 0<=k<width*height and (o,k) not in seen
        assert len(r)==5 and 0<r[0]==sum(r[1:4]) and t0<=line["birth"]<=r[4]<=h["end"]
        assert type(line["arrival"]) is bool and (line["parent_seed"] is None or line["parent_seed"]<o)
        seen.add((o,k));people.add(o);donors.add(k);tally+=r[0]
        depths=[x+y for x,y in zip(depths,r[1:4])]
    assert tally==totals["total"]==sum(totals["days"].values())
    assert all(0<=int(k)<=days and v>=1 for k,v in totals["days"].items())
    if a=="stock":assert not paid and not tally
    mothers={r["mother"] for r in keys.values()}
    same_exposed_seeders=len(mothers&people)
    def reaches(g,key):return g["samples"][key] is True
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
      paid=dict(totals,owners=len(people),donors=len(donors),depths=depths,exposed_mothers_later_or_earlier_seeded=same_exposed_seeders))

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
    assert {x.name for x in raw.iterdir()}=={"mature-root-native-guard"}|{f"mature-root-{c}-{a}" for c in CASES for a in ARMS}
    g=raw/"mature-root-native-guard";read_group(g,{"micro.log","meta.txt","setup.log"})
    m=(g/"meta.txt").read_text().splitlines();assert m[:2]==[head,P] and re.fullmatch("[0-9a-f]{64}  crate/Cargo.lock",m[2])
    assert "test result: ok. 1 passed; 0 failed;" in (g/"micro.log").read_text()
    assert marked(g/"micro.log","DEEP_ROOT_GUARD",1)==[dict(cases=11,real_debit=1,bound=3,rejects=10,mature_only=True,
        unchanged_rng_clock_water_and_life=True,stock_priority=True)]
    assert marked(g/"setup.log","PAID_LANDING_CODEC",1)==[dict(
      ordinary_primary19=True,ordinary_paid_separate19=True,no_type29=True,no_reader_change=True)]
    rows=[]
    for c in CASES:
        s,a=(arm(raw,c,x,head,m[2]) for x in ARMS)
        assert s["start"]==a["start"] and s["initial"]==a["initial"]
        if not a["paid"]["total"]:
            assert {k:v for k,v in s.items() if k!="paid"}=={k:v for k,v in a.items() if k!="paid"},(c,"treatment diverged without actual debit")
        defects=harms(s,a)
        rows.append(dict(case=c,stock=s,candidate=a,harms=defects))
        print(c,"actual seeds",s["actual"],"->",a["actual"],"root7/edible7",s["root7"],"->",a["root7"],
          s["edible7"],"->",a["edible7"],"late foliage",s["late_forage"],"->",a["late_forage"],
          "late bites",s["late_bites"],"->",a["late_bites"],"real paid",a["paid"]["total"],defects)
    by={r["case"]:r for r in rows}
    fresh=[by[c] for c in ("f0-88","f0-89","m300-n9","m450-n9")]
    exposed=all(a["candidate"]["paid"]["total"]>=20 and a["candidate"]["paid"]["owners"]>=5 for a in fresh)
    fresh_maps=fresh[2:];fresh_f0=fresh[:2]
    map_gain=all(r["candidate"]["root7"]>=r["stock"]["root7"] and r["candidate"]["edible7"]>=r["stock"]["edible7"] for r in fresh_maps) and sum(r["candidate"]["edible7"]-r["stock"]["edible7"] for r in fresh_maps)>=2 and all(sum(r["candidate"]["late_forage"])>=sum(r["stock"]["late_forage"]) for r in fresh_maps)
    f0_gain=all(r["candidate"]["actual"]>=r["stock"]["actual"] for r in fresh_f0) and any(r["candidate"]["actual"]*100>=r["stock"]["actual"]*105 for r in fresh_f0)
    ten=all(r["candidate"]["actual"]>=1000 for r in rows if r["case"] in F0)
    label=("VALID_DEEP_ROOT_MATERIAL_REGRESSION" if any(r["harms"] for r in rows) else
           "VALID_DEEP_ROOT_INSUFFICIENT_EXPOSURE" if not exposed else
           "VALID_DEEP_ROOT_NO_SAFE_REPEATABLE_BENEFIT" if not (map_gain and f0_gain) else
           "VALID_DEEP_ROOT_INCREMENT_REVIEW")
    data=dict(head=head,label=label,pairs=rows,gate=dict(exposed=exposed,map_gain=map_gain,f0_gain=f0_gain,grass_repro_10=ten))
    print("RECEIPT_CLASS="+label)
    out.write_text(json.dumps(data,sort_keys=True,indent=2)+"\n")
    return 0 if label=="VALID_DEEP_ROOT_INCREMENT_REVIEW" else 3

if __name__=="__main__":sys.exit(main())
