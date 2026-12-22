from pathlib import Path
import json,re,sys
p=Path(sys.argv[1]);out=Path(sys.argv[2])
def parse(path,key):
    pattern=re.compile(r'^(?:test [a-zA-Z0-9_:]+ \.\.\. )?'+key+r' (\{.*\})$')
    (one,)=[json.loads(m.group(1)) for line in path.read_text().splitlines() if (m:=pattern.fullmatch(line))]
    return one
guard=parse(p/'r79-compact-guard'/'native.log','R78_NATIVE')
assert guard==dict(stockSingleSeed=1,oldRealTinyBirths=8,fixedRealTinyBirths=4,sameNativePass=9672,actualBlockedLiveLowerHead=1,
                   rootedLivingOwnerRetained=True,oneHeadControlSame=True,onePhaseLaterSame=True,disabledStateEqual=True,worldMaterialClosed=True)
def near(a,b):
    return 5*b>=4*a or a-b<=1
def aggregate(d):
    s=d['days']
    z={k:s[44][k] for k in ('seeds','germinated','rooted1','edible7','smallEdible7','miteNew')}
    z['lateFoliage']=sum(x['food'] for x in s[15:36])
    z['lateFungi']=sum(x['fungi'] for x in s[15:36])
    z['lateMiteDays']=sum(x['mites'] for x in s[15:36])
    z['founderLivingTicks']=sum(d['cohortTicks'])
    z['foundersTerminatedFirstThreeDays']=sum(t<=28800 for t in d['cohortTicks'])
    z['sterileFounders']=sum(n==0 for i,n in d['founderBirths'])
    return z
def weekly(row):
    d=row['days'];result=[]
    for lo,hi in ((15,21),(22,28),(29,35)):
        x=[d[hi]['standardMeals'][i]-d[lo-1]['standardMeals'][i] for i in range(4)]
        small=d[hi]['small']['actualEaten']-d[lo-1]['small']['actualEaten']
        assert min(x)>=0 and small>=0
        result.append(dict(start=lo,end=hi,grass=x[0],classicSeed=x[1],fungus=x[2],other=x[3],tinySeed=small,
                           nominalEReplacedSeed=30*x[1]+7*small))
    return result
table=[]
for k in ('f0-spring','f0-autumn','m300-grass','m450-wetland'):
    f0=k.startswith('f0')
    raw=[parse(p/f'r79-compact-{k}-{m}'/'native.log','R79_DAYS') for m in ('stock','quarters','compact')]
    s,r,t=raw
    for a,mode in zip(raw,('stock','quarters','compact')):
        assert (a['case'],a['arm'],a['normalAge'],a['founders'])==(k,mode,True,100 if f0 else 0)
        assert [x['d'] for x in a['days']]==list(range(45))
        assert len(a['initial'])==len(a['last'])==64
        assert all(z['closed']==[s['initialWN'][0],4*s['initialWN'][1]] for z in a['days'])
        ids=a['founderBirths'];times=a['cohortTicks']
        assert len(ids)==len(times)==a['founders']
        assert len({q for q,b in ids})==len(ids)
        assert all(type(b) is int and b>=0 for q,b in ids)
        assert all(type(x) is int and 0<=x<=345600 for x in times)
        if f0: assert sum(n for q,n in ids)==a['days'][-1]['seeds']
    assert s['initial']==r['initial']==t['initial'] and s['initialWN']==r['initialWN']==t['initialWN']
    assert s['days'][0]==r['days'][0]==t['days'][0]
    assert [q for q,n in s['founderBirths']]==[q for q,n in r['founderBirths']]==[q for q,n in t['founderBirths']]
    sd,rd,td=[x['days'] for x in raw]
    assert all(d['packedRealAbove']==[0,0] and d['small']['realBirths']==0 and d['small']['actualEaten']==0 for d in sd)
    assert all(d['packedRealAbove'][1]==0 for d in rd)
    assert all(d['packedRealAbove'][0]==d['packedRealAbove'][1] for d in td)
    assert all(a['packedRealAbove'][0]<=b['packedRealAbove'][0] for a,b in zip(td,td[1:]))
    met=list(map(aggregate,raw));a,_,b=met
    food=list(map(weekly,raw));old,_,new=food
    health=all(near(a[k],b[k]) for k in ('seeds','germinated','rooted1','miteNew','lateFoliage','lateFungi','lateMiteDays','founderLivingTicks'))
    health=health and b['edible7']>=a['edible7'] and b['foundersTerminatedFirstThreeDays']<=a['foundersTerminatedFirstThreeDays']+5
    forage=all(near(x[k],y[k]) for x,y in zip(old,new) for k in ('grass','fungus','nominalEReplacedSeed'))
    gain=b['seeds']-a['seeds']
    seen=td[-1]['packedRealAbove'][1]
    real_tiny=td[-1]['small']['realBirths']>=8 and td[-1]['small']['germination']>0
    meaningful=gain>=max(15,(a['seeds']+9)//10) and b['smallEdible7']>0 and seen>0 and real_tiny
    table.append(dict(case=k,f0=f0,ecologySafe=health and forage,realNetSeedGain=meaningful,stockR71Compact=met,weeklyTyped=food,
        ordinarySeedGain=gain,treatmentF0Over1000=f0 and b['seeds']>=1000,
        samePassExposures=[rd[-1]['packedRealAbove'][0],seen],actualTinyDay35=[rd[35]['small'],td[35]['small']],
        firstSevenForage=[[d['food'] for d in rows[:8]] for rows in (sd,rd,td)]))
founders=[x for x in table if x['f0']];mixed=[x for x in table if not x['f0']]
good=(all(x['ecologySafe'] for x in table) and all(x['realNetSeedGain'] for x in founders)
      and any(x['samePassExposures'][1]>0 and x['actualTinyDay35'][1]['actualEaten']>0 for x in mixed))
v={'label':'R79_REAL_FOUNDER_AND_FOOD_SCENES_QUALIFY_FOR_EXPANDED_VALIDATION' if good else 'R79_NORMAL_FOOD_OR_FOUNDER_GAIN_NOT_ADMITTED',
   'admittedForExpandedValidation':good,'release':False,'physicalGuard':guard,'cases':table}
out.write_text(json.dumps(v,sort_keys=True,indent=2)+'\n')
print(v['label'])
for item in table: print(json.dumps(item,sort_keys=True))
