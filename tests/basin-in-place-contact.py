from collections import Counter, defaultdict
from hashlib import sha256
from pathlib import Path
import sys
import json

P='EARLY_STOCK_PREFLIGHT '
def digest(r):
    return sha256(json.dumps(r,sort_keys=True,separators=(',',':')).encode()).hexdigest()
records=[json.JSONDecoder().raw_decode(s[len(P):])[0] for s in Path(sys.argv[1]).read_text().splitlines() if s.startswith(P)]
gold=json.loads(Path(__file__).with_name('basin-in-place-contact-oracle.json').read_text())
seen=set(); groups=defaultdict(Counter); unique=defaultdict(set)
for r in records:
    season,off,seed,q=k=tuple(r[s] for s in ('season','off','seed','quarter'))
    assert k not in seen
    seen.add(k)
    totals=Counter(worldCheckpoints=1)
    for f in r['founders']:
        b=f['bottlenecks']
        assert len(b)==f['needy']
        if not b: continue
        flags=Counter(needy=1)
        totals['fragments']+=len(b)
        for c in b:
            (wet,dry)=c.pop('trace'); masks=c.pop('woodMasks')
            assert len(wet)==len(dry)==2 and len(masks)==8
            assert all(isinstance(v,int) and v>=0 for v in masks)
            near=c['anyDistance'][0]
            assert bool(sum(masks))==(near is not None and near<=9)
            for m,n in enumerate(masks):
                if n:
                    flags[f'borderMask{m}']+=1
                    totals[f'nearWoodMask{m}AcrossFragmentVisits']+=n
            for label,a,z in zip(('Wood','Litter'),wet,dry):
                assert a in (None,0,1,2) and z in (None,0,1,2)
                if a is not None: assert z is not None and z<=a
                assert (a==0)==(z==0)
                if a==0: flags['sameTissue'+label]+=1
                if a in (1,2): flags['wetShort'+label]+=1
                if z in (1,2) and a is None: flags['onlyIncludingDry'+label]+=1
        for label in ('Wood','Litter'):
            flags['newWet'+label]=bool(flags['wetShort'+label]) and not flags['sameTissue'+label]
            flags['newDry'+label]=bool(flags['onlyIncludingDry'+label]) and not (flags['sameTissue'+label] or flags['wetShort'+label])
        for label,v in flags.items():
            if v:
                totals[label]+=1
                unique[off,label].add((season,seed,f['id']))
    assert digest(r)==gold[str(k)],k
    for g in ((off,'all'),(off,q),(off,q,season)): groups[g].update(totals)
assert len(seen)==len(gold)==240
for k,v in groups.items(): print(json.dumps(dict(group=k,counts=v),sort_keys=True))
for (off,label),x in sorted(unique.items()): print(json.dumps(dict(off=off,kind=label,founders=len(x),worlds=len({i[:2] for i in x})),sort_keys=True))
