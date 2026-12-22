from collections import Counter
from pathlib import Path
import json,sys
i,o=map(Path,sys.argv[1:]);p=json.loads(i.read_bytes())
assert [a["rng"] for a in p]==[815713966,815713983] and [a["layout"] for a in p]==[0,1]
DAY=9600
out=[]
for case in p:
    b,t=case["baseline"],case["paidCadence"]
    assert b["variant"] is False and t["variant"] is True
    assert b["budget"]==t["budget"] and b["first"]==t["first"] and b["fixedParents"]==t["fixedParents"]
    by={}
    for k,x in (("baseline",b),("paidCadence",t)):
        assert x["phaseClosure"]==19200 and len(x["fixedParents"])==4 and len(set(x["fixedParents"]))==4
        all_founders=x["founderBodies"]
        f={i:(seed,birth,end) for i,seed,birth,end in all_founders}
        assert len(f)==len(all_founders) and {v[0] for v in f.values()}<=set(x["fixedParents"])
        listed=x["parentEdibleOwnDay7"];assert len(set(listed))==len(listed) and set(listed)<=set(f)
        rows=x["daily"];assert len(rows)==17
        for j,r in enumerate(rows):
            assert r[0]==x["first"]+j*DAY and r[-1]==x["budget"] and min(r[1:6])>=0
        seen=set();by_f=Counter();end={} ;roots=0;edible=0
        for q in x["direct"]:
            a=q["paid"];tick,parent,child,site,soil,e,w,soil_n,before_q,after_q=a
            assert parent in f and child>parent and child not in seen and soil==site+1
            assert f[parent][1]<tick<=x["first"]+9*DAY and e>=55 and w>=2
            assert after_q==(before_q-1 if before_q else 3) and (before_q or soil_n>0)
            if x["variant"]:assert parent not in end or tick-end[parent]>=DAY
            end[parent]=tick;seen.add(child);by_f[parent]+=1
            if q["root"]:
                r=q["root"];assert r[0]==child and r[2]>tick and r[5]-r[6]==1;roots+=1
                if q["rootedEdibleOwnDay7"]:
                    r7=q["rootedEdibleOwnDay7"]
                    assert r7[0]==r[1] and r7[1]-r[2]==7*DAY;edible+=1
            else:assert q["rootedEdibleOwnDay7"] is None
        by[k]=dict(orig=len(f),parentEdible7=len(listed),paid=len(seen),mothers=len(by_f),
            rooted=roots,rootedEdible7=edible,archives=all_founders,
            stockFoliage=sum(r[1] for r in rows[9:]),stockFungi=sum(r[2] for r in rows[9:]),stockMites=sum(r[3] for r in rows[9:]))
    a=by["baseline"];c=by["paidCadence"]
    harm=[n for n in ("stockFoliage","stockFungi","stockMites") if c[n]<a[n]-1 and 5*c[n]<4*a[n]]
    good=(a["orig"]==c["orig"]==4 and c["paid"]>a["paid"] and c["mothers"]>=2
       and c["rooted"]>a["rooted"] and c["parentEdible7"]>=a["parentEdible7"]
       and c["rootedEdible7"]>=max(1,a["rootedEdible7"]) and not harm)
    out.append(dict(layout=case["layout"],rng=case["rng"],baseline=a,paidCadence=c,harms=harm,qualified=good))
passed=all(c["qualified"] for c in out)
status="R142_NATIVE_PHYSIOLOGY_CADENCE_SCREEN_POSITIVE_NOT_FIELD" if passed else "R142_NATIVE_PAID_CADENCE_NOT_ADMITTED"
o.write_text(json.dumps(dict(status=status,cases=out,onlyExperimentalGrass=True,neverFieldOrRelease=True),indent=2,sort_keys=True)+"\n")
print(status)
sys.exit(0 if passed else 2)
