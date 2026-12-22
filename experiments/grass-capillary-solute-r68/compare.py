"""Compare exactly four frozen cases; report a reasoned rejection distinctly from CI defects."""
from pathlib import Path
import json,re,sys
d=Path(sys.argv[1])
cases=['f0-0','f0-120','m300-b68','m450-b68']
def rows(p,k):
    data=[]
    rg=re.compile(r'(?:^|^test [A-Za-z0-9_:]+ \.\.\. )'+k+r" ")
    for line in p.read_text().splitlines():
        m=rg.match(line)
        if m:
            data.append(line[m.end():])
    return data
def from_log(p):
    s,=rows(p,'R68_RESULT');return json.loads(s)
proof=d/'guard'/'native.log'
guards=[json.loads(s) for s in rows(proof,'R68_MICRO')]
negative=rows(proof,'R68_NEG')
assert len(guards)==2 and {x['crop'] for x in guards}=={'Plant','Seed'}
assert all(x['actualLift'] and x['actualUse'] and x['closed'] for x in guards)
assert sorted(negative)==sorted(['no-rise','receiver-not-empty','donor-at-limit','frozen','sealed'])
def near(x,y):
    # One indivisible count is not declared a material regression.
    return y>=x*0.8 or x-y<=1
def period(row,k,start,end):
    return sum(i[k] for i in row[start:end+1])
def meals(row,start,end,k):
    return row[end]['audit']['meals'][k]-row[start-1]['audit']['meals'][k]
line=[];trials=[]
for case in cases:
    s,t=(from_log(d/(case+'-'+a)/'native.log') for a in ('stock','capillary'))
    assert (s['label'],s['arm'],t['label'],t['arm'])==(case,'stock',case,'capillary')
    assert s['normalAge'] is True and t['normalAge'] is True
    assert s['initial']==t['initial'] and s['material']==t['material']
    assert s['seededFounders']==t['seededFounders']==(100 if case.startswith('f0') else 0)
    sr,tr=s['days'],t['days']
    assert [x['d'] for x in sr]==[x['d'] for x in tr]==list(range(43))
    assert sr[42]['audit']['treated']==[0,0,0]
    assert sr[42]['audit']['actualRootDebits']==[0,0,0]
    assert tr[42]['audit']['treated']==tr[42]['audit']['eligible']
    stats={k:[sr[42][k],tr[42][k]] for k in ('actualSeedsForOriginal','day1Rooted','durableEdible7','actualMiteBirths')}
    stats['originNativeLifetimeTicks']=[s['founderLifeTicks'],t['founderLifeTicks']]
    stats['lateFood']=[period(z,'food',15,35) for z in (sr,tr)]
    stats['lateFungi']=[period(z,'aliveFungi',15,35) for z in (sr,tr)]
    stats['lateMites']=[period(z,'aliveMites',15,35) for z in (sr,tr)]
    weeks=[]
    for a,b in [(15,21),(22,28),(29,35)]:
        hours=dict(first=a,last=b,grass=[meals(z,a,b,0) for z in (sr,tr)],
            seed=[meals(z,a,b,1) for z in (sr,tr)],
            fungus=[meals(z,a,b,2) for z in (sr,tr)])
        weeks.append(hours)
    guard={k:near(*v) for k,v in stats.items() if k!='actualSeedsForOriginal'}
    guard['sevenDayOffspringRepresented']=tr[42]['durableEdible7']>=sr[42]['durableEdible7'] or tr[42]['durableEdible7']>0
    guard['seedCountNoHarm']=near(*stats['actualSeedsForOriginal'])
    guard['lateWeeksRealFeeding']=all(near(*v[u]) for v in weeks for u in ('grass','seed','fungus'))
    guard['middleAndLateActualRootDebits']=sum(tr[35]['audit']['actualRootDebits'][1:])>=20 and tr[35]['audit']['lateUniqueRootOwners']>=5
    gain=stats['actualSeedsForOriginal'][1]-stats['actualSeedsForOriginal'][0]
    guard['directSeedGain']=gain>=max(5,(stats['actualSeedsForOriginal'][0]+9)//10)
    guard['actualSevenDayGain']=tr[42]['durableEdible7']>sr[42]['durableEdible7']
    good=(all(v for k,v in guard.items() if k not in ('actualSevenDayGain','directSeedGain')) and guard['directSeedGain'])
    trial=dict(case=case,pairedExact=True,stock=sr[35]['audit'],capillary=tr[35]['audit'],
               statistics=stats,typedMealsByWeek=weeks,gates=guard,passCase=good)
    trials.append(trial);line.append(json.dumps(trial,sort_keys=True))
positive=all(t['passCase'] for t in trials) and all(t['gates']['actualSevenDayGain'] for t in trials if t['case'].startswith('m'))
result=dict(label='R68_CAPILLARY_PREREG_SCREEN_ADVANCES' if positive else 'R68_CAPILLARY_NO_ADMISSION',
 contract='Only actual upward capillary water can carry one genuine existing mineral into an originally empty nutrient pore. No default, release, or exact life threshold change; explicit stock actual workflow came via test only.',
 cases=trials,releaseAuthorized=False)
Path(sys.argv[2]).write_text(json.dumps(result,sort_keys=True,indent=2)+'\n')
print(result['label'])
for l in line:print(l)
