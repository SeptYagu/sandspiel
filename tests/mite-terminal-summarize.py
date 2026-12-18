import json,sys
from pathlib import Path
from collections import Counter,defaultdict
from statistics import median
oracle=json.loads(Path('tests/mite-terminal-v254-oracle.json').read_text())
rows=[json.loads(l) for l in Path(sys.argv[1]).read_text().splitlines()]
assert len(rows)==5
stats=defaultdict(list)
for r in rows:
    key=f"{r['season']}-{r['seed']}-{int(r['off'])}"
    assert [r['initial'],r['final']]==oracle[key],key
    assert len(r['founders'])==4 and len({f['id'] for f in r['founders']})==4
    for f in r['founders']:
        age=f['age'];end=f['cause'] or 'Alive10';tail=f['last']
        assert tail and 0<=age-tail[-1][0]<=120,(key,f)
        assert all(0<=age-s[0]<=9817 for s in tail)
        low=[s for s in tail if s[1]<=20]
        base={'seed':r['seed'],'id':f['id'],'days':round(age/9600,4),'cause':end,'samples':len(low),
            'adj_food':sum(s[7]>0 for s in low),'sensed_food':sum(s[9]<=4 for s in low),
            'hydrated':sum(s[2]>0 for s in low),'pred_near':sum(s[10]>0 for s in low),
            'other_mite':sum(s[11]>0 for s in low)}
        stats[end].append(base)
        print(json.dumps(base,sort_keys=True))
    print('MATCH',key)
for why,b in sorted(stats.items()):
    print('SUMMARY',why,json.dumps({'founders':len(b),'medianDays':median(x['days'] for x in b),
        **{k:sum(x[k] for x in b) for k in ['samples','adj_food','sensed_food','hydrated','pred_near','other_mite']}},sort_keys=True))
