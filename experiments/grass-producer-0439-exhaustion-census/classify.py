"""Frozen original worlds and test-only grass exhaustion/nearby rewet audit."""
from collections import Counter
from hashlib import sha256
from pathlib import Path
import json,os,re,sys

D=9600
ARCH=json.loads(Path(__file__).with_name("r18-archived.json").read_bytes())
SHA=os.environ["GITHUB_SHA"]
PREFIX=("GRASS10_","GRASS11_","GRASS13_","GRASS17_","GRASS18_FOUNDER ","GRASS18_STATE ")
OUTCOMES={"Expired","Exhausted","Detached","Hazard","Temperature","LeafFall","Eaten","Overwritten","SeedSet"}
def as_json(log,key):
    prefix=key+" "
    return [json.loads(x.removeprefix(prefix)) for x in log if x.startswith(prefix)]
def nvalid(x,lo,hi):return type(x)==int and lo<=x<=hi

def examine(r,a,now):
    o=r["obs"];ident=o["id"];z=a[ident];t=z["terminal"];h=17
    assert r["end_tick"]==now and t["cause"]=="Exhausted"
    assert [o[k] for k in ("layer","mother","seed","birth","route")]==[z[k] for k in ("layer","mother","seed","birth","route")]
    assert (o["tick"],o["pos"])==(t["tick"],t["pos"])
    stage=o["stage"]
    assert stage in ("young","mature","old")
    assert nvalid(o["stored_tissue_water"],0,6) and nvalid(o["true_light"],0,255)
    assert nvalid(o["temperature"],-12,55)
    assert o["lit"]==(o["true_light"]>=35) and o["suitable"]==(3<=o["temperature"]<=42)
    assert o["energy_before"]<=o["maintenance"]
    # Lit, suitable and positive tissue water always provide at least the old
    # closed-stomata replenishment before zero-energy death.
    assert not (o["lit"] and o["suitable"] and o["stored_tissue_water"]>0)
    assert not o["same_crown_warm_soil"] or o["current_full_root_graph"]
    pos=o["pos"];warm_paths=o["watch_paths"]
    assert len({tuple(p) for p in warm_paths})==len(warm_paths)
    for bridge,tap in warm_paths:
        assert 0<=bridge<301*h and 0<=tap<301*h
        assert abs(bridge//h-pos//h)+abs(bridge%h-pos%h)==1
        if bridge!=tap:assert abs(tap//h-bridge//h)+abs(tap%h-bridge%h)==1 and tap%h>=bridge%h
    rooted_dry=o["same_crown_warm_soil"] and o["stored_tissue_water"]==0 and o["true_reachable_pore_water"]==0
    assert bool(warm_paths)==bool(rooted_dry)
    assert len(warm_paths) in (0,o["warm_paths"])
    paid=o["last_paid_by_same_owner_at_position"]
    if paid is not None:
        assert z["birth"]<=paid["tick"]<=o["tick"] and nvalid(paid["pore_before"],1,6)
        assert 0<=paid["site"]<301*h
    rew=r["rewet"];lost=r["lost"];last=r["last_sample"]
    deadline=min(now,o["tick"]+D)
    assert last is None or o["tick"]<last<=deadline
    if not warm_paths:assert rew is None and lost is None and last is None
    if lost is not None:assert lost==last and rew is None
    if rew is not None:
        assert [rew["bridge"],rew["site"]] in warm_paths
        assert rew["tick"]==last and nvalid(rew["water"],1,6) and nvalid(rew["mineral"],0,15)
        assert rew["occupant_id"]!=ident
    mild_lit=o["suitable"] and o["lit"]
    recent=paid is not None and o["tick"]-paid["tick"]<=2*D
    wet_fertile=rew is not None and rew["mineral"]>0
    one_day_readable=now>=o["tick"]+D
    status=("unwatched" if not warm_paths else "rewet" if rew is not None else
            "lost_contiguous_path" if lost is not None else
            "no_rewet_in_window" if one_day_readable else "right_censored")
    primary=rooted_dry and mild_lit and recent and wet_fertile
    return dict(identity=ident,stage=stage,layer=o["layer"],rooted_dry=rooted_dry,mild_lit=mild_lit,
        recent_same_owner_position_paid=recent,actual_local_rewet=rew is not None,rewet_status=status,
        early_rewet_quarter=rew is not None and rew["tick"]-o["tick"]<=D//4,
        actual_rewet_ticks=None if rew is None else rew["tick"]-o["tick"],primary=primary,raw=r)

def read(folder,case,g,on):
    path=folder/f"grass19-proof-{g}"/f"{case}-{on}"
    m=(path/"meta.txt").read_text().splitlines();raw=(path/"full.log").read_bytes()
    assert len(m)==7 and m[:3]==[SHA,str(case),str(on)] and m[-1]==sha256(raw).hexdigest()+"  full.log"
    assert re.fullmatch("[0-9a-f]{64}  crate/Cargo.lock",m[3])
    text=raw.decode()
    assert len(re.findall(r"^test result: ok\. 1 passed; 0 failed;",text,re.M))==1
    lines=text.splitlines()
    semantics="".join(l+"\n" for l in lines if l.startswith(PREFIX))
    a0=ARCH["world"][str(case)]
    assert sha256(semantics.encode()).hexdigest()==a0["semantic"],("archived original world no longer byte-identical",case)
    state=[l for l in lines if l.startswith("GRASS18_STATE ")]
    assert state==[a0["state"]]
    found=re.findall(r"^GRASS18_FOUNDER case=\d+ slot=\d+ actual=(\d+)$",text,re.M)
    assert len(found)==len(set(found))==100
    f0={int(x) for x in found}
    author=as_json(lines,"GRASS19_AUTHORITATIVE")
    auth={a["id"]:a for a in author}
    assert len(auth)==len(author) and {a["id"] for a in author if a["layer"]==0}==f0
    now=(37+(10 if g>=2 else 0))*D
    for a in author:
        assert a["layer"] in (0,1)
        if a["layer"]==0:assert a["mother"] is None and a["seed"] is None and a["route"]==0
        else:assert a["mother"] in f0 and a["mother"]<a["seed"]<a["id"] and a["route"] in (0,1,2)
        t=a["terminal"]
        if t:assert t["cause"] in OUTCOMES and a["birth"]<=t["tick"]<=now and 0<=t["pos"]<301*17
    n=re.findall(r"^GRASS10_DONE.*\bF1_plants=(\d+) ",text,re.M)
    assert len(n)==1 and int(n[0])==len(auth)-100
    dying={i for i,a in auth.items() if a["terminal"] and a["terminal"]["cause"]=="Exhausted"}
    rr=as_json(lines,"GRASS19_EXHAUSTION")
    if on:assert {r["obs"]["id"] for r in rr}==dying and len(rr)==len(dying)
    else:assert not rr
    deaths=[examine(x,auth,now) for x in rr]
    by_layer={k:Counter((a["terminal"] or {"cause":"alive"})["cause"] for a in author if a["layer"]==k) for k in (0,1)}
    return dict(case=case,state=state[0],causes=by_layer,actual_exhaustion=deaths,
                root_paired_owner_digest=sha256(json.dumps(author,separators=(",",":")).encode()).hexdigest()),m[3:6]

def summarize(cases,g):
    dry=Counter();n=Counter();gate=Counter();details=[]
    for c in cases:
        split=Counter()
        for d in c["actual_exhaustion"]:
            key=f'{d["layer"]}:{d["stage"]}'
            n[key]+=1
            if d["rooted_dry"]:dry[key]+=1
            if d["primary"]:gate[key]+=1;split[key]+=1
        details.append(dict(case=c["case"],mature_founder_opportunities=split["0:mature"]))
    count=gate["0:mature"];den=n["0:mature"]
    repeated=sum(x["mature_founder_opportunities"]>0 for x in details)
    holdout=sum(x["case"]>=16 and x["mature_founder_opportunities"]>0 for x in details)
    scope=den>0 and 100*count>=20*den and count>=6 and repeated>=2 and holdout>=1
    return dict(stratum=g,exhaustion=n,currently_rooted_dry=dry,
        mild_lit_recent_paid_rewet_fertile=gate,mature_adult_scope_signal=scope,cases=details)

def main():
    folder,result=map(Path,sys.argv[1:]);cases=[];groups=[];lock=None
    for g in range(4):
        p=folder/f"grass19-proof-{g}"
        r=(p/"lane.txt").read_text().splitlines()
        assert len(r)==5 and r[:2]==[SHA,str(g)]
        if lock is None:lock=r[2:]
        assert lock==r[2:]
        assert re.search(r"^test result: ok\. 1 passed; 0 failed;",(p/"micro.log").read_text(),re.M)
        s=[]
        for i in [*range(4*g,4*g+4),16+2*g,17+2*g]:
            c,key=read(folder,i,g,1);assert key==lock;s.append(c);cases.append(c)
        off,key=read(folder,g*4,g,0);assert key==lock
        assert {k:v for k,v in off.items() if k!="actual_exhaustion"}=={k:v for k,v in s[0].items() if k!="actual_exhaustion"}
        groups.append(summarize(s,g))
    assert {x["case"] for x in cases}==set(range(24))
    qualified=all(groups[g]["mature_adult_scope_signal"] for g in (1,3)) and any(
        groups[g]["mature_adult_scope_signal"] for g in (0,2))
    label="NATIVE_SHORT_DRY_STRESS_HYPOTHESIS_ONLY" if qualified else "VALID_NO_BROAD_VERIFIED_SHORT_DRY_EXHAUSTION"
    for g in groups:print(json.dumps(g,sort_keys=True))
    print("RECEIPT_CLASS="+label)
    result.write_text(json.dumps(dict(label=label,old_source=ARCH["source"],groups=groups,cases=cases),indent=2)+"\n")
    return 0 if qualified else 3

if __name__=="__main__":sys.exit(main())
