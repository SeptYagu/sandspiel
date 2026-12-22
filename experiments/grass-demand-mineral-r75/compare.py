from pathlib import Path
import re,json,sys
p=Path(sys.argv[1]);out=Path(sys.argv[2])
def get(f,k):
    r=re.compile(r'^(?:test [A-Za-z0-9_:]+ \.\.\. )?'+k+r' (\{.*\})$')
    return [json.loads(m.group(1)) for l in f.read_text().splitlines() if (m:=r.fullmatch(l))]
def around(old,new,cut=.85):
    return new>=old*cut or old-new<=1
g,=get(p/'r75-demand-guard'/'guard.log','R75_GUARD')
assert g['closed'] and g['oldFirstAndReadyUptakePreserved'] and 0<g['nativeDaughterBeforeStock']<g['nativeTrials']==16
report=[]
for name in ('f0-demand-spring','f0-demand-autumn','m300','m450'):
    off,on=(get(p/(f'r75-demand-{name}-{arm}')/'native.log','R75_WORLD')[0] for arm in ('stock','demand'))
    assert off['initial']==on['initial'] and off['budget']==on['budget'] and off['normalAge'] and on['normalAge']
    assert (off['case'],on['case'],off['arm'],on['arm'])==(name,name,'stock','demand')
    assert len(off['founderLife'])==len(on['founderLife'])==(100 if name.startswith('f0') else 0)
    assert off['firstOpportunity']==on['firstOpportunity']
    a,b=off['days'],on['days']
    assert [i['d'] for i in a]==[i['d'] for i in b]==list(range(45))
    assert all(i['budget']==off['budget'] for i in a+b)
    assert off['actualDeferrals']==off['associatedSeedPurchases']==off['distinctDonors']==0
    numbers={k:[x[-1][k] for x in (a,b)] for k in ('seeds','edible7','mitesBorn')}
    numbers['founderLife']=[sum(v['founderLife']) for v in (off,on)]
    for k in ('rootFood','mites','fungi'):numbers['late-'+k]=[sum(v[k] for v in d[15:36]) for d in (a,b)]
    meal=[] 
    for i,j in [(15,21),(22,28),(29,35)]:
        meal.append([[v[j]['meals'][k]-v[i-1]['meals'][k] for v in (a,b)] for k in (0,1,2)])
    checks={k:around(*x,.95 if k in ('seeds','founderLife') else .85) for k,x in numbers.items()}
    checks['strictEdibleGuard']=numbers['edible7'][1]>=numbers['edible7'][0]
    checks['realWeeklyFood']=all(around(*x) for wk in meal for x in wk)
    checks['applied']=on['actualDeferrals']>0 and on['distinctDonors']>=4
    if name.startswith('m'):
        checks['actualEdibleGainAndAssociation']=numbers['edible7'][1]>numbers['edible7'][0] and on['associatedDurableGenuineFamily']>=1
    report.append(dict(case=name,checks=checks,actual=numbers,meals=meal,passCase=all(checks.values()),
        directSoilDeferrals=on['actualDeferrals'],distinctDonors=on['distinctDonors'],
        coordinateAssociatedPurchases=on['associatedSeedPurchases'],associatedExactFamilyEdible=on['associatedDurableGenuineFamily']))
label='R75_REAL_MINERAL_AVAILABILITY_QUALIFIES_INDEPENDENT_REPLICATION' if all(x['passCase'] for x in report) else 'R75_REAL_MINERAL_AVAILABILITY_NOT_ADMITTED'
res={'label':label,'report':report,'guard':g,'release':False}
out.write_text(json.dumps(res,indent=2,sort_keys=True)+'\n')
print(label)
for case in report:print(json.dumps(case,sort_keys=True))
