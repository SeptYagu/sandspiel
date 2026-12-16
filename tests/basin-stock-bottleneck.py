from collections import Counter, defaultdict
from hashlib import sha256
from pathlib import Path
import sys
import json

P='EARLY_STOCK_PREFLIGHT '
def load(p):
    return [json.JSONDecoder().raw_decode(x[len(P):])[0] for x in Path(p).read_text().splitlines() if x.startswith(P)]

def key(r):
    return tuple(r[s] for s in ('season','off','seed','quarter'))

def digest(r):
    return sha256(json.dumps(r,sort_keys=True,separators=(',',':')).encode()).hexdigest()

if sys.argv[1]=='--make-oracle':
    exact={str(key(r)):digest(r) for r in load(sys.argv[2])}
    assert len(exact)==240
    print(json.dumps(exact,sort_keys=True,indent=1))
    sys.exit()

gold=json.loads(Path(__file__).with_name('basin-stock-bottleneck-oracle.json').read_text())
records=load(sys.argv[1])
assert len(records)==len({key(r) for r in records})==len(gold)==240
groups=defaultdict(Counter); unique=defaultdict(set); seasons=defaultdict(Counter)
for r in records:
    season,off,seed,q=key(r)
    stocks=r.pop('remaining')
    assert len(stocks)==4 and 0<=stocks[2]<=stocks[0] and 0<=stocks[3]<=stocks[1]
    old=groups[off,q];sl=seasons[off,q,season]
    totals=Counter(worlds=1,wood=stocks[0],litter=stocks[1],spareWood=stocks[2],spareLitter=stocks[3],
        worldWithWood=bool(stocks[0]),worldWithLitter=bool(stocks[1]),
        worldWithSpareWood=bool(stocks[2]),worldWithSpareLitter=bool(stocks[3]))
    for f in r['founders']:
        b=f.pop('bottlenecks');assert len(b)==f['needy']
        if not b:continue
        totals['needyFounders']+=1
        totals['fragmentVisits']+=len(b)
        flags=Counter()
        for c in b:
            assert 0<=c['earthDry']<=c['earthEligible']<=c['soil']<=4
            assert 0<=c['legalSlot']<=c['air']+c['solidInert']<=4
            assert 0<=c['energy']<=74
            assert c['earthSameWaterAndMineral']<=c['earthSameWater']<=c['earthWithSpare']<=c['earthWithAny']
            flags.update({k:bool(c[k]) for k in ('air','solidInert','soil','spentLitter','legalSlot','earthEligible','earthDry',
                 'earthWithSpare','earthWithAny','earthSameWater','earthSameWaterAndMineral')})
            for idx,label in enumerate(('Wood','Litter')):
                dist=c['anyDistance'][idx];spare=c['spareDistance'][idx]
                assert (dist is not None)==bool(stocks[idx])
                assert (spare is not None)==bool(stocks[idx+2])
                if spare is not None:assert dist is not None and spare>=dist
                for n,d in [('any',dist),('spare',spare)]:
                    flags[n+label+'InReach']+=d is not None and d<=9
                    flags[n+label+'InWorld']+=d is not None
                flags['strictSlotAndSpare'+label]+=bool(c['legalSlot']) and spare is not None and spare<=9
        for k,v in flags.items():
            totals['fragment_'+k]+=v
            totals[k]+=bool(v)
            if v:unique[off,k].add((season,seed,f['id']))
    old.update(totals);sl.update(totals)
    assert digest(r)==gold[str(key(r))],key(r)
for k,g in sorted(groups.items()):
    print(json.dumps(dict(kind='snapshot',off=k[0],quarter=k[1],counts=g),sort_keys=True))
for k,g in sorted(seasons.items()):
    print(json.dumps(dict(kind='season',off=k[0],quarter=k[1],season=k[2],counts=g),sort_keys=True))
for k,u in sorted(unique.items()):
    print(json.dumps(dict(kind='unique',off=k[0],name=k[1],founders=len(u),worlds=len({p[:2] for p in u})),sort_keys=True))
