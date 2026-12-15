"""Compare founder outcome pairs without pooling seasons or habitats."""
import hashlib,json,sys
from collections import Counter
from pathlib import Path
def read(path,marker):
    return [json.JSONDecoder().raw_decode(l.split(marker,1)[1])[0] for l in Path(path).read_text().splitlines() if marker in l]
fields=('habitat','season','seed','arm','id','ticks','outcome','censored','parts')
rows=read(sys.argv[1],'FUNGUS_RELAXED ')
assert len(rows)==960
sig=lambda r:tuple(r[k] for k in fields)
base=[sig(r) for r in rows if r['arm']<2]
assert len(base)==320
assert hashlib.sha256(json.dumps(sorted(base),separators=(',',':')).encode()).hexdigest()=='6c97b94733758ad54596acf540001634f0a16559747a4fae43f013bc229d06eb'
group={}
for r in rows:
    k=sig(r)[:5]
    assert k not in group
    assert 0<=r['ticks']<=14*9600
    assert r['censored']==(r['outcome']=='censored')
    if r['censored']:assert r['ticks']==14*9600
    assert (r['exposure'] is None)==(r['arm']<2)
    if r['exposure'] is not None:
        assert isinstance(r['exposure'],int) and r['exposure']>=0
    group[k]=r
seeds=(16,31,73,127,191)
for h in range(2):
 for s in range(4):
    arms=[[] for _ in range(6)]
    for seed in seeds:
        ids={i for hh,ss,sd,a,i in group if (hh,ss,sd,a)==(h,s,seed,0)}
        assert len(ids)==4
        for a in range(6):
            arms[a].extend(group[h,s,seed,a,i] for i in sorted(ids))
    for a in arms:assert len(a)==20
    ts=[sum(r['ticks'] for r in a) for a in arms]
    cs=[sum(r['censored'] for r in a) for a in arms]
    compare=lambda a,b:dict(earlier=sum(x['ticks']<y['ticks'] for x,y in zip(a,b)),
        later=sum(x['ticks']>y['ticks'] for x,y in zip(a,b)),same=sum(x['ticks']==y['ticks'] for x,y in zip(a,b)))
    def status(n,off):
        if cs[n] or not ts[n]:return 'normal denominator unresolved'
        if ts[off]>=20*39600 and 5*ts[off]>=6*ts[n]:return 'design and relative lower bound met in subgroup'
        return 'right-censored lower bound unresolved' if cs[off] else 'below at least one gate'
    print(json.dumps(dict(habitat=h,season=s,days=[t/(20*9600) for t in ts],censored=cs,
        outcomes=[dict(Counter(r['outcome'] for r in a)) for a in arms],limits=[status(0,1),status(2,3),status(4,5)],
        contrasts=[compare(arms[a],arms[a%2]) for a in range(2,6)],
        exposed=[sum(r['exposure']>0 for r in a) for a in arms[2:]],
        relaxed_steps=[sum(r['exposure'] for r in a) for a in arms[2:]]),sort_keys=True))
