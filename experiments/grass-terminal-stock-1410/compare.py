"""Stock-only maturity envelope. No second seeds exist in either lane."""
import json,os,sys
from collections import Counter
from hashlib import sha256
from pathlib import Path
SHA=os.environ["GITHUB_SHA"];P="5e62d7b3daf299836c3140e0040eff2e1e09ad19"
D=9600;CASES=(0,1,4,5,14,15)
A=json.loads(Path(__file__).with_name("archived-r33b.json").read_text())["rows"]
def dg(x):return sha256(json.dumps(x,sort_keys=True,separators=(",",":")).encode()).hexdigest()
def log(path,k,n):
    out=[json.loads(v[len(k)+1:]) for v in path.read_text().splitlines() if v.startswith(k+" ")]
    assert len(out)==n,(path,k,len(out),n)
    return out
def load(root,c,mode):
    case=f"f0-{c}"; d=root/f"terminal-{case}"; p=d/f"{mode}.log"
    meta=(d/"meta.txt").read_text().splitlines()
    assert meta[:3]==[SHA,P,case] and len(meta)==7
    assert "test result: ok. 1 passed; 0 failed;" in (d/"micro.log").read_text()
    assert "test result: ok. 1 passed; 0 failed;" in p.read_text()
    assert log(p,"TERM_MODE",1)==[mode]
    t0=({5:10,14:10,15:20}.get(c,0))*D
    hd,=log(p,"GRF_START",1)
    assert (hd["label"],hd["start"],hd["end"],hd["days"],hd["initial_seeds"])==(case,t0,t0+37*D,37,0)
    days=log(p,"GRF_DAY",37); ledger=log(p,"GRF_LEDGER",38); late=log(p,"TERM_DAILY",38)
    assert [r["day"] for r in ledger]==[r["day"] for r in late]==list(range(38))
    assert all((r["tick"],r["water"],r["mineral"])==(t0+r["day"]*D,hd["water"],hd["mineral"]) for r in ledger)
    assert all(r["tick"]==t0+r["day"]*D for r in late)
    life,=log(p,"TERM_F0_LIFE",1);assert len(life)==100 and days[-1]["live_founders"]==0
    expected,=log(p,"GRF_EXPECTED",1);n,=log(p,"GRF_FATE_COUNT",1);rows=log(p,"GRF_FATE",n)
    assert expected==[sum(s["generation"]==x for s in rows) for x in (1,2)] and expected[0]==days[-1]["F0_seeds"]
    assert len({s["seed"] for s in rows})==n
    nb,=log(p,"TERM_COUNT",1);ev=log(p,"TERM_HEAD",nb)
    if mode=="off":assert not ev
    state=(d/f"{mode}.state").read_text().split()[0]
    if case in A:
        data=A[case]
        assert (state,dg(days),dg(rows),expected[0])==(data["state"],data["days"],data["fates"],data["direct"])
        if mode=="on":assert nb==data["terminals"]
    return dict(hd=hd,days=days,ledger=ledger,late=late,life=life,expected=expected,fates=rows,state=state,events=ev)
def bucket(c,raw):
    t0=raw["hd"]["start"];fates={o["seed"]:o for o in raw["fates"] if o["generation"]==1}
    count=Counter(); choices=Counter();byMother=set();samples=[];seen=set()
    for e in raw["events"]:
        seed=e["seed"];assert seed not in seen;seen.add(seed)
        our=fates[seed];assert (e["parent"],e["parent_birth"],e["tick"])==(our["mother"],t0,our["emitted"])
        assert t0<=e["tick"]<=raw["hd"]["end"] and e["stamp"]!=0
        e0,w,n=e["post"];assert 12<=e0==min(e["post_vigor"],30)<=30 and 0<=w<=6 and 0<=n<=14
        assert 0<=e["pre"][0]<=100 and 0<=e["pre"][1]<=6 and 0<=e["pre"][2]<=14
        pos=e["at"];assert 0<pos%17<16 and 0<=pos//17<301
        x=pos//17
        assert [q["at"] for q in e["exits"]]==([pos-17] if x>0 else [])+([pos+17] if x+1<301 else [])
        for q in e["exits"]:
            assert q["below"]==q["at"]+1
            okay=q["dest"]=="Empty" and not q["banked"] and not q["lower_banked"] and (
                q["lower"] in ("Empty","Fungus") or q["lower"] in ("Soil","Organic") and q["lower_temp"]>0)
            assert okay==q["escape"]
            if okay:
                choices["downward_air_or_fungus" if q["lower"] in ("Empty","Fungus") else "warm_soil_or_litter"]+=1
                if q["lower_water"] and q["lower_mineral"]:choices["warm_initially_fertile_bed"]+=1
        maxkids=min(2,(e0-12)//6,n,sum(x["escape"] for x in e["exits"]))
        assert maxkids==e["estimated_extras"] and 0<=maxkids<=2
        count[f"capacity_{maxkids}"]+=1
        count["zero_mineral"]+=n==0
        count["energy_below_18"]+=e0<18
        count["no_lateral_escape"]+=not any(q["escape"] for q in e["exits"])
        count["same_parent_stalk"]+=e["own_stalk"];count["terminal_was_last_part"]+=e["last_part"]
        kid=our["child"]
        if maxkids:
            byMother.add(e["parent"])
            count["payable_heads"]+=1
            count["payable_max_extras"]+=maxkids
            count["payable_primary_germinated"]+=kid is not None
            if kid:
                s=kid["samples"]
                count["payable_primary_age7_sampled"]+=s["age7_sample"] is not None
                count["payable_primary_age7_edible"]+=s["age7_edible"] is True
                count["payable_primary_age7_rooted"]+=s["age7_rooted"] is True
        samples.append({"head":e,"actual_primary":kid,"seed_end":our["seed_end"]})
    return dict(case=c,original_direct=raw["expected"][0],actual_terminal=len(samples),counts=dict(count),
        distinct_payable_mothers=len(byMother),exits=dict(choices),stock_state=raw["state"],records=samples)
def main():
    root,out=map(Path,sys.argv[1:]);w=[]
    for c in CASES:
        a,b=(load(root,c,k) for k in ("on","off"))
        assert {k:v for k,v in a.items() if k!="events"}=={k:v for k,v in b.items() if k!="events"}
        w.append(bucket(c,a))
    def relevant(x):
        q=x["counts"]
        return q.get("payable_heads",0)>=30 and x["distinct_payable_mothers"]>=10 and (
            q.get("payable_primary_germinated",0)>=5 and q.get("payable_primary_age7_edible",0)>=1)
    passed=[r["case"] for r in w if relevant(r)]
    pass_scope=14 in passed and 15 in passed and any(c in passed for c in (4,5))
    label="VALID_NATURAL_TERMINAL_ENVELOPE_REVIEW_ONLY" if pass_scope else "VALID_TERMINAL_PAYMENT_OR_VIABILITY_TOO_SPARSE"
    for r in w:print("f0",r["case"],"real direct",r["original_direct"],"real head",r["actual_terminal"],r["counts"],
        "distinct payable mothers",r["distinct_payable_mothers"],"real escape",r["exits"])
    print("RECEIPT_CLASS="+label,"paid_envelope_cases",passed,"actual_new_extra_births",0)
    out.write_text(json.dumps(dict(label=label,passed=passed,actual_new_extra_births=0,worlds=w),indent=2)+"\n")
    return 0 if pass_scope else 3
if __name__=="__main__":sys.exit(main())
