from pathlib import Path
from hashlib import sha256
import json,os,sys
cases=('grass-a','grass-b','grass-c','grass-d')
arms=('stock','paid')
DAY=9600
root=Path(sys.argv[1]); out=Path(sys.argv[2])
assert {p.name for p in root.iterdir()}=={f'r212-world-{c}-{a}' for c in cases for a in arms}

def validate(case,arm):
    p=root/f'r212-world-{case}-{arm}'
    h={}
    for ln in (p/'evidence.sha256').read_text().splitlines():
        digest,name=ln.split('  ./',1)
        assert name not in h and Path(name).name==name and sha256((p/name).read_bytes()).hexdigest()==digest
        h[name]=digest
    assert set(h)=={'Cargo.lock','allow','source','rustc.txt','native.log','opening.json','native.json','guard.log'}
    assert h['Cargo.lock']=='d9da96469540b2ca4a8849c567ef226e497addfd6c091976cdddef195b525dff'
    assert (p/'source').read_text().splitlines()[0]==os.environ['GITHUB_SHA']
    assert all('test result: ok. 1 passed; 0 failed' in (p/f'{k}.log').read_text() for k in ('native','guard'))
    b=json.loads((p/'native.json').read_bytes())
    m=b['opening']; d=b['snapshots']
    assert m==json.loads((p/'opening.json').read_bytes())
    assert b['normalAge'] is b['runtimeStockRules'] is True
    assert (b['case'],b['arm'],m['label'],m['arm'])==(case,arm,case,arm)
    assert len(b['openingSeeds'])==len(set(b['openingSeeds']))==m['seeds']
    assert len(d)==11
    offsets=[0,DAY//8,DAY//4,DAY//2,*[i*DAY for i in range(1,8)]]
    for i,r in enumerate(d):
        assert len(r['state'])==64 and r['offset']==offsets[i] and r['tick']==m['openingTick']+offsets[i]
        assert len(r['water'])==8 and r['budget']==[m['W'],m['N']]==[sum(r['water']),sum(r['mineral'])]
        assert 0<=r['largestPool']<=r['regionWater']<=r['water'][0]
        assert len(r['realWaterFlows'])==9 and r['realWaterFlows'][:2]==[m['openingTick'],r['tick']]
        t=r['animalsAndPlants']
        assert 0<=t['edibleOpeningFamilies']<=t['rootedOpeningFamilies']<=t['openingPaidGerminated']<=m['seeds']
        if i:
            prev=d[i-1]
            assert all(x<=y for x,y in zip(prev['realWaterFlows'][2:],r['realWaterFlows'][2:]))
            assert all(x<=y for x,y in zip(prev['animalsAndPlants']['actualMeals'],t['actualMeals']))
    assert (d[0]['largestPool'],d[0]['regionWater'],d[0]['water'][0])==(m['liquid'],)*3
    assert b['openingSeeds']==list(range(m['seeds']))
    assert m['paid']==m['actualDonorCells']==(m['needed'] if arm=='paid' else 0)
    assert m['eligibleDonors']>=m['needed']
    assert (m['ShaCells']==m['ShaBaseCells'])==(arm=='stock')
    assert (m['actualRecipientCells']>0)==(arm=='paid')
    end=d[-1]['animalsAndPlants']
    up=sum(r['animalsAndPlants']['exposedRootedFoliage'] for r in d if r['offset']>=2*DAY)
    fungi=sum(r['animalsAndPlants']['fungi'] for r in d if r['offset']>=2*DAY)
    ecology=dict(openingPaidGerminated=end['openingPaidGerminated'],newRealDirectGrassSeeds=end['actualOpeningGrassNewSeeds'],
       trueRootedAccessibleFoliageDays_2to7=up,trueFungiDays_2to7=fungi,realGrassLeafMeals=end['actualMeals'][0],
       realGrassSeedMeals=end['actualMeals'][1],realFungalMeals=end['actualMeals'][2],realMiteOffspring=end['actualMiteOffspring'])
    return m,dict(arm=arm,openingPool=m['liquid'],actualWaterPaid=m['paid'],body=[r['largestPool'] for r in d],
       day1_3_7_pool=[r['largestPool'] for r in d if r['offset'] in (DAY,3*DAY,7*DAY)],
       wholeWorldLiquid=[r['water'][0] for r in d],endMinSoilWater=sum(d[-1]['water'][4:6]), earlyExactEcology=ecology)

results=[]
for case in cases:
    (a,x),(b,y)=[validate(case,arm) for arm in arms]
    assert {k:v for k,v in a.items() if k not in ('arm','ShaCells','paid','actualDonorCells','actualRecipientCells')}=={
        k:v for k,v in b.items() if k not in ('arm','ShaCells','paid','actualDonorCells','actualRecipientCells')}
    n=a['liquid']
    physical=all(4*j>=n and j-i>=24 and 10*(j-i)>=n for i,j in zip(x['day1_3_7_pool'],y['day1_3_7_pool']))
    rx=x['earlyExactEcology'];ry=y['earlyExactEcology']
    failures={k:[v,ry[k]] for k,v in rx.items() if v-ry[k]>3 and 5*(v-ry[k])>v}
    results.append(dict(case=case,size=a['n'],seed=a['seed'],earlyPhysicalGate=physical,earlyMaterialLoss=failures,arms=[x,y]))
permit=all(x['earlyPhysicalGate'] for x in results[:2]) and any(x['earlyPhysicalGate'] for x in results[2:]) and not any(
    x['earlyMaterialLoss'] for x in results)
status='R212_SHORT_PHYSICAL_AND_NO_EARLY_DOWNSIDE_FOR_LONG_TEST' if permit else 'R212_NO_ADMISSION_FOR_LONG_OR_RELEASE'
out.write_text(json.dumps(dict(status=status,results=results,onlyShortPhysicalTrial=True,noRuleEdit=True,noRelease=True,
    stillNeedsLongEcology=True,notRepro10=True,notLife120=True),sort_keys=True,indent=2)+'\n')
print(status)
