"""Replay verification and descriptive stage attribution; no treatment or release."""
import json, re, os, sys
from hashlib import sha256
from pathlib import Path
from collections import Counter
from fractions import Fraction
HERE=Path(__file__)
F=json.loads(HERE.with_name("archived-f0.json").read_text())["rows"]
M=json.loads(HERE.with_name("archived-meadow.json").read_text())["rows"]
SHA=os.environ["GITHUB_SHA"];P="5e62d7b3daf299836c3140e0040eff2e1e09ad19";D=9600;Q=D//8
CASES={"f0-0":"plain founders","f0-1":"plain founders","f0-4":"mixed founders","f0-5":"mixed founders",
       "m300-h1":"300 stock meadow","m300-f1":"300 stock meadow","m450-h1":"450 stock meadow","m450-f1":"450 stock meadow"}
OFF={"f0-4","m300-h1","m300-f1","m450-h1","m450-f1","m300-n1","m300-n2","m450-n1","m450-n2"}
def items(f,key,n):
    a=[json.loads(s[len(key)+1:]) for s in f.read_text().splitlines() if s.startswith(key+" ")]
    assert len(a)==n,(f,key,len(a))
    return a
def dg(a):
    return sha256(json.dumps(a,sort_keys=True,separators=(",",":")).encode()).hexdigest()
def load(root,label):
    path=root/f"grass-full-fate-{label}"
    m=(path/"meta.txt").read_text().splitlines()
    assert len(m)==7 and m[:3]==[SHA,P,label]
    assert re.fullmatch(r"[0-9a-f]{64}  crate/Cargo.lock",m[3])
    assert re.search(r"^test result: ok\. 1 passed; 0 failed;",(path/"micro.log").read_text(),re.M)
    meadow=label.startswith("m");days=35 if meadow else 37
    if meadow:
        n=int(label[1:4]); child=label[5:]; fresh=child in ("n1","n2")
        seed=(f"grass-support-opening-stock-20261220-{n}-{child}" if fresh else
            "world02-closed-shelves-holdout-01" if child=="h1" else "world02-fertile-fresh-01")
        habitat="wetland" if child=="n2" else "grassland"
        start=0
        setup,=items(path/"setup.log","GRF_MAP_SETUP",1)
        assert (setup["size"],setup["seed"],setup["habitat"],setup["fresh"])==(n,seed,habitat,fresh)
        assert 0<=setup["rngSeed"]<2**32
        assert all(re.fullmatch(r"[a-f0-9]{64}",setup[k]) for k in ("cells","heat"))
        base=None if fresh else M[f"{n}:{seed}"]
        if base:
            assert (setup["cells"],setup["heat"],setup["rngSeed"])==(base["cells"],base["heat"],base["rngSeed"])
    else:
        base=F[label[3:]];start=10*D if label=="f0-5" else 0
    on=None; states={}; headers={}; expected={}; days_by={}; ledger_by={}
    for mode in (("on","off") if label in OFF else ("on",)):
        log=path/f"{mode}.log"
        assert re.search(r"^test result: ok\. 1 passed; 0 failed;",log.read_text(),re.M)
        st,=items(log,"GRF_START",1);headers[mode]=st
        assert (st["label"],st["mode"],st["days"],st["start"],st["end"])==(label,mode,days,start,start+days*D)
        daily=items(log,"GRF_DAY",36 if meadow else 37)
        assert [v["day"] for v in daily]==list(range(0 if meadow else 1,days+1))
        if base:assert dg(daily)==base["daily"],(label,mode,"stock reference diverged")
        days_by[mode]=daily
        if meadow:
            assert all(v["tick"]==v["day"]*D and v["water"]==st["water"] and v["mineral"]==st["mineral"] for v in daily)
            assert (st["initial_seeds"],st["water"],st["mineral"])==(setup["seeds"],setup["water"],setup["mineral"])
        else:assert daily[-1]==base["final"] and st["initial_seeds"]==0
        ledger=items(log,"GRF_LEDGER",days+1)
        assert [z["day"] for z in ledger]==list(range(days+1))
        assert all(z["tick"]==start+z["day"]*D and (z["water"],z["mineral"])==(st["water"],st["mineral"]) for z in ledger)
        ledger_by[mode]=ledger
        counts,=items(log,"GRF_EXPECTED",1)
        assert len(counts)==2 and all(type(v) is int and v>=0 for v in counts)
        if meadow:assert counts[0]==0 and 0<=counts[1]<=daily[-1]["true_new_family_seeds"]
        else:assert counts[0]==daily[-1]["F0_seeds"]
        expected[mode]=counts
        count,=items(log,"GRF_FATE_COUNT",1)
        assert type(count) is int and count>=0
        a=items(log,"GRF_FATE",count)
        if mode=="on":
            assert [sum(v["generation"]==g for v in a) for g in (1,2)]==counts
            on=a
        else:assert a==[]
        h=(path/f"{mode}.state").read_text().split()
        assert len(h)==2 and h[1]=="-" and re.fullmatch("[a-f0-9]{64}",h[0])
        states[mode]=h[0]
    if label in OFF:
        assert states["on"]==states["off"] and expected["on"]==expected["off"],(label,"observer altered final stock state")
        assert headers["on"]==dict(headers["off"],mode="on")
        assert days_by["on"]==days_by["off"] and ledger_by["on"]==ledger_by["off"]
    assert on is not None
    assert len({v["seed"] for v in on})==len(on)
    assert len({v["child"]["owner"] for v in on if v["child"]})==sum(v["child"] is not None for v in on)
    if not meadow:assert sum(v["generation"]==1 for v in on)==base["final"]["F0_seeds"]
    by_seed={v["seed"]:v for v in on}
    for row in on:
        assert row["generation"] in ((2,) if meadow else (1,2))
        assert 0<=row["mother"]<row["seed"] and start<=row["emitted"]<=row["last"]==start+days*D
        se=row["seed_end"];ch=row["child"]
        assert row["seed_alive_at_end"]==(se is None)
        assert (ch is not None)==(se is not None and se[1]=="Germinated")
        if se:assert row["emitted"]<=se[0]<=row["last"]
        if not ch:continue
        assert row["seed"]<ch["owner"] and ch["birth"]==se[0]
        end=ch["end"];t=ch["samples"]
        assert ch["alive_at_end"]==(end is None)
        if end:assert ch["birth"]<=end[0]<=row["last"]
        for field in ("first_alive_sample","last_alive_sample","first_root","root_1d","first_edible","edible_1d","last_root","last_edible"):
            if t[field] is not None:
                assert (t[field]-start)%Q==0 and ch["birth"]<=t[field]<=row["last"]
                if end:assert t[field]<=end[0]
        for a,b,count in (("first_root","root_1d","root_samples"),("first_edible","edible_1d","edible_samples")):
            assert (t[count]>0)==(t[a] is not None)
            if t[b] is not None:assert t[a]+D<=t[b] and t[count]>=9
        if t["first_edible"] is not None:assert t["first_root"]<=t["first_edible"]
        z=t["age7_sample"]
        if z is not None:
            assert ch["birth"]+7*D<=z<ch["birth"]+7*D+Q and z<=row["last"]
            assert t["age7_alive"]==(not end or end[0]>z)
            assert not t["age7_edible"] or t["age7_rooted"]
            assert not t["age7_rooted"] or t["age7_alive"]
        else:assert row["last"]<ch["birth"]+7*D or row["last"]<((ch["birth"]+7*D+Q-1)//Q)*Q
        if ch["next_seed"]:
            stamp,sid=ch["next_seed"]
            assert ch["owner"]<sid and ch["birth"]<=stamp<=row["last"]
            if end:assert stamp<=end[0]
            if row["generation"]==1:
                assert by_seed[sid]["mother"]==ch["owner"] and by_seed[sid]["emitted"]==stamp and by_seed[sid]["generation"]==2
    return dict(label=label,headers=headers,states=states,expected_direct_emissions=expected,stock_daily=daily,rows=on,tool=m[3:])
def table(rows):
    stages={k:[0,0] for k in ("seed_to_germ7","germ_to_root7","root_to_edible7","edible_to_next14")}
    per={k:Counter() for k in stages};earlynext=0;alive7=Counter(); seedend=Counter(); deaths=Counter()
    def window(key,begin,duration,event,last,death,approx=False):
        if begin is None:return
        deadline=begin+D*duration
        # A sampled milestone may only be known by the first full-grid
        # read after a boundary: keep a common, complete Q tick opportunity.
        if approx:deadline=((deadline+Q-1)//Q)*Q
        if last<deadline:return
        stages[key][0]+=1
        if event is not None and event<=deadline:stages[key][1]+=1
        elif death is not None and death[0]<=deadline:per[key][death[1]]+=1
        else:per[key]["no_event_still_alive_at_horizon"]+=1
    for s in rows:
        ch=s["child"]; se=s["seed_end"];L=s["last"]
        seedend[se[1] if se else "alive_at_end"]+=1
        window("seed_to_germ7",s["emitted"],7,ch["birth"] if ch else None,L,se)
        if not ch:continue
        t=ch["samples"];birth=ch["birth"];end=ch["end"];next_seed=ch["next_seed"]
        if end:
            if t["first_root"] is None:period="before_first_observed_root"
            elif t["root_1d"] is None:period="before_root_1d"
            elif t["edible_1d"] is None:period="before_edible_1d"
            else:period="after_edible_1d"
            deaths[period+":"+end[1]]+=1
        if t["age7_sample"] is not None:
            alive7["followed"]+=1
            for a in ("alive","rooted","edible"):
                alive7[a]+=int(t["age7_"+a])
        elif end:alive7["death_known_but_full_horizon_unobserved"]+=1
        else:alive7["right_censored_alive"]+=1
        next_tick=next_seed[0] if next_seed else None
        if next_tick is not None and (t["edible_1d"] is None or next_tick<t["edible_1d"]):earlynext+=1
        window("germ_to_root7",birth,7,t["root_1d"],L,end,True)
        window("root_to_edible7",t["root_1d"],7,t["edible_1d"],L,end,True)
        window("edible_to_next14",t["edible_1d"],14,next_tick,L,end)
    return {"emitted":len(rows),"germinated":sum(r["child"] is not None for r in rows),
            "stages":stages,"failure_causes":per,"seed_terminal":seedend,
            "plant_terminal_when":deaths,"at_age7":alive7,"next_seed_before_edible_1d":earlynext}
def rank(q):
    rates=sorted(((Fraction(n-x,n) if n>=20 else -1,k) for k,(n,x) in q["stages"].items()),reverse=True)
    # At least two observable stage comparisons with >=20 denominator,
    # a majority miss plus 20-point separation. Entirely descriptive.
    return rates[0][1] if rates[1][0]>=0 and rates[0][0]>=Fraction(1,2) and rates[0][0]-rates[1][0]>=Fraction(1,5) else None
def main():
    raw,output=map(Path,sys.argv[1:])
    worlds=[];groups={}; tools=None
    for label,stratum in CASES.items():
        r=load(raw,label)
        if tools is None:tools=r["tool"]
        assert r["tool"]==tools
        gen=1 if label.startswith("f0-") else 2
        r["by_generation"]={i:table([v for v in r["rows"] if v["generation"]==i]) for i in (1,2)}
        hist=r["by_generation"][gen];hint=rank(hist)
        groups.setdefault(stratum,[]).append(hint)
        print(label,stratum,"primary generation",gen,"emitted/germinated",hist["emitted"],hist["germinated"],
              "independently observed at age+7",hist["at_age7"],"sequential stages",hist["stages"],"conditional lead",hint)
        worlds.append(r)
    gate={g:rs[0] for g,rs in groups.items() if len(rs)==2 and rs[0] is not None and rs[0]==rs[1]}
    label="VALID_STOCK_REPEATED_STAGE_SIGNAL_NOT_RELEASE" if gate else "VALID_STOCK_NO_REPEATED_STAGE_RANKING"
    print("RECEIPT_CLASS="+label)
    output.write_text(json.dumps({"label":label,"replicated_stage":gate,"tools":tools,"worlds":worlds},indent=2)+"\n")
    return 0 if gate else 3
if __name__=="__main__":sys.exit(main())

