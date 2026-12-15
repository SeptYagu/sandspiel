from collections import Counter, defaultdict
from pathlib import Path
from statistics import mean, median
import json, random, sys

D=9600
SEEDS=[[300566902,915654443,545313384,787197896,694634291],[771088436,598359763,697365824,234250253,888132428],[952223226,818105200,937715489,305514205,582876794],[441356868,37350078,800305967,112675545,592129357]]
arms=("reference","patches")
subjects=("mites","predator")
rows=defaultdict(dict)

for line in Path(sys.argv[1]).read_text().splitlines():
    tag,j=line.split(' ',1)
    assert tag=="HABITAT_SCREEN"
    r=json.loads(j)
    p=rows[r["season"],r["seed"]]
    assert r["arm"] in arms and r["arm"] not in p
    p[r["arm"]]=r
assert set(rows)=={(s,i) for s,seeds in enumerate(SEEDS) for i in seeds}
for p in rows.values():
    assert set(p)==set(arms)
    for arm in arms:
        r=p[arm]
        assert r["ledger"]==[1440,1717]
        pop=r["population"]; dm=r["demography"]
        assert len(pop)==len(dm)==40
        for k,who in enumerate(subjects):
            founder=r[who]
            assert len(founder)==(4 if k==0 else 1)
            assert all(0 < v["ticks"]<=40*D and v["alive"]==(v["cause"] is None) for v in founder)
            assert all(not v["alive"] or v["ticks"]==40*D for v in founder)
            for d in range(40):
                counts=dm[d][k]
                alive=sum(v["ticks"]>(d+1)*D or v["alive"] for v in founder)
                assert alive+counts[3]==pop[d][k+1]
                if d:
                    assert all(counts[j]>=dm[d-1][k][j] for j in range(3))

def groups_at(horizon,who):
    d=[[] for _ in range(4)]
    for (s,seed),pair in sorted(rows.items()):
        before,after=(mean(min(v["ticks"]/D,horizon) for v in pair[arm][who]) for arm in arms)
        d[s].append(after-before)
    return d

def bootstrap(xs):
    rng=random.Random(2301334)
    trials=[mean(rng.choice(a) for a in xs for _ in a) for _ in range(10000)]
    trials.sort()
    return [trials[249],trials[9749]]

def show(label,thing):
    print(label,json.dumps(thing,sort_keys=True))

for arm in arms:
    for d in (10,20,30,40):
        vv=[pair[arm]["population"][d-1] for pair in rows.values()]
        dm=[pair[arm]["demography"][d-1] for pair in rows.values()]
        show("population",dict(arm=arm,day=d,coexist=sum(all(v) for v in vv),
             animals=[dict(zip(("born","arrived","eaten","livingNonfounders"),map(sum,zip(*(x[k] for x in dm))))) for k in range(2)]))
    for horizon in (20,40):
        for who in subjects:
            cohort=[v for p in rows.values() for v in p[arm][who]]
            d=horizon*D
            alive=[v for v in cohort if v["alive"] or v["ticks"]>d]
            dead=[v for v in cohort if v not in alive]
            show("cohort",dict(arm=arm,horizon=horizon,species=who,n=len(cohort),
                  mean=mean(min(v["ticks"],d)/D for v in cohort),alive=len(alive),deaths=Counter(v["cause"] for v in dead)))

for horizon in (20,40):
    metrics={}
    for who in subjects:
        seasons=groups_at(horizon,who)
        xs=[v for a in seasons for v in a]
        metrics[who]=dict(mean=mean(xs),median=median(xs),seasons=list(map(mean,seasons)),interval=bootstrap(seasons),
              wins=sum(x>0 for x in xs),ties=sum(x==0 for x in xs),losses=sum(x<0 for x in xs))
        show("difference",dict(horizon=horizon,species=who,**metrics[who]))
    if horizon==40:
        p,m=metrics["predator"],metrics["mites"]
        show("followup_gate",p["mean"]>=1 and sum(x>=0 for x in p["seasons"])>=3 and p["median"]>=0 and m["mean"]>=0)
