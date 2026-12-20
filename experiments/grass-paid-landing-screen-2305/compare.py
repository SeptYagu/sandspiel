from hashlib import sha256
from pathlib import Path
import json,re,sys,os
from collections import Counter

P="5e62d7b3daf299836c3140e0040eff2e1e09ad19"
D=9600
F0=["f0-0","f0-5"]
M=["m300-n7","m450-n7"]
CASES=F0+M
ARMS=("stock","side")
LOCKED=json.loads(Path(__file__).with_name("archived-meadow.json").read_text())
FROZEN=LOCKED["side_baselines"]
FRESH=LOCKED["paid_landing_fresh"]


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
    dd=path/f"paid-landing-screen-{c}-{a}"
    f=dd/"run.log"; first=FROZEN.get(c)
    is_f=c in F0
    read_group(dd,{"run.log","engine.state","meta.txt"}| (set() if is_f else {"setup.log"}))
    meta=(dd/"meta.txt").read_text().splitlines()
    assert meta[:5]==[head,P,c,a,lock],(c,a,meta)
    setup=None if is_f else (first["setup"] if first else FRESH[c])
    if not is_f:assert marked(dd/"setup.log","GRF_MAP_SETUP",1)==[setup]
    assert "test result: ok. 1 passed; 0 failed;" in f.read_text()
    assert marked(f,"SIDE_ARM",1)==[a]
    h,=marked(f,"GRF_START",1); x,=marked(f,"SIDE_INPUT",1)
    if first:
        assert h==first["start"] and digest(x)==first["input_digest"]
    else:
        assert setup and c.endswith("-n7") and h["label"]==c and h["start"]==setup["startDay"]*D
        assert (h["initial_seeds"],h["water"],h["mineral"])==(setup["seeds"],setup["water"],setup["mineral"])
        assert x[2:]==[setup["water"],setup["mineral"]]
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
            assert prv["paid_landing"]<=s["paid_landing"]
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
    if a=="stock" and first:assert [digest(daily),digest(allf),state[0]]==first["replay"],(c,"exact stock world drift")
    if is_f:
        assert h["initial_seeds"]==0 and exp[0]==daily[-1]["F0_seeds"] and daily[-1]["live_founders"]==0
        f0life,=marked(f,"SIDE_F0_LIFE",1)
        assert len(f0life)==100
        founder_ticks=sum(m[0] for m in f0life)
    else:
        assert exp[0]==0 and exp[1]<=daily[-1]["true_new_family_seeds"]
        founder_ticks=None
    summary,=marked(f,"LANDING_SCREEN_COUNTS",1)
    assert summary["on"]==(a=="side")
    assert summary["heads"]>=summary["energy_eligible"]>=summary["reachable_precommit"]>=summary["offered"]>=summary["paid"]
    assert summary["offered"]==summary["paid"]+summary["aborted"]
    assert states[-1]["paid_landing"]==summary["paid"]
    if a=="stock":assert summary["paid"]==summary["aborted"]==0
    raw=marked(f,"LANDING_SCREEN_ROW",summary["paid"])
    by_id={}
    for entry in raw:
        r=entry["pay"]; seed=r["id"]; primary=r["primary"]; mother=r["parent"]; tick=r["tick"]
        assert seed not in by_id and mother<primary<seed
        by_id[seed]=entry
        assert r["mother_alive"] is True and (entry["mother_end"] is None or entry["mother_end"][0]>=tick)
        assert t0<=tick<=h["end"] and r["excess"]>=6
        assert entry["seed_end"] is None or entry["seed_end"][0]>=tick
        assert r["n_before"]>=2 and r["n_after"]+1==r["n_before"]
        assert r["w_before"]==r["w_after"]>0 and 3<=r["heat"]<=42
        assert r["stamp"]==(tick//1200)%65535+1
        height=17 if is_f else int(c[1:4]);width=301 if is_f else height
        origin,side,at,donor=(r[k] for k in ("origin","side","at","donor"))
        assert max(origin,side,at,donor)<height*width and min(origin,side,at,donor)>=0
        assert origin%height==side%height and abs(origin//height-side//height)==1
        assert 0<=at-side<=8 and side//height==at//height==donor//height and donor==at+1
        if seed in keys:
            item=keys[seed]
            assert (mother,tick,entry["seed_end"])==(item["mother"],item["emitted"],item["seed_end"])
            assert primary in keys and keys[primary]["mother"]==mother and keys[primary]["emitted"]==tick
    paid_traced={k:v for k,v in by_id.items() if k in keys}
    def reaches(g,key):return g["samples"][key] is True
    assert all(reaches(r,"age7_rooted") for r in sprouts.values() if reaches(r,"age7_edible"))
    later=[sprouts[i] for i in paid_traced if i in sprouts]
    meal=[[y-x for x,y in zip(states[l]["meal_types"],states[r]["meal_types"])]for l,r in ((21,28),(28,35))]
    light=[sum(states[j]["real_tiles"] for j in range(l+1,r+1))for l,r in ((21,28),(28,35))]
    fungi=[sum(states[j]["fungi"]>0 for j in range(l+1,r+1))for l,r in ((21,28),(28,35))]
    mites,=marked(f,"SIDE_MITE_WEB",1)
    founders,=marked(f,"SIDE_MITE_F0",1)
    fungal,=marked(f,"SIDE_FUNGAL_WEB",1)
    assert 0<=mites["same_individual_alive_one_day"]<=mites["all_direct"]
    return dict(case=c,start=h,initial=digest(x),state=state[0],actual=len(keys),founder_ticks=founder_ticks,
      sprouted=len(sprouts),root7=sum(reaches(g,"age7_rooted") for g in sprouts.values()),
      edible7=sum(reaches(g,"age7_edible") for g in sprouts.values()),
      measured7=sum(r["samples"]["age7_sample"] is not None for r in sprouts.values()),
      landing=dict(summary,eligible_descendant_seed=len(paid_traced),
        actual_paid_eligible_mothers=len({q["pay"]["parent"] for q in paid_traced.values()}),
        supported_same_family=sum(q["pay"]["lower_own"] for q in paid_traced.values()),
        true_paid_germinated=len(later),true_paid_edible7=sum(reaches(g,"age7_edible") for g in later)),
      late_forage=light,late_typed=meal,late_bites=[sum(a) for a in meal],
      late_mite_presence=[sum(states[j]["mites"]>0 for j in range(a+1,b+1))for a,b in ((21,28),(28,35))],
      late_fungus_presence=fungi,terminal_fungi=states[days]["fungi"],used_mites=mites,
      mite_founders=founders,fungal_births=fungal["true_own_offspring"],paid_lineages=list(paid_traced.values()))


def regress(a,b):
    bad=[]
    def n(k,x,y,floor,pc):
        if x>=floor and y*100<x*pc:bad.append(k)
    n("actual_real_seed_output",a["actual"],b["actual"],20,95)
    n("late_exposed_foliage",sum(a["late_forage"]),sum(b["late_forage"]),24,90)
    n("actual_late_mite_bites",sum(a["late_bites"]),sum(b["late_bites"]),30,85)
    for j in (0,1):
        n(f"week{j+1}_actual_mite_bites",a["late_bites"][j],b["late_bites"][j],20,67)
        for k,v in [(0,"leaf"),(1,"seed")]:
            n(f"week{j+1}_actual_{v}_bites",a["late_typed"][j][k],b["late_typed"][j][k],20,72)
    if a["root7"]>=5 and b["root7"]+3<a["root7"]:bad.append("age7_rooted")
    if a["edible7"]>=3 and b["edible7"]+2<a["edible7"]:bad.append("age7_rooted_edible")
    if a["founder_ticks"] is not None:n("normal_grass_founder_lifetime",a["founder_ticks"],b["founder_ticks"],1,95)
    q,r=a["mite_founders"],b["mite_founders"];assert q["founders"]==r["founders"]
    n("normal_mite_founder_lifetime",q["ticks"],r["ticks"],1,95)
    n("actual_direct_mite_offspring",q["children"],r["children"],5,85)
    n("actual_one_day_mite_offspring",a["used_mites"]["same_individual_alive_one_day"],b["used_mites"]["same_individual_alive_one_day"],12,75)
    n("terminal_fungi",a["terminal_fungi"],b["terminal_fungi"],5,50)
    n("actual_fungal_offspring",a["fungal_births"],b["fungal_births"],5,50)
    for field in ("late_fungus_presence","late_mite_presence"):
        if all(k>=2 for k in a[field]) and not any(b[field]):bad.append(field)
    return sorted(bad)


def classify(rows):
    harvest={}
    for p in rows:
        c,s,a=p["case"],p["stock"],p["side"]
        v=a["landing"];fo=c in F0
        harvest[c]=dict(real_net_seed_increase=a["actual"]>s["actual"],
          paid_threshold=v["eligible_descendant_seed"]>=(10 if fo else 12),
          distinct_mothers=v["actual_paid_eligible_mothers"]>=6,
          real_paid_rooted_edible7=v["true_paid_edible7"]>=2 and a["edible7"]>=s["edible7"])
    harms=any(q["harm"] for q in rows)
    f=[p for p in rows if p["case"] in F0]
    clean=not harms and all(all(v.values()) for v in harvest.values())
    label="VALID_PAID_LANDING_MATERIAL_REGRESSION" if harms else (
      "VALID_PAID_LANDING_PRESCREEN_ONLY" if clean else "VALID_PAID_LANDING_NO_REPLICATED_BENEFIT")
    return label,clean,dict(scopes=harvest,normal_all_true_F0_at_least_1000=all(p["side"]["actual"]>=1000 for p in f))


def main():
    raw,out=map(Path,sys.argv[1:]);head=os.environ["GITHUB_SHA"]
    assert re.fullmatch("[0-9a-f]{40}",head)
    assert {x.name for x in raw.iterdir()}=={"paid-landing-screen-native-guard"}|{f"paid-landing-screen-{c}-{a}" for c in CASES for a in ARMS}
    g=raw/"paid-landing-screen-native-guard";read_group(g,{"micro.log","meta.txt","setup.log"})
    m=(g/"meta.txt").read_text().splitlines();assert m[:2]==[head,P] and re.fullmatch("[0-9a-f]{64}  crate/Cargo.lock",m[2])
    assert "test result: ok. 1 passed; 0 failed;" in (g/"micro.log").read_text()
    assert marked(g/"micro.log","PAID_LANDING_MICRO",1)==[dict(
      actual_mother_alive_at_payment=True,false_geometry_or_budget_fixture_count=16,
      held_seed_bank_untouched=True,max_air_fall=8,no_new_particle_type_or_production_world=True,
      primary_stem_heat_original_birth_and_rng_match=True,real_paid_and_stock_germinated=4,stale_placement_preserved_budget=2)]
    assert marked(g/"setup.log","PAID_LANDING_CODEC",1)==[dict(
      ordinary_primary19=True,ordinary_paid_separate19=True,no_type29=True,no_reader_change=True)]
    rows=[]
    for c in CASES:
        s,a=(arm(raw,c,x,head,m[2]) for x in ARMS)
        assert s["start"]==a["start"] and s["initial"]==a["initial"]
        harms=regress(s,a)
        rows.append(dict(case=c,stock=s,side=a,harm=harms))
        print(c,"true seed output",s["actual"],a["actual"],"paid screen",a["landing"],
              "root7/edible7",s["root7"],a["root7"],s["edible7"],a["edible7"],"late bites",s["late_bites"],a["late_bites"],harms)
    label,ok,gates=classify(rows)
    print("RECEIPT_CLASS="+label,gates)
    out.write_text(json.dumps(dict(head=head,label=label,gates=gates,pairs=rows),sort_keys=True,indent=2)+"\n")
    return 0 if ok else 3

if __name__=="__main__":sys.exit(main())
