from pathlib import Path
from hashlib import sha256
import json,os,sys
cases=('grass-a','grass-b')
arms=('seeded','bare')
root=Path(sys.argv[1])
out=Path(sys.argv[2])
assert {p.name for p in root.iterdir()}=={f'r211-world-{c}-{a}' for c in cases for a in arms}

def validate(case,arm):
    p=root/f'r211-world-{case}-{arm}'
    h={}
    for ln in (p/'evidence.sha256').read_text().splitlines():
        digest,name=ln.split('  ./',1)
        assert name not in h and Path(name).name==name and sha256((p/name).read_bytes()).hexdigest()==digest
        h[name]=digest
    assert set(h)=={'Cargo.lock','allow','source','rustc.txt','native.log','opening.json','native.json','guard.log'}
    assert h['Cargo.lock']=='d9da96469540b2ca4a8849c567ef226e497addfd6c091976cdddef195b525dff'
    assert (p/'source').read_text().splitlines()[0]==os.environ['GITHUB_SHA']
    assert all('test result: ok. 1 passed; 0 failed' in (p/f'{k}.log').read_text() for k in ('native','guard'))
    q=json.loads((p/'native.json').read_bytes())
    m=q['opening']; stages=q['snapshots']
    assert (q['case'],q['arm'],m['label'],m['arm'])==(case,arm,case,arm)
    assert q['normalAge'] is q['sameStateObserverOnOff'] is True
    assert m==json.loads((p/'opening.json').read_bytes()) and len(stages)==17 and m['openingTick']==96000
    assert m['n']==450 and m['season']=='summer'
    assert m['liquid']=={'grass-a':806,'grass-b':991}[case]
    s0=stages[0];s1=stages[8];s2=stages[16]
    assert (s0['water'][0],s0['regionWater'],s0['largestPool'])==(m['liquid'],)*3
    assert s0['everRegisteredBiology']==m['seeds']==({'grass-a':49,'grass-b':52}[case] if arm=='seeded' else 0)
    assert sum(s0['livingCells'])==m['seeds'] and s0['livingCells'][4]==m['seeds']
    assert s0['actualWaterFlow']==[96000,96000,0,0,0,0,0,0,0]
    for j,r in enumerate(stages):
        assert (r['block'],r['tick'])==(j,96000+1200*j) and len(r['state'])==64
        assert r['budget']==[m['W'],m['N']]==[sum(r['water']),sum(r['mineral'])]
        assert len(r['water'])==8 and len(r['actualWaterFlow'])==9
        assert r['actualWaterFlow'][:2]==[96000,r['tick']]
        assert 0<=r['largestPool']<=r['regionWater']<=r['water'][0]
        if j:
            assert all(a<=b for a,b in zip(stages[j-1]['actualWaterFlow'][2:],r['actualWaterFlow'][2:]))
            assert stages[j-1]['everRegisteredBiology']<=r['everRegisteredBiology']
    bare_without_biology=(arm=='bare' and all(r['everRegisteredBiology']==sum(r['livingCells'])==0 for r in stages[:9]))
    disappeared=(5*s1['largestPool']<=m['liquid'])
    first=next((r['tick'] for r in stages if 5*r['largestPool']<=m['liquid']),None)
    a,b,c,d,e,f,g=s1['actualWaterFlow'][2:]
    soil_gain=sum(s1['water'][4:6])-sum(s0['water'][4:6])
    selected_soil_net=a+b+c-d-g
    deficit=s0['water'][0]-s1['water'][0]
    partition=deficit>0 and 10*soil_gain>=7*deficit and 10*selected_soil_net>=7*deficit
    return m,dict(arm=arm,startLiquid=m['liquid'],actualDay1RegionalComponent=s1['largestPool'],
        actualDay2RegionalComponent=s2['largestPool'],day1WholeLiteralLiquid=s1['water'][0],
        day1WholeWaterDelta=[t-u for u,t in zip(s0['water'],s1['water'])],
        day1AllSevenGrossFlows=s1['actualWaterFlow'][2:],noBiologyEverDay1=bare_without_biology,
        dropTo20PercentByDay1=disappeared,firstSampleAtOrBelow20PercentTick=first,
        day1WholeSoilGain=soil_gain,day1SelectedWholeSoilNet=selected_soil_net,day1WholeLiquidDeficit=deficit,
        soilCriterionAtLeast70PercentOfWholeDeficit=partition,day1LivingCells=s1['livingCells'])

seq=[]
for case in cases:
    (a,left),(b,right)=[validate(case,arm) for arm in arms]
    assert a['ShaCells']!=b['ShaCells']
    assert all(a[k]==b[k] for k in ('ShaGroundWithoutOpeningSeeds','ShaHeat','n','seed','openingTick','box','W','evolution','liquid'))
    assert a['N']==b['N']+a['seeds'] and b['seeds']==0
    seq.append(dict(case=case,recipe=[a['recipe'],b['recipe']],arms=[left,right]))
qualify=all(all(x['dropTo20PercentByDay1'] for x in q['arms']) and q['arms'][1]['noBiologyEverDay1'] for q in seq)
soil=all(q['arms'][1]['soilCriterionAtLeast70PercentOfWholeDeficit'] for q in seq)
status='R211_REPEATABLE_FIRST_DAY_STOCK_POND_COLLAPSE_WITHOUT_BIOLOGY' if qualify else 'R211_NO_REPEATABLE_BIOLOGY_INDEPENDENT_FIRST_DAY_COLLAPSE'
out.write_text(json.dumps(dict(status=status,wholeBoardSoilCriterionBothBare=soil,results=seq,
    noMechanicChange=True,noRelease=True,noRegionalMolecularCausation=True),indent=2,sort_keys=True)+'\n')
print(status)
