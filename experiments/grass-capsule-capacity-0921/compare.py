from pathlib import Path
import json,re,sys
raw,out=map(Path,sys.argv[1:3])
cases=('f0-spring','f0-autumn','m300','m450')
table=[]
for case in cases:
    arms=[]
    for mode in ('off','on'):
        p=raw/f'r74-capsule-{case}-{mode}'/'native.log'
        a=[json.loads(m.group(1)) for l in p.read_text().splitlines()
           if (m:=re.match(r'^(?:test [A-Za-z0-9_:]+ \.\.\. )?R74_CAPACITY (\{.*\})$',l))]
        assert len(a)==1 and (a[0]['case'],a[0]['mode'])==(case,mode)
        assert a[0]['normalAge'] and [v['d'] for v in a[0]['days']]==list(range(45))
        assert all(v['budget']==a[0]['budget'] for v in a[0]['days'])
        assert len(a[0]['founderLife'])==(100 if case.startswith('f0') else 0)
        arms.append(a[0])
    off,on=arms
    assert off['observer'] is None
    assert {k:v for k,v in off.items() if k not in ('observer','mode')}=={k:v for k,v in on.items() if k not in ('observer','mode')}
    obs=on['observer'];true=obs['eligibleStillLive']
    assert len({e['seed'] for e in true})==len(true)
    assert all(e['w']>=4 and e['e']>=76 and e['n']==0 and e['actualTo']==e['actualFrom']+1 and e['actualExit']>=e['birth'] for e in true)
    assert 0<=len(true)<=obs['departedLiteralEmpty']<=obs['finiteBudget']<=obs['actualHeads']<=on['days'][-1]['direct']
    ceiling=on['days'][-1]['direct']+3*len(true)
    edible=sum(e['trueEdible7'] for e in true);germinated=sum(e['trueGerminated'] for e in true)
    assert edible<=germinated<=len(true)
    pass0=ceiling>=1000 if case.startswith('f0') else len(true)>=20 and len(true)*10>=obs['actualHeads'] and edible>=1
    table.append(dict(case=case,direct=on['days'][-1]['direct'],heads=obs['actualHeads'],
                      observedBudget=obs['finiteBudget'],paidFirstFalls=obs['departedLiteralEmpty'],
                      paidFirstFallsWhileMotherLives=len(true),distinctMother=len({e['parent'] for e in true}),
                      actualOldGerminated=germinated,actualOldEdible7=edible,
                      conditionalNotActualCeiling=ceiling,sourceStateParity=True,passes=pass0))
result=dict(label='R74_CAPSULE_REAL_FIRST_FALL_MERITS_SEPARATE_MECHANICS' if all(x['passes'] for x in table)
        else 'R74_CAPSULE_REAL_FIRST_FALL_CAPACITY_REJECTED',release=False,developmentPermittedIfAdmitted=True,cases=table)
out.write_text(json.dumps(result,indent=2,sort_keys=True)+'\n')
print(result['label'])
for c in table:print(json.dumps(c,sort_keys=True))
