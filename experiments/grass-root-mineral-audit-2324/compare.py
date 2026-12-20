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
FROZEN=LOCKED["stock_lineage_locks"]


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
    dd=path/f"root-mineral-audit-{c}-{a}"
    f=dd/"run.log"; first=FROZEN.get(c)
    is_f=c in F0
    read_group(dd,{"run.log","engine.state","meta.txt"}| (set() if is_f else {"setup.log"}))
    meta=(dd/"meta.txt").read_text().splitlines()
    assert meta[:5]==[head,P,c,a,lock],(c,a,meta)
    assert first
    setup=None if is_f else first["setup"]
    if not is_f:assert marked(dd/"setup.log","GRF_MAP_SETUP",1)==[setup]
    assert "test result: ok. 1 passed; 0 failed;" in f.read_text()
    assert marked(f,"SIDE_ARM",1)==[a]
    h,=marked(f,"GRF_START",1); x,=marked(f,"SIDE_INPUT",1)
    assert h==first["start"] and digest(x)==first["input_digest"]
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
    assert [digest(daily),digest(allf),state[0]]==first["replay"],(c,"exact stock world drift")
    if is_f:
        assert h["initial_seeds"]==0 and exp[0]==daily[-1]["F0_seeds"] and daily[-1]["live_founders"]==0
        f0life,=marked(f,"SIDE_F0_LIFE",1)
        assert len(f0life)==100
        founder_ticks=sum(m[0] for m in f0life)
    else:
        assert exp[0]==0 and exp[1]<=daily[-1]["true_new_family_seeds"]
        founder_ticks=None
    line,=marked(f,"MINERAL_STOCK_TOTAL",1)
    assert line["on"]==(a=="side") and line["f0"]==is_f
    roots=marked(f,"MINERAL_STOCK_UPTAKE",line["owners_donors"])
    flows=marked(f,"MINERAL_STOCK_FLOW",line["flow_pairs"])
    tips=marked(f,"MINERAL_STOCK_TIP",line["ripe"])
    height=17 if is_f else int(c[1:4]);width=301 if is_f else height
    total=0;donors=set();people=set();counts=Counter()
    for p in roots:
        o,d,v=p["owner"],p["donor"],p["data"]
        assert 0<=d<height*width and (o,d) not in counts
        assert 0<=v["last_donor_after"]<=14 and 1<=v["first_donor_before"]<=15
        assert t0<=v["first_tick"]<=v["last_tick"]<=h["end"]
        assert 0<=v["donor_was_dry_events"]<=v["units"] and v["units"]>=1
        total+=v["units"];counts[o,d]+=v["units"];donors.add(d);people.add(o)
    assert total==line["uptake_units"]==sum(line["days"].values())
    assert all(0<=int(k)<=days and v>=1 for k,v in line["days"].items())
    seen=set();same=incoming=outgoing=between=0
    for v in flows:
        ka,kb,n=v["from"],v["to"],v["units"]
        assert (ka,kb) not in seen and n>=1
        fa,fb=v["focal_from"],v["focal_to"]
        assert fa or fb
        if ka==kb: assert fa and fb;same+=n
        elif not fa:incoming+=n
        elif not fb:outgoing+=n
        else:between+=n
        seen.add((ka,kb))
    assert (same,incoming,outgoing,between)==tuple(line[k] for k in ("same_owner","incoming_other","outgoing_other","different_focal_owners"))
    n_hist=Counter();has_face=has_deep=0;deep_best={}
    for v in tips:
        assert 0<=v["place"]<height*width and t0<=v["tick"]<=h["end"] and 1<=v["root_parts"]<=6
        assert v["e"]>=12 and 0<=v["w"]<=6 and 0<=v["n"]<=14
        n_hist[v["n"]]+=1
        sf,sd=set(),set()
        for ii,qty,water in v["face_access"]:
            assert 0<=ii<height*width and 0<=qty<=15 and 0<=water<=6 and ii not in sf
            sf.add(ii)
        for ii,qty,water in v["deep_access"]:
            assert 0<=ii<height*width and 0<=qty<=15 and 0<=water<=6 and ii not in sf|sd
            sd.add(ii)
            if water>0 and qty>=2:deep_best[ii]=max(deep_best.get(ii,0),qty-1)
        has_face+=any(q>=2 and w>0 for _,q,w in v["face_access"])
        has_deep+=any(q>=2 and w>0 for _,q,w in v["deep_access"])
    if a=="stock":assert not roots and not flows and not tips
    def reaches(g,key):return g["samples"][key] is True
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
      late_forage=light,late_typed=meal,late_bites=[sum(z) for z in meal],
      terminal_fungi=states[days]["fungi"],used_mites=mites,mite_founders=founders,
      fungal_births=fungal["true_own_offspring"],
      mineral=dict(line,actual_owners=len(people),actual_donor_positions=len(donors),
        ripe_packed_n=dict(n_hist),n_positive_face_visible_events=has_face,n_positive_deep_visible_events=has_deep,
        unique_deep_position_upper_survey=sum(deep_best.values()),unique_deep_positions=len(deep_best)))


def main():
    raw,out=map(Path,sys.argv[1:]);head=os.environ["GITHUB_SHA"]
    assert re.fullmatch("[0-9a-f]{40}",head)
    assert {x.name for x in raw.iterdir()}=={"root-mineral-audit-native-guard"}|{f"root-mineral-audit-{c}-{a}" for c in CASES for a in ARMS}
    g=raw/"root-mineral-audit-native-guard";read_group(g,{"micro.log","meta.txt","setup.log"})
    m=(g/"meta.txt").read_text().splitlines();assert m[:2]==[head,P] and re.fullmatch("[0-9a-f]{64}  crate/Cargo.lock",m[2])
    assert "test result: ok. 1 passed; 0 failed;" in (g/"micro.log").read_text()
    assert marked(g/"micro.log","MINERAL_STOCK_MICRO",1)==[dict(
      observer_exact_a_a=True,one_real_stock_soil_debit=True,one_true_ripe_receipt=True,
      distinct_owners_and_one_same_owner_path=True,stock_w_n_closed=True)]
    assert marked(g/"setup.log","PAID_LANDING_CODEC",1)==[dict(
      ordinary_primary19=True,ordinary_paid_separate19=True,no_type29=True,no_reader_change=True)]
    rows=[]
    for c in CASES:
        s,a=(arm(raw,c,x,head,m[2]) for x in ARMS)
        assert s["start"]==a["start"] and s["initial"]==a["initial"]
        assert {k:v for k,v in s.items() if k!="mineral"}=={k:v for k,v in a.items() if k!="mineral"},(c,"observer changed measured trajectory")
        rows.append(dict(case=c,stock=s,observed=a))
        print(c,"unchanged exact state",s["state"],"real stock seeds",s["actual"],"actual ledger",a["mineral"])
    label="VALID_STOCK_ROOT_MINERAL_OBSERVER_ONLY"
    print("RECEIPT_CLASS="+label)
    out.write_text(json.dumps(dict(head=head,label=label,pairs=rows),sort_keys=True,indent=2)+"\n")
    return 0

if __name__=="__main__":sys.exit(main())
