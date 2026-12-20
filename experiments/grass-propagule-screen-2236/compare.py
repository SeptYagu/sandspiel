from hashlib import sha256
from pathlib import Path
import json,re,sys,os
from collections import Counter

P="5e62d7b3daf299836c3140e0040eff2e1e09ad19"
D=9600
F0=["f0-0","f0-5"]
M=[f"m{n}-{s}" for n in (300,450) for s in ("n2","n6")]
CASES=F0+M
ARMS=("stock","side")
LOCKED=json.loads(Path(__file__).with_name("archived-meadow.json").read_text())
FROZEN=LOCKED["side_baselines"]
FRESH=LOCKED["propagule_screen_fresh"]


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
    dd=path/f"propagule-screen-{c}-{a}"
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
        assert setup and c.endswith("-n6") and h["label"]==c and h["start"]==setup["startDay"]*D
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
            assert prv["propagules"]<=s["propagules"]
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
    summary,=marked(f,"PROP_SCREEN_COUNTS",1)
    assert summary["on"]==(a=="side")
    physical=summary["released"]
    raw=marked(f,"PROP_SCREEN_ROW",physical)
    assert physical==states[-1]["propagules"]
    assert summary["offers"]==summary["failed_commit"]+physical
    assert summary["paid"]==sum(p["row"]["paid"] is not None for p in raw)
    if a=="stock": assert not any(summary[k] for k in ("offers","failed_commit","released","paid"))
    pending=set();late=set();tracked={};by_id={}
    for item in raw:
        row=item["row"];nid,pid,ancestor=row["id"],row["primary"],row["parent"]
        assert nid not in by_id and pid!=nid and ancestor<pid<nid
        by_id[nid]=item
        height=17 if is_f else int(c[1:4]);width=301 if is_f else height
        source,dst=row["origin"],row["position"]
        assert 0<=source<height*width and 0<=dst<height*width
        assert source%height==dst%height and abs(source//height-dst//height)==1
        assert t0<=row["at"]<=h["end"] and row["unused"]>=6
        assert row["kind"]==int(item["actual_parents_own_lower_stem"])
        pment=row["paid"]
        if not pment:
            pending.add(nid)
            assert nid not in keys
            continue
        p_tick,p_at,donor=pment["at"],pment["seed_at"],pment["donor_at"]
        assert row["at"]<p_tick<=h["end"] and donor==p_at+1 and p_at%height+1<height and donor<height*width
        assert pment["n_before"]>=2 and pment["n_after"]+1==pment["n_before"]
        assert pment["w_before"]==pment["w_after"]>0 and 0<pment["stamp"]<=65535
        assert item["end"] is None or item["end"][0]>=p_tick
        if nid in keys:
            key=keys[nid]
            assert (row["parent"],row["at"],item["end"])==(key["mother"],key["emitted"],key["seed_end"])
            assert (pid in keys and keys[pid]["mother"]==ancestor and keys[pid]["emitted"]==row["at"])
            end=item["mother_end"]
            alive=pment["mother_alive_before"]
            assert isinstance(alive,bool)
            if end is None or p_tick<end[0]:assert alive
            if end is not None and p_tick>end[0]:assert not alive
            if not alive:late.add(nid)
            else:tracked[nid]=item
    eligible={k:v for k,v in keys.items() if k not in late}
    sprouts={i:r for i,r in sprouts.items() if i in eligible}
    def reaches(g,key):return g["samples"][key] is True
    assert all(reaches(r,"age7_rooted") for r in sprouts.values() if reaches(r,"age7_edible"))
    later=[sprouts[i] for i in tracked if i in sprouts]
    meal=[[y-x for x,y in zip(states[l]["meal_types"],states[r]["meal_types"])]for l,r in ((21,28),(28,35))]
    light=[sum(states[j]["real_tiles"] for j in range(l+1,r+1))for l,r in ((21,28),(28,35))]
    fungi=[sum(states[j]["fungi"]>0 for j in range(l+1,r+1))for l,r in ((21,28),(28,35))]
    mites,=marked(f,"SIDE_MITE_WEB",1)
    founders,=marked(f,"SIDE_MITE_F0",1)
    fungal,=marked(f,"SIDE_FUNGAL_WEB",1)
    assert 0<=mites["same_individual_alive_one_day"]<=mites["all_direct"]
    return dict(case=c,start=h,initial=digest(x),state=state[0],actual=len(eligible),founder_ticks=founder_ticks,
      observed_seed_family=len(keys),sprouted=len(sprouts),root7=sum(reaches(g,"age7_rooted") for g in sprouts.values()),
      edible7=sum(reaches(g,"age7_edible") for g in sprouts.values()),
      measured7=sum(r["samples"]["age7_sample"] is not None for r in sprouts.values()),
      prop=dict(summary,unpaid=len(pending),mother_end_excluded=len(late),eligible_descendant_seed=len(tracked),
        true_paid_mothers=len({q["row"]["parent"] for q in tracked.values()}),
        supported_f0_or_g2=sum(q["actual_parents_own_lower_stem"] for q in tracked.values()),
        true_paid_germinated=len(later),true_paid_edible7=sum(reaches(g,"age7_edible") for g in later)),
      late_forage=light,late_typed=meal,late_bites=[sum(a) for a in meal],
      late_mite_presence=[sum(states[j]["mites"]>0 for j in range(a+1,b+1))for a,b in ((21,28),(28,35))],
      late_fungus_presence=fungi,terminal_fungi=states[days]["fungi"],used_mites=mites,
      mite_founders=founders,fungal_births=fungal["true_own_offspring"],maternal_receipts=list(tracked.values()))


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
    for n in (300,450):
        p,= [r for r in rows if r["case"]==f"m{n}-n6"]
        s,a=p["stock"],p["side"]
        v=a["prop"]
        harvest[n]=dict(paid_at_least_12=v["eligible_descendant_seed"]>=12,
          distinct_mothers_at_least_6=v["true_paid_mothers"]>=6,
          rooted_alive_edibles=v["true_paid_edible7"]>=2 and a["edible7"]>s["edible7"])
    harms=any(q["harm"] for q in rows)
    f=[p for p in rows if p["case"] in F0]
    f0_net=all(p["side"]["actual"]>p["stock"]["actual"] for p in f)
    clean=not harms and f0_net and all(all(d.values()) for d in harvest.values())
    label="VALID_PROPAGULE_MATERIAL_REGRESSION" if harms else (
      "VALID_PROPAGULE_PRESCREEN_ONLY" if clean else "VALID_PROPAGULE_PRE_SCREEN_NO_REPLICATED_BENEFIT")
    return label,clean,dict(scopes=harvest,f0_actual_net_bonus_both=f0_net,
        normal_all_true_F0_at_least_1000=all(p["side"]["actual"]>=1000 for p in f))


def main():
    raw,out=map(Path,sys.argv[1:]);head=os.environ["GITHUB_SHA"]
    assert re.fullmatch("[0-9a-f]{40}",head)
    assert {x.name for x in raw.iterdir()}=={"propagule-screen-native-guard"}|{f"propagule-screen-{c}-{a}" for c in CASES for a in ARMS}
    g=raw/"propagule-screen-native-guard";read_group(g,{"micro.log","meta.txt","setup.log"})
    m=(g/"meta.txt").read_text().splitlines();assert m[:2]==[head,P] and re.fullmatch("[0-9a-f]{64}  crate/Cargo.lock",m[2])
    assert "test result: ok. 1 passed; 0 failed;" in (g/"micro.log").read_text()
    assert marked(g/"micro.log","PROPAGULE_MICRO",1)==[dict(actual_ordinary_germination=2,debit_one_structural_mineral=True,
      late_occupancy_guard=True,native_replay_same_birth_identity=True,no_food_reward_before_funding=True,
      not_a_population_result=True,primary_remains_same=True,stock_mite_meal_after_funding=True,zero_mineral_disappearance_modes=3)]
    assert marked(g/"setup.log","PROPAGULE_COMPAT",1)==[dict(ordinary_stock_seed19_unchanged=True,
      experimental_particle29_old_validator_refuses=True,browser_format_not_implemented=True)]
    rows=[]
    for c in CASES:
        s,a=(arm(raw,c,x,head,m[2]) for x in ARMS)
        assert s["start"]==a["start"] and s["initial"]==a["initial"]
        harms=regress(s,a)
        rows.append(dict(case=c,stock=s,side=a,harm=harms))
        print(c,"true seed output",s["actual"],a["actual"],"paid screen",a["prop"],
              "root7/edible7",s["root7"],a["root7"],s["edible7"],a["edible7"],"late bites",s["late_bites"],a["late_bites"],harms)
    label,ok,gates=classify(rows)
    print("RECEIPT_CLASS="+label,gates)
    out.write_text(json.dumps(dict(head=head,label=label,gates=gates,pairs=rows),sort_keys=True,indent=2)+"\n")
    return 0 if ok else 3

if __name__=="__main__":sys.exit(main())
