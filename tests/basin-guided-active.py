from collections import Counter, defaultdict
from hashlib import sha256
import json
from pathlib import Path
import sys

PREFIX = 'BASIN_COOL_RESERVE '
SPECIES = ['Fungus', 'Mite', 'Predator']
CHECKPOINTS = ('initial', 'half', 'one', 'two')
DAY = 9600

def load(path):
    return [json.JSONDecoder().raw_decode(line[len(PREFIX):])[0]
            for line in Path(path).read_text().splitlines() if line.startswith(PREFIX)]

def key(row):
    return tuple(row[k] for k in ('season','off','seed','arm'))

def digest(row):
    return sha256(json.dumps(row, sort_keys=True, separators=(',',':')).encode()).hexdigest()

if sys.argv[1] == '--make-oracle':
    rows = {str(key(row)):digest(row) for row in load(sys.argv[2])}
    assert len(rows) == 96
    print(json.dumps(rows, sort_keys=True, indent=1))
    sys.exit()

gold = json.loads(Path(__file__).with_name('basin-guided-active-oracle.json').read_text())
records = load(sys.argv[1])
lookup = {key(row):row for row in records}
assert len(records) == len(lookup) == 192
arms = defaultdict(list)
pairs = defaultdict(list)
for row in records:
    season, off, seed, arm = key(row)
    route = row['activeRoute']
    assert len(route) == 18 and route[:2] == [[0]*4]*2
    assert all(0 <= f <= m <= n and 0 <= g <= m for n,m,g,f in route)
    if arm < 2:
        assert all(not any(x) for x in route)
        assert digest({k:v for k,v in row.items() if k!='activeRoute'}) == gold[str(key(row))]
    else:
        other = lookup[season,off,seed,arm%2]
        assert all(row[k] == other[k] for k in CHECKPOINTS+('ledger',))
        assert row['predator']['days'][:2] == other['predator']['days'][:2]
        pairs[off,arm%2].append((other,row))
    arms[off,arm].append(row)

def members(row,species):
    return row['fungi'] if species=='Fungus' else [x for x in row['animals'] if x['species']==species]

def cohort(rows,species):
    samples = [x for r in rows for x in members(r,species)]
    counts = Counter(x['cause'] for x in samples)
    return dict(n=len(samples), ticks=sum(x['ticks'] for x in samples),
                censored=counts['censored'], causes=counts,
                observed_days=sum(x['ticks'] for x in samples)/len(samples)/DAY)

for off in (False,True):
    for arm in range(4):
        group=arms[off,arm]
        assert len(group)==24
        stats={s:cohort(group,s) for s in SPECIES}
        print(json.dumps(dict(kind='cohort',age_off=off,arm=arm,species=stats,
                         offspring=[sum(row['offspring'][i] for row in group) for i in range(3)],
                         coexist=[sum(row['coexist'][i] for row in group) for i in range(3)]),sort_keys=True))
    for relief in (0,1):
        matched = pairs[off,relief]
        assert len(matched)==24
        total = Counter()
        for ct,tr in matched:
            for i,name in enumerate(('attempted','steps','grass','founderSteps')):
                m = sum(d[i] for d in tr['activeRoute'])
                total[name]+=m
                total[name+'Worlds']+=bool(m)
            founder_ct, founder_tr = members(ct,'Predator')[0], members(tr,'Predator')[0]
            assert founder_ct['id']==founder_tr['id']
            total['predatorLonger']+=founder_tr['ticks']>founder_ct['ticks']
            total['predatorShorter']+=founder_tr['ticks']<founder_ct['ticks']
            end=min(founder_ct['ticks'],founder_tr['ticks'])//DAY
            if end<=2:continue
            total['matchedWorlds']+=1
            total['matchedDays']+=end-2
            for r,label in ((ct,'control'),(tr,'directed')):
                window=r['predator']['days'][2:end]
                total[label+'Meals']+=sum(d[9] for d in window)
                total[label+'HungryDistant']+=sum(d[5] for d in window)
            total['matchedDirectedSteps']+=sum(d[3] for d in tr['activeRoute'][2:end])
        print(json.dumps(dict(kind='paired',age_off=off,upkeep_relief=bool(relief),paired=total),sort_keys=True))
