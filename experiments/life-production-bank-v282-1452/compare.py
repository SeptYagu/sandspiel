"""Reproduce the original-cohort LIFE comparison from exact native receipts."""
from collections import Counter,defaultdict
from fractions import Fraction
from hashlib import sha256
from pathlib import Path
import json,os,re,sys
FROZEN={int(k):v for k,v in json.loads(Path(__file__).with_name("frozen.json").read_text()).items()}
P="9bf876313e0b6ec5fbd3e0f8991bc0ec3ac313ad"
D=9600
N={'Plant':25,'Mite':4,'Predator':1,'Fungus':4}
# Model design denominator, distinct from actual matched ordinary-arm lifetime.
DESIGN={'Plant':325800,'Mite':66600,'Predator':133800,'Fungus':33000}
NAMES=['spring','summer','autumn','winter']
def logged(text,mark):
    return [json.loads(l[len(mark)+1:]) for l in text.splitlines() if l.startswith(mark+" ")]
def safe_file_path(k):
    return k in {"meta.txt","run.log","scope.txt"}
def verify(p):
    seen=set()
    for row in (p/"evidence.sha256").read_text().splitlines():
        digest,k=row.split("  ",1)
        assert k not in seen and safe_file_path(k) and sha256((p/k).read_bytes()).hexdigest()==digest
        seen.add(k)
    assert seen=={"meta.txt","run.log","scope.txt"}
    assert {i.name for i in p.iterdir()}==seen|{"evidence.sha256"}

def grouped(rows):
    out=defaultdict(list)
    for r in rows:
        assert type(r["ageOff"]) is bool
        out[r["season"],r["seed"],r["ageOff"]].append(r)
    return out
def actual_ratio(n,t):
    # Lower bound of censored arm divided only by complete, observed normal.
    if n["censored"] or n["sum"]==0:return ("normal_denominator_unresolved",None)
    q=Fraction(t["sum"],n["sum"])
    label=("pass_lower_bound" if q>=Fraction(6,5) else
           "age_off_right_censored_indeterminate" if t["censored"] else "complete_fail")
    return label,q

def summary(records,cohorts):
    rows=[]
    for season in (*range(4),"pooled_observational"):
        for sp in N:
            z={}
            for age in (False,True):
                use=[r for r in records if r["species"]==sp and r["ageOff"]==age and
                     (season=="pooled_observational" or r["season"]==season)]
                assert len(use)==N[sp]*(20 if season=="pooled_observational" else 5)
                z[age]=dict(n=len(use),sum=sum(r["observed"] for r in use),censored=sum(r["censored"] for r in use),
                    endpoints=dict(sorted(Counter("RightCensored" if r["censored"] else r["finish"][1] for r in use).items())),
                    directOwnBirths=sum(r["ownBirths"] for r in use))
            s,t=z[False],z[True]
            label,ratio=actual_ratio(s,t)
            design=(5*t["sum"]>=6*DESIGN[sp]*t["n"])
            rows.append(dict(season=NAMES[season] if isinstance(season,int) else season,species=sp,
                normal=s,ageOff=t,relativeVerdict=label,observedRatioLowerBound=float(ratio) if ratio is not None else None,
                ordinaryObservedMeanDays=float(Fraction(s["sum"],s["n"]*D)),
                ageOffObservedMeanDays=float(Fraction(t["sum"],t["n"]*D)),
                designMeanDays=float(Fraction(DESIGN[sp],D)),
                designTargetDays=float(Fraction(6*DESIGN[sp],5*D)),
                designVerdict="pass_lower_bound" if design else
                    "age_off_right_censored_indeterminate" if t["censored"] else "complete_fail"))
    return rows

def main():
    inp,out=map(Path,sys.argv[1:]);head=os.environ["GITHUB_SHA"]
    assert re.fullmatch('[0-9a-f]{40}',head)
    names={f"life-bank-{s}-{b}" for s in range(4) for b in range(2)}
    assert {d.name for d in inp.iterdir()}==names
    allow=[".github/workflows/study-life-production-bank-v282-1452.yml",
       "experiments/life-production-bank-v282-1452/PREREG.md",
       "experiments/life-production-bank-v282-1452/compare.py",
       "experiments/life-production-bank-v282-1452/frozen.json",
       "experiments/life-production-bank-v282-1452/native.rs"]
    results=[];openworlds=[]; records=[]
    for s in range(4):
        for b in range(2):
            p=inp/f"life-bank-{s}-{b}";verify(p)
            assert (p/"scope.txt").read_text().splitlines()==allow
            meta=(p/"meta.txt").read_text().splitlines()
            assert meta[:4]==[head,P,str(s),str(b)] and re.fullmatch("[a-f0-9]{64}  crate/Cargo.lock",meta[4])
            tx=(p/"run.log").read_text()
            seeds=FROZEN[s][:3] if b==0 else FROZEN[s][3:]
            assert tx.count(f"LIFE_BANK_WITNESS {s} {b} {len(seeds)}")==1
            assert "test result: ok. 1 passed; 0 failed;" in tx
            op,dy,fo,cl=[grouped(logged(tx,k)) for k in
                        ("LIFE_BANK_OPEN","LIFE_BANK_DAILY","LIFE_BANK_FOUNDER","LIFE_BANK_CLOSED")]
            keys={(s,seed,age) for seed in seeds for age in (False,True)}
            assert set(op)==set(dy)==set(fo)==set(cl)==keys
            for seed in seeds:
                qa=[]
                for age in (False,True):
                    key=(s,seed,age);opened,=op[key];closed,=cl[key];days=dy[key];people=fo[key]
                    t0=s*10*D;end=t0+50*D
                    assert opened["w"]==40 and opened["h"]==26 and opened["bankEnabled"] is True
                    assert opened["start"]==t0 and opened["horizon"]==end and closed["terminal"]==end
                    assert re.fullmatch('[0-9a-f]{64}',opened["inputDigest"])
                    assert len(days)==51 and len(people)==len(opened["founders"])==sum(N.values())
                    grain=[tuple(f) for f in opened["founders"]]; known=dict(grain)
                    assert len(known)==34 and Counter(known.values())==N
                    assert sorted(known.items())==sorted((r["id"],r["species"]) for r in people)
                    for idx,d in enumerate(days):
                        assert d["day"]==idx and d["ticks"]==t0+idx*D
                        assert (d["water"],d["mineral"])==(opened["water"],opened["mineral"])
                        assert len(d["waterPhases"])==8 and sum(d["waterPhases"])==d["water"]
                        assert 0<=d["parkedSeeds"]<=d["bankEntries"]<=8192
                        assert len(d["germinationsRolling"])==2 and all(v>=0 for v in d["germinationsRolling"])
                        assert d["germinationCalendarLast"]==(d["ticks"]+D//2)//D
                        assert 0<=d["germinationCalendarLast"]-d["germinationCalendarFirst"]<=27
                        if idx:
                            assert all(a>=q for a,q in zip(d["realMeals"],days[idx-1]["realMeals"]))
                        expected=[sum(k["species"]==sp and (k["finish"] is None or k["finish"][0]>d["ticks"]) for k in people) for sp in N]
                        assert d["originalAlive"]==expected
                    assert not days[0]["parkedSeeds"] and not days[0]["bankEntries"]
                    for row in people:
                        assert row["birth"]==t0 and type(row["censored"]) is bool
                        assert row["censored"]==(row["finish"] is None)
                        if row["finish"] is None:
                            assert row["observed"]==end-t0
                        else:
                            assert row["observed"]==row["finish"][0]-t0 and 0<=row["observed"]<=end-t0
                            if age:assert row["finish"][1]!="Expired"
                        assert row["designedTicks"]>0 and row["ownBirths"]>=0
                    assert closed["grassSeedsAllParents"]==closed["grassSeedsPhysicalObserver"]
                    assert sum(r["ownBirths"] for r in people if r["species"]=="Plant")<=closed["grassSeedsAllParents"]
                    records.extend(people)
                    openworlds.append(opened)
                    qa.append((opened,days,closed))
                    results.append(dict(opening=opened,final=closed,days=days))
                ordinary,on=qa
                assert {k:v for k,v in ordinary[0].items() if k!="ageOff"}=={k:v for k,v in on[0].items() if k!="ageOff"}
                assert {k:v for k,v in ordinary[1][0].items() if k!="ageOff"}=={k:v for k,v in on[1][0].items() if k!="ageOff"}
    assert len(results)==40 and len(records)==1360 and len(openworlds)==40
    table=summary(records,openworlds)
    exposed=sum(any(q["parkedSeeds"] for q in i["days"]) for i in results)
    shared_germination_seen=sum(any(q["germinationsRolling"][1] for q in i["days"]) for i in results)
    packet=dict(head=head,scope="v282_native_mixed_one_layout_four_seasons_production_seed_bank",
        independentPairedStarts=20,founderRecords=len(records),bankSeenWorlds=exposed,
        sharedGerminationSeenWorlds=shared_germination_seen,rows=table,sources=results)
    print(f"STUDY_VALID_20_PAIRS originalFounderRecords={len(records)} bankSeenLanes={exposed} realSharedGerminationsSeenLanes={shared_germination_seen}")
    for i in table:
        print(i["season"],i["species"],i["normal"]["n"],i["ordinaryObservedMeanDays"],i["ageOffObservedMeanDays"],
              i["normal"]["censored"],i["ageOff"]["censored"],i["relativeVerdict"],i["designVerdict"])
    out.write_text(json.dumps(packet,sort_keys=True,indent=2)+"\n")

if __name__=="__main__":main()
