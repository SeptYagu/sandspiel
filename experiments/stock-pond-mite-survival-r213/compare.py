from pathlib import Path
from collections import Counter
from hashlib import sha256
from statistics import median
import json,os,sys

root=Path(sys.argv[1]);out=Path(sys.argv[2])
cases=('grass-a','grass-b','grass-c')
arms=('stock','paid')
day=9600

assert {p.name for p in root.iterdir()}=={f'r213-world-{c}-{a}' for c in cases for a in arms}

def parse(case,arm):
    p=root/f'r213-world-{case}-{arm}'
    h={}
    for ln in (p/'evidence.sha256').read_text().splitlines():
        digest,name=ln.split('  ./',1)
        assert name not in h and Path(name).name==name and sha256((p/name).read_bytes()).hexdigest()==digest
        h[name]=digest
    assert set(h)=={'Cargo.lock','allow','source','rustc.txt','native.log','opening.json','native.json','guard.log'}
    assert h['Cargo.lock']=='d9da96469540b2ca4a8849c567ef226e497addfd6c091976cdddef195b525dff'
    assert (p/'source').read_text().splitlines()[0]==os.environ['GITHUB_SHA']
    assert all('test result: ok. 1 passed; 0 failed' in (p/f'{k}.log').read_text() for k in ('native','guard'))
    e=json.loads((p/'native.json').read_bytes())
    m=e['opening']; s=e['snapshots']; last=s[-1]['animalsAndPlants']
    assert m==json.loads((p/'opening.json').read_bytes())
    assert e['normalAge'] is e['runtimeStockRules'] is True
    assert (e['case'],e['arm'],m['label'],m['arm'])==(case,arm,case,arm)
    assert len(s)==11 and len(e['openingSeeds'])==len(set(e['openingSeeds']))==m['seeds']
    start=m['openingTick'];end=start+7*day
    assert start==96000
    for i,(r,j) in enumerate(zip(s,[0,1200,2400,4800,9600,19200,28800,38400,48000,57600,67200])):
        assert (r['offset'],r['tick'])==(j,start+j)
        assert len(r['state'])==64 and r['budget']==[m['W'],m['N']]==[sum(r['water']),sum(r['mineral'])]
    assert (s[0]['largestPool'],s[0]['regionWater'],s[0]['water'][0])==(m['liquid'],)*3
    stock_hist=e['individualMites']
    by_id={r['id']:r for r in stock_hist}
    assert len(by_id)==len(stock_hist)
    arrived=sum(r['arrival'] for r in stock_hist)
    born=len(stock_hist)-arrived
    assert arrived==s[-1]['naturalArrivalsNotBirths'][5] and born==last['actualMiteOffspring']
    for i in range(5):
        assert sum(r['realMeal']['by_type'][i] for r in stock_hist)==last['actualMeals'][i]
    assert last['mites']==sum(r['finish'] is None for r in stock_hist)
    early=[];origins=Counter()
    for r in stock_hist:
        t=r['born']; finish=r['finish']; first=r['realMeal']['first']; final=r['realMeal']['last']
        direct=r['parent']
        assert start<=t<=end
        assert bool(r['arrival'])==(direct is None)
        if direct is not None:
            assert direct<r['id'] and by_id[direct]['born']<=t
            assert by_id[direct]['finish'] is None or t<=by_id[direct]['finish'][0]
        assert (finish is None)==(r['terminalBeforeRemoval'] is None)
        end_of_observation=finish[0] if finish is not None else end
        assert t<=end_of_observation<=end
        assert (first is None)==(final is None)==(sum(r['realMeal']['by_type'])==0)
        if first is not None:
            assert t<=first<=final<=end_of_observation
        if t<=start+2*day:
            early.append(r);origins['arrived' if r['arrival'] else 'offspring']+=1
    dead=[r for r in early if r['finish'] is not None]
    o=Counter(r['finish'][1] for r in dead)
    not_fed=Counter(r['finish'][1] for r in dead if r['realMeal']['first'] is None)
    stale=Counter(r['finish'][1] for r in dead if r['realMeal']['last'] is not None and
                  r['finish'][0]-r['realMeal']['last']>day)
    age=[r['finish'][0]-r['born'] for r in dead]
    births=Counter(r['parent'] for r in stock_hist if r['parent'] is not None)
    life=median(age)/day if age else None
    returned=dict(arm=arm,earlyCohort=len(early),earlyBirths=origins['offspring'],earlyNaturalArrivals=origins['arrived'],
         earlyDiedBeforeOrAtDay7=len(dead),earlyAliveAtDay7=len(early)-len(dead),
         earlyAnyRealMeal=sum(r['realMeal']['first'] is not None for r in early),
         earlyAtLeastOneRealChild=sum(births[r['id']]>0 for r in early),earlyTerminalCauses=dict(sorted(o.items())),
         earlyNeverFedBeforeTerminalByCause=dict(sorted(not_fed.items())),
         earlyMoreThan1DaySinceMealBeforeTerminalByCause=dict(sorted(stale.items())),
         earlyDeadOnlyObservedMedianDays=life,wholeMiteParentBirths=born,wholeMiteNaturalArrivals=arrived)
    return m,returned

result=[]; common=None
for case in cases:
    (a,l),(b,r)=[parse(case,arm) for arm in arms]
    assert {k:v for k,v in a.items() if k not in ('arm','ShaCells','paid','actualDonorCells','actualRecipientCells')}=={
            k:v for k,v in b.items() if k not in ('arm','ShaCells','paid','actualDonorCells','actualRecipientCells')}
    groups=[]
    for typ in ('earlyNeverFedBeforeTerminalByCause','earlyMoreThan1DaySinceMealBeforeTerminalByCause'):
        rd=r['earlyDiedBeforeOrAtDay7'];ld=l['earlyDiedBeforeOrAtDay7']
        x,y=l[typ],r[typ]
        for cause,count in y.items():
            if rd>=6 and count>=6 and 2*count>=rd and ld>0 and 5*(count*ld-x.get(cause,0)*rd)>=rd*ld:
                groups.append([typ,cause])
    if case in ('grass-a','grass-c'):
        here={tuple(g) for g in groups}; common=here if common is None else common&here
    result.append(dict(case=case,typedActualRepeatedEvidenceInThisPair=groups,arms=[l,r]))

status='R213_POTENTIAL_REAL_LIMIT_PENDING_OLD_EXACT_PARITY' if common else 'R213_NO_REPEATED_EARLY_LIMIT_PENDING_OLD_EXACT_PARITY'
out.write_text(json.dumps(dict(status=status,results=result,repeatedActualSignal=sorted(common),noRuleEdit=True,
                              noRelease=True,oldStateParityRequiredBeforeInterpretation=True),sort_keys=True,indent=2)+'\n')
print(status)
