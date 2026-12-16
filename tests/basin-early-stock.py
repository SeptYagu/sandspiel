from collections import Counter, defaultdict
from pathlib import Path
import re
import sys
import json

def load(path, prefix):
    return [json.JSONDecoder().raw_decode(line[len(prefix):])[0]
            for line in Path(path).read_text().splitlines() if line.startswith(prefix)]

def key(r):
    return (r['season'],r['off'],r['seed'])

if sys.argv[1]=='--make-oracle':
    prev=[r for r in load(sys.argv[2],'BASIN_COOL_RESERVE ') if r['arm']==0]
    gold={str(key(r)):{k:r[k] for k in ('initial','half','one','two','ledger')} for r in prev}
    assert len(gold)==48
    print(json.dumps(gold,sort_keys=True,indent=1))
    sys.exit()
gold=json.loads(Path(__file__).with_name('basin-early-stock-oracle.json').read_text())
rows=load(sys.argv[1],'EARLY_STOCK_PREFLIGHT ')
assert len(rows)==240
worlds=defaultdict(dict)
for r in rows:
    k=key(r);q=r['quarter']; info=gold[str(k)]
    assert r['initial']==info['initial'] and r['half']==info['half'] and r['stock']==info['ledger']
    assert q in (4,5,6,7,8) and q not in worlds[k]
    assert re.fullmatch('[a-f0-9]{64}',r['checkpoint'])
    if q in (4,8):
        assert r['checkpoint']==info['one' if q==4 else 'two'],(k,q)
    assert len(r['founders'])==(0 if q==8 else 4)
    for f in r['founders']:
        assert bool(f['fragments'])==f['alive']
        assert 0<=f['needy']<=f['active']<=f['fragments']
        for n,p,example in zip(f['near'],f['paired'],f['example']):
            assert 0<=p<=n<=f['needy']
            assert (example is not None)==(p>0)
            if example is not None:
                assert len(set(example))==4 and min(example)>=0
    worlds[k][q]=r
assert len(worlds)==48
for k,d in worlds.items():
    assert len(d)==5
    ident=[f['id'] for f in d[4]['founders']]
    assert len(set(ident))==4 and all([f['id'] for f in d[q]['founders']]==ident for q in (5,6,7))

groups=defaultdict(Counter);unions=defaultdict(set)
for k,d in worlds.items():
    s,off,seed=k
    for q in (4,5,6,7):
        g=groups[off,s,q];fns=d[q]['founders'];g['worlds']+=1
        for f in fns:
            g['founders']+=1
            for labels in ('alive','active','needy'):
                g[labels]+=bool(f[labels])
            for j,material in enumerate(('wood','litter')):
                for leg in ('near','paired'):
                    label=material+'_'+leg
                    if f[leg][j]>0:
                        g[label]+=1
                        unions[off,label].add((s,seed,f['id']))
        for j,material in enumerate(('wood','litter')):
            g[material+'_paired_worlds']+=any(f['paired'][j] for f in fns)
for (off,s,q),r in sorted(groups.items()):
    print(json.dumps(dict(kind='snapshot',age_off=off,season=s,quarter=q,counts=r),sort_keys=True))
for (off,label),r in sorted(unions.items()):
    print(json.dumps(dict(kind='unique',age_off=off,label=label,count=len(r),worlds=len({(s,seed) for s,seed,i in r})),sort_keys=True))
