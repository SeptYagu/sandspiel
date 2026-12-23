from collections import Counter
from hashlib import sha256
from pathlib import Path
import json,os,statistics,sys

DAY=9600
cases=('lake-s','grass-u')
arms=('default','holdout')
expect={f'r210-world-{c}-{a}' for c in cases for a in arms}
root=Path(sys.argv[1])
dest=Path(sys.argv[2])
assert {q.name for q in root.iterdir()}==expect
sha=lambda b:sha256(b).hexdigest()

def monotone(xs):
    return all(a<=b for a,b in zip(xs,xs[1:]))

def verified(c,a):
    p=root/f'r210-world-{c}-{a}'
    hashes={}
    for line in (p/'evidence.sha256').read_text().splitlines():
        h,k=line.split('  ./',1)
        assert k not in hashes and Path(k).name==k and sha((p/k).read_bytes())==h
        hashes[k]=h
    assert set(hashes)=={'Cargo.lock','allow','source','rustc.txt','native.log','opening.json','native.json'}
    assert hashes['Cargo.lock']=='d9da96469540b2ca4a8849c567ef226e497addfd6c091976cdddef195b525dff'
    assert (p/'source').read_text().splitlines()[0]==os.environ['GITHUB_SHA']
    assert 'test result: ok. 1 passed; 0 failed' in (p/'native.log').read_text()
    x=json.loads((p/'native.json').read_text())
    op=x['opening']; y=x['days']
    assert op==json.loads((p/'opening.json').read_text())
    assert (x['case'],x['arm'],op['label'],op['arm'])==(c,a,c,a)
    assert x['normalAge'] is x['untreated'] is True
    assert op['n']==450 and len(op['slots'])==100 and op['recipe']['noStartingSeeds'] is True
    assert all(j[0]-i[0]>=3 for i,j in zip(op['slots'],op['slots'][1:]))
    assert op['geometricCount']=={'lake-s':110,'grass-u':129}[c]
    assert len(x['identicalBrushPlacementSHA'])==64
    assert op['evolution']==(op['automaticEvolution'] if a=='default' else
        int.from_bytes(sha256(f'R210-stock-100-holdout|{c}'.encode()).digest()[:4],'little'))
    start=op['openingTick']
    assert start=={'lake-s':0,'grass-u':96000}[c]
    assert x['budget']==[op['W'],op['N']+100] and len(y)==57
    for i,row in enumerate(y):
        assert (row['day'],row['tick'])==(i,start+i*DAY) and len(row['state'])==64
        assert row['budget']==x['budget']==[sum(row['water']),sum(row['minerals'])]
    assert y[0]['livingOriginalParents']==0
    for f in ('miteBirths','fungusBirths','predatorBirths'):
        assert monotone([q[f] for q in y])
    for i in range(6):
        assert monotone([q['typedMeals'][i] for q in y])
    for i in range(2,7):
        assert monotone([q['arrivalsNotBirths'][i] for q in y])
    seeds0={i:(b,k) for i,b,k in x['initialSeeds']}
    assert list(seeds0)==list(range(100)) and all(b==start for b,_ in seeds0.values())
    mothers={i:(p,b,k) for i,p,b,k in x['originalParents']}
    assert len(mothers)==len(x['originalParents']) and not set(mothers)&set(seeds0)
    assert len({p for p,b,k in mothers.values()})==len(mothers)<=100
    assert all(seeds0[p][1]==[b,'Germinated'] for p,b,k in mothers.values())
    assert {p for p,(b,k) in seeds0.items() if k is not None and k[1]=='Germinated'}=={p for p,b,k in mothers.values()}
    assert all(start<=b<=y[-1]['tick'] and (k is None or b<=k[0]<=y[-1]['tick'])
               for p,b,k in mothers.values())
    s={i:(p,b,k) for i,p,b,k in x['newRealDirectSeeds']}
    assert len(s)==len(x['newRealDirectSeeds']) and not set(s)&(set(mothers)|set(seeds0))
    assert all(mothers[p][1]<=b<=(mothers[p][2] or [y[-1]['tick']])[0] for p,b,k in s.values())
    offspring={i:(p,b,k,g) for i,p,b,k,g in x['realGerminatedDirectChildren']}
    assert len(offspring)==len(x['realGerminatedDirectChildren']) and len({p for p,b,k,g in offspring.values()})==len(offspring)
    assert not set(offspring)&(set(mothers)|set(seeds0)|set(s))
    assert all(s[p][2]==[b,'Germinated'] for p,b,k,g in offspring.values())
    assert {p for p,(mom,b,k) in s.items() if k is not None and k[1]=='Germinated'}=={p for p,b,k,g in offspring.values()}
    assert all(g is None or (b+7*DAY<=g[2]<b+8*DAY and (not g[1] or g[0]) and
               (k is None or k[0]>=g[2])) for p,b,k,g in offspring.values())
    count=Counter(p for p,b,k in s.values())
    life_ends=[k[0] for p,b,k in mothers.values() if k is not None]
    common_start=max((b for p,b,k in mothers.values()),default=None)
    common_end=min(life_ends+[y[-1]['tick']]) if mothers else None
    early=len(mothers)==100 and common_start<=start+7*DAY
    overlap=early and common_end>common_start
    completed=len(life_ends)==100
    hit=overlap and completed and len(s)>=1000
    last=y[-1]; prev=y[49]
    lifespan=[k[0]-b for p,b,k in mothers.values() if k is not None]
    statuses=Counter((k[1] if k is not None else 'censored') for p,b,k in mothers.values())
    age7root=sum(bool(g and g[0]) for p,b,k,g in offspring.values())
    age7food=sum(bool(g and g[1]) for p,b,k,g in offspring.values())
    return x,dict(arm=a,recipe=op['recipe'],evolution=op['evolution'],placed=100,genuineParents=len(mothers),
       allByDay7=early,allAliveAtOnce=overlap,completeNormalLife=completed,earliestAllAliveTick=common_start if overlap else None,
       latestAllAliveTickExclusive=common_end if overlap else None,
       trueDirectSeeds=len(s),birthEventsFirst7=sum(b<start+7*DAY for p,b,k in s.values()),
       actualOriginalParentsAtLeastTen=sum(count[i]>=10 for i in mothers),actualOriginalParentsZero=sum(count[i]==0 for i in mothers),
       actualOriginalParentsMaxSeeds=max(count.values(),default=0),
       actualOriginalParentsMedianSeeds=statistics.median([count[i] for i in mothers]) if mothers else None,
       explicitCompletedLifeMeanDays=(statistics.mean(lifespan)/DAY if completed else None),
       ordinaryLifeOutcomes=dict(sorted(statuses.items())),trueDirectPaidGerminants=len(offspring),
       actuallyRootedAtOwnAge7=age7root,actuallyAccessibleAtOwnAge7=age7food,
       last7JointDays=sum(q['foliage']>0 and q['mites']>0 for q in y[50:57]),
       last7TrueMiteOffspring=last['miteBirths']-prev['miteBirths'],
       last7RealGrassMeals=sum(last['typedMeals'][:2])-sum(prev['typedMeals'][:2]),
       last7LiquidMin=min(q['water'][0] for q in y[50:57]),lastDayRootedEdibleCells=last['foliage'],
       lastDayMites=last['mites'],qualifiesExact100to1000=hit)

results=[]
for c in cases:
    (a,r),(b,s)=[verified(c,j) for j in arms]
    assert a['identicalBrushPlacementSHA']==b['identicalBrushPlacementSHA']
    assert a['budget']==b['budget'] and a['opening']['evolution']!=b['opening']['evolution']
    assert {k:v for k,v in a['opening'].items() if k not in ('arm','evolution','recipe')}=={
       k:v for k,v in b['opening'].items() if k not in ('arm','evolution','recipe')}
    assert {k:v for k,v in a['opening']['recipe'].items() if k!='simulationSeed'}=={
       k:v for k,v in b['opening']['recipe'].items() if k!='simulationSeed'}
    recipe_witnesses=sum(j['qualifiesExact100to1000'] for j in (r,s))
    results.append(dict(case=c,openingWater=a['opening']['Water'],untreatedGroundSHA=a['opening']['ShaCells'],
                        exactArmWitnesses=recipe_witnesses,bothRNGWitnesses=recipe_witnesses==2,arms=[r,s]))
status='R210_EXACT_UNTREATED_100_TO_1000_WITNESS' if any(
    v['exactArmWitnesses'] for v in results) else 'R210_NO_UNTREATED_100_TO_1000_WITNESS'
report=dict(status=status,results=results,noNewRule=True,noRelease=True,notMiteRepro10=True,notLife120=True)
dest.write_text(json.dumps(report,sort_keys=True,indent=2)+'\n')
print(status)
