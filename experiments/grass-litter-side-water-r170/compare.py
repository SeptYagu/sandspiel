import json,sys,os,collections
from pathlib import Path
from hashlib import sha256
D=9600
E,OUT=map(Path,sys.argv[1:]);CASES=('g300-s','w300-u','g450-a','w450-w')
sha=lambda b:sha256(b).hexdigest()
def load(label,arm):
    p=E/f'r170-{label}-{arm}'
    h={}
    for line in (p/'evidence.sha256').read_text().splitlines():
        s,k=line.split('  ./')
        assert k not in h and '/' not in k and s==sha((p/k).read_bytes())
        h[k]=s
    assert set(h)=={f.name for f in p.iterdir() if f.is_file()}-{'evidence.sha256'}
    assert h['Cargo.lock']=='d9da96469540b2ca4a8849c567ef226e497addfd6c091976cdddef195b525dff'
    assert (p/'rustc.txt').read_text().strip()=='rustc 1.100.1 (20ddd0171 2026-11-25)'
    assert (p/'source').read_text().splitlines()[0]==os.environ['GITHUB_SHA']
    native=json.loads((p/'native.json').read_bytes())
    assert native['case']==label and native['arm']==arm and native['normalAge']
    assert json.loads((p/'opening.json').read_bytes())==native['opening']
    return native
report=[]
for label in CASES:
    o,n=[load(label,a) for a in ('off','on')]
    assert o['truePhysicalWitnesses'] is None
    assert {k:v for k,v in o.items() if k not in ('arm','truePhysicalWitnesses')}=={k:v for k,v in n.items() if k not in ('arm','truePhysicalWitnesses')}
    start=n['opening']['openingTick'];sz=n['opening']['n']
    assert len(n['days'])==43 and all(d[0]==i and d[1]==start+i*D and [sum(d[3]),sum(d[4])]==n['budget'] for i,d in enumerate(n['days']))
    ledger=n['trueDirectNewSeeds'];seen=set();mothers=set();eligible=set();fate=collections.Counter()
    watches=n['truePhysicalWitnesses'];detail=[];phases=0
    for x in watches:
        row=x['grain'];first=x['first'];last=x['last'];a=x['initialContact'];seed=row['seed'];ready=x['realStockFirstReady']; end=row['end']
        assert str(seed) in ledger and ledger[str(seed)]==row and seed not in seen
        seen.add(seed)
        assert row['mother']<seed and row['originalParentSeed']<row['mother'] and row['originalParentSeed'] in n['roster']
        assert start<=row['born']<=start+28*D and row['born']<=first<=last<=start+42*D
        if end is not None:assert last<=end[0]
        assert a['seed']==seed and a['tick']==first and x['actualVisits']>0
        assert a['seedCell']+1==a['litterCell'] and abs(a['donorSide']-a['litterCell'])==sz
        assert all(0<=a[k]<sz*sz for k in ('seedCell','litterCell','donorSide'))
        assert 0<a['litterCell']%sz<sz-1
        if ready is not None:assert row['born']<=ready<=(end[0] if end else start+42*D)
        assert a['oldDonorTemp']>0 and a['litterTemp']>0 and a['litterW']==0 and a['litterN']>0 and a['donorW']>=2
        assert a['floor'][0] in (1,13,22,23) and (a['floor'][1]<2 or a['floor'][2]<=0)
        phases+=x['actualVisits']
        if first-row['born']<=7*D and (ready is None or first<ready):
            eligible.add(seed);mothers.add(row['mother'])
            fate[end[1] if end is not None else 'alive/censored']+=1
            detail.append(x)
    report.append(dict(case=label,board=sz,trueSeedDenominator=len(ledger),actualDistinctShadowGrains=len(seen),
       actualWitnessedVisits=phases,first7Independent=len(eligible),first7Mothers=len(mothers),fates=dict(fate),
       passesThisWorld=len(eligible)>=8 and len(mothers)>=5,earlyContacts=detail))
wins=[r for r in report if r['passesThisWorld']]
qualify=len(wins)>=3 and {r['board'] for r in wins}=={300,450}
out=dict(status='R170_WARRANTS_CAUSAL_GUARD_ONLY' if qualify else 'R170_NO_WIDESPREAD_ACTUAL_WICK_WINDOW',
   noTreatment=True,noProductionChange=True,observerPairExact=True,witnessesNotBirths=True,report=report)
OUT.write_text(json.dumps(out,sort_keys=True,indent=2)+'\n')
print(out['status'])
# A valid measured negative remains exactly identified, not a build/compare error.
sys.exit(0 if qualify else 2)
