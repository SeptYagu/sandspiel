"""Verify complete archived/native support census. Gameplay never changes here."""
from collections import Counter
from hashlib import sha256
from pathlib import Path
import json, os, re, sys

HERE=Path(__file__).resolve().parent
ARCHIVED=json.loads((HERE/"r17-archived.json").read_bytes())
FINAL=ARCHIVED["frozen_seeds"]
SHA=os.environ["GITHUB_SHA"]
D=9600
FLOORS={"hard_hazard","boundary","over_unrooted_tissue","sealed_lower_face","no_floor",
        "no_rootable_floor","deep_rootable_floor","frozen_floor","dry_or_infertile_floor",
        "unstable_floor","unsafe_landing","bank_claim","safe_single_vertical_step"}
PREFIX=("GRASS10_","GRASS11_","GRASS13_","GRASS17_")

def digest(x):return sha256(x).hexdigest()
def keyval(line):return dict(re.findall(r'(\w+)=(\S+)',line))
def rows(lines,prefix):return [keyval(x) for x in lines if x.startswith(prefix+" ")]
def one(lines,prefix):
    xs=rows(lines,prefix);assert len(xs)==1,(prefix,len(xs));return xs[0]
def historic(lines):return digest(("".join(x+"\n" for x in lines if x.startswith(PREFIX))).encode())
def nums(x,names):return tuple(int(x[n]) for n in names.split())

def parse(root,group,case,on):
    result=root/f"grass18-proof-{group}"/f"{case}-{on}"
    m=(result/"meta.txt").read_text().splitlines()
    raw=(result/"full.log").read_bytes()
    assert len(m)==7 and m[:3]==[SHA,str(case),str(on)] and m[6]==digest(raw)+"  full.log"
    assert re.fullmatch(r"[0-9a-f]{64}  crate/Cargo.lock",m[3])
    lines=raw.decode().splitlines()
    assert len(re.findall(r"^test result: ok\. 1 passed; 0 failed;",raw.decode(),re.M))==1
    group_days=10 if group>=2 else 0
    assert nums(one(lines,"GRASS13_CONFIG"),"case initial_rng start_day mixed")==(
        case,FINAL[case],group_days,group%2)
    founding=rows(lines,"GRASS10_PARENT")
    assert len(founding)==100 and all(int(x["case"])==case for x in founding)
    physical=rows(lines,"GRASS18_FOUNDER")
    assert [nums(x,"case slot") for x in physical]==[(case,i) for i in range(100)]
    founders={int(x["actual"]) for x in physical}
    assert len(founders)==100
    assert [int(x["id"]) for x in founding]==[int(x["actual"]) for x in physical]
    stats=one(lines,"GRASS10_DONE")
    assert nums(stats,"case rng founders")== (case,FINAL[case],100)
    assert sum(int(d["seeds"]) for d in founding)==int(stats["seeds"])
    state=[x for x in lines if x.startswith("GRASS18_STATE ")]
    assert len(state)==1 and re.fullmatch(
        rf"GRASS18_STATE case={case} ticks={(37+group_days)*D} rng=\[\d+, \d+, \d+\] fingerprint=[0-9a-f]{{16}}",state[0])
    h=historic(lines)
    if case<16:assert h==ARCHIVED["cases"][str(case)],("historical R17 receipt changed",case,h)
    actual={}
    for a in rows(lines,"GRASS18_TERMINAL"):
        idx,parent,seed,route,tick,birth,x,y,root1=nums(a,"id mother seed route tick birth x y rooted1")
        assert idx not in actual and parent in founders and parent<seed<idx and route in (0,1,2)
        assert group_days*D<=birth<=tick<=(37+group_days)*D
        assert 0<=x<301 and 0<=y<17 and root1 in (0,1)
        actual[idx]=(parent,seed,route,tick,birth,x,y,root1)
    four=rows(lines,"GRASS17_FATE")
    assert [int(e["route"]) for e in four]==list(range(4))
    assert sum(int(e["born"]) for e in four)==int(stats["F1_plants"])
    for e in four:
        route=int(e["route"])
        end=[a for a in actual.values() if a[2]==route]
        assert len(end)==int(e["detached"]) and sum(a[-1]==0 for a in end)==int(e["detached_before_root1"])
    pos=[]
    for z in rows(lines,"GRASS18_DETACHED"):
        identity,observed_mother,s,r,t,a,o,x,y,young,eligible=nums(z,"id mother seed route tick age organs x y young eligible")
        assert o>=1 and young in (0,1) and z["floor"] in FLOORS
        assert eligible==int(bool(young and o==1 and z["floor"]=="safe_single_vertical_step"))
        mother,seed,route,tick,birth,tx,ty,root1=actual[identity]
        assert (observed_mother,s,r,t,a,x,y)==(mother,seed,route,tick,tick-birth,tx,ty)
        pos.append((identity,r,o,young,z["floor"],eligible,root1))
    if on: assert len(pos)==len({p[0] for p in pos})==len(actual),("raw terminal audit differs",case)
    else: assert not pos
    return dict(case=case,state=state[0],historic=h,closedLedger=nums(stats,"water mineral"),
            true_F0_seeds=int(stats["seeds"]),true_F1_plants=int(stats["F1_plants"]),actual=actual,
            early_detach=sum(a[-1]==0 for a in actual.values()),floors=Counter(p[4] for p in pos),
            floor_by_route={str(r):Counter(p[4] for p in pos if p[1]==r) for r in (0,1,2)},
            eligible=sum(p[5] for p in pos),eligible_early=sum(p[5] and p[6]==0 for p in pos),
            eligible_before_root1_by_route={str(r):sum(p[5] and p[6]==0 for p in pos if p[1]==r) for r in (0,1,2)},
            witness=pos),m[3:6]

def main():
    directory,out=map(Path,sys.argv[1:])
    seen=set(); groups=[];all_cases=[];environment=None
    for g in range(4):
        base=directory/f"grass18-proof-{g}"
        l=(base/"lane.txt").read_text().splitlines()
        assert l[:2]==[SHA,str(g)] and len(l)==5
        if environment is None:environment=l[2:]
        assert environment==l[2:]
        assert re.search(r"^test result: ok\. 1 passed; 0 failed;",(base/"micro.log").read_text(),re.M)
        group=[]
        for case in [*range(g*4,g*4+4),16+g*2,17+g*2]:
            info,tool=parse(directory,g,case,1)
            assert tool==environment and case not in seen
            seen.add(case);group.append(info);all_cases.append(info)
            print(case,"detached",len(info["actual"]),"pre-root1",info["early_detach"],"eligible before root1",
                info["eligible_early"],"routes",info["eligible_before_root1_by_route"],"floors",dict(info["floors"]))
        replay,environment_again=parse(directory,g,g*4,0)
        assert environment_again==environment
        for k in ("actual","state","historic","closedLedger","true_F0_seeds","true_F1_plants"):
            assert replay[k]==group[0][k],("recording perturbs native control",g,k)
        deaths=sum(x["early_detach"] for x in group);possible=sum(x["eligible_early"] for x in group)
        active=sum(x["eligible_early"]>0 for x in group)
        fresh=sum(x["case"]>=16 and x["eligible_early"]>0 for x in group)
        has_cases=deaths>0 and 100*possible>=15*deaths and active>=2 and fresh>=1
        groups.append(dict(stratum=g,early_detach=deaths,eligible=possible,active_cases=active,active_fresh=fresh,
                           prevalence_signal=has_cases))
    assert seen==set(range(24))
    qualifies=all(x["prevalence_signal"] for x in groups) and sum(x["eligible"] for x in groups)>=20
    label="NATIVE_SETTLING_PLAUSIBLE_FOR_FUTURE_PAIRED_TEST_ONLY" if qualifies else "VALID_NO_BROAD_NATURAL_SETTLING_OPPORTUNITY"
    print("RECEIPT_CLASS="+label)
    out.write_text(json.dumps(dict(label=label,archivedSource=ARCHIVED["source_sha"],groups=groups,cases=all_cases),indent=2)+"\n")
    return 0 if qualifies else 3

if __name__=="__main__":sys.exit(main())
