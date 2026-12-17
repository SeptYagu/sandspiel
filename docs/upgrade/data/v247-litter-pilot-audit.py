import collections, csv, json, pathlib, statistics, sys

actual_sha = sys.argv[1]
base = pathlib.Path(sys.argv[2])
rows={}
for f in base.glob('**/worlds.jsonl'):
    assert (f.parent/'source.txt').read_text().strip() == actual_sha
    import hashlib
    digests=dict((name,dig) for dig,name in (line.split() for line in (f.parent/'sha256.txt').read_text().splitlines()))
    for name in ('source.txt','worlds.jsonl'):
        assert hashlib.sha256((f.parent/name).read_bytes()).hexdigest()==digests['proof/'+name]
    for line in f.read_text().splitlines():
        r=json.loads(line)
        key=(r["season"], r["fungi"], r["seed"], r["noExpiry"])
        assert key not in rows
        rows[key]=r
seeds=[[16,73,191,1,2],[3,4,5,6,7],[8,9,10,11,12],[13,14,15,17,18]]
assert set(rows)=={(season,fungi,seed,a) for season,ss in enumerate(seeds) for seed in ss for fungi in (False,True) for a in (False,True)}
known_summer={3:6.66,4:2.60,5:2.60,6:2.46,7:2.53}
for seed,ref in known_summer.items():
    trial=rows[(1,False,seed,True)]
    founders=trial["control"][0]["founders"]
    assert len(founders)==1 and founders[0][1]=="Exhausted"
    assert round(founders[0][0]/trial["dayTicks"],2)==ref
groups=collections.defaultdict(list)
with open("v247-litter-pilot-paired.csv","w",newline="") as out:
    w=csv.writer(out)
    w.writerow(["season", "fungi", "seed", "noExpiry", "species", "bites", "founders", "beforeDays", "afterDays", "beforeCensored", "afterCensored", "offspringBefore", "offspringAfter"])
    for key,r in sorted(rows.items()):
        if not r["bites"]:
            assert r["controlDailyHash"]==r["variantDailyHash"]
        for a,b in zip(r["control"],r["variant"],strict=True):
            name=a["species"]
            assert name==b["species"]
            n=len(a["founders"])
            assert n==len(b["founders"])
            if not n: continue
            days = [[t/r["dayTicks"] for t,c in q["founders"]] for q in (a,b)]
            d0,d1=map(statistics.mean,days)
            c0,c1=[sum(c is None for t,c in q["founders"]) for q in (a,b)]
            group=(*key[:2],key[3],name)
            groups[group].append((r["bites"],d0,d1,c0,c1,a["offspring"],b["offspring"]))
            w.writerow([*key,name,r["bites"],n,d0,d1,c0,c1,a["offspring"],b["offspring"]])
for k,g in sorted(groups.items()):
    def mean(i):return statistics.mean(e[i] for e in g)
    print(k,"activation",sum(e[0]>0 for e in g),"mean-days",round(mean(1),4),round(mean(2),4),
          "paired ++/--",sum(e[2]>e[1] for e in g),sum(e[2]<e[1] for e in g),
          "censored",sum(e[3] for e in g),sum(e[4] for e in g),
          "offspring",sum(e[5] for e in g),sum(e[6] for e in g))
