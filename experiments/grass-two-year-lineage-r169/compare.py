from pathlib import Path
import os,sys,json,collections
from hashlib import sha256
D=9600
BASE,OUT=map(Path,sys.argv[1:])
CASES=(('g300-s',300,0),('w450-w',450,30*D))
OPENINGS=('seeded','bare')
COLD=((30*D,40*D),(70*D,80*D))
sha=lambda b:sha256(b).hexdigest()
def load(label,opening,arm):
    d=BASE/f'r169-{label}-{opening}-{arm}'
    led={}
    for line in (d/'evidence.sha256').read_text().splitlines():
        h,n=line.split('  ./',1)
        assert '/' not in n and n not in led and sha((d/n).read_bytes())==h
        led[n]=h
    assert set(led)=={p.name for p in d.iterdir() if p.is_file()}-{'evidence.sha256'}
    assert led['Cargo.lock']=='d9da96469540b2ca4a8849c567ef226e497addfd6c091976cdddef195b525dff'
    assert (d/'source').read_text().splitlines()[0]==os.environ['GITHUB_SHA']
    x=json.loads((d/'native.json').read_bytes())
    assert (x['case'],x['opening'],x['arm'],x['normalAge'])==(label,opening,arm,True)
    assert x['recipe']==json.loads((d/'opening.json').read_bytes())
    return x
def case_metrics(x,start,n):
    ds=x['days']; dates={r['tick']:r for r in ds}
    assert len(ds)==len(dates)==91 and all(r['d']==i and r['tick']==start+i*D for i,r in enumerate(ds))
    assert all(r['budgets']==x['budgets'] and [sum(r['water']),sum(r['minerals'])]==x['budgets'] for r in ds)
    assert all(b>=a for s,t in zip(ds,ds[1:]) for a,b in zip(s['meals'],t['meals']))
    ids={p[0]:p for p in x['identity']}
    assert len(ids)==len(x['identity'])
    roster=set(x['openingSeeds'])
    assert len(roster)==len(x['openingSeeds'])==x['recipe']['Seed']
    birth=lambda i:ids[i][3]
    end=lambda i:ids[i][5]
    def alive(i,at):
        return birth(i)<=at and (end(i) is None or end(i)[0]>at)
    family={}
    for i in sorted(ids):
        who,kind,par,t0,arrival,stop=ids[i]
        assert who==i and kind in (11,19) and start<=t0<=start+90*D
        if stop is not None:assert t0<=stop[0]<=start+90*D
        if par is None:
            if i in roster:
                assert kind==19 and t0==start and not arrival
                family[i]=('opening',i)
            else:
                assert arrival and kind==19
                family[i]=('ambient',i)
        else:
            assert par<i and birth(par)<=t0
            assert ids[par][1]==(11 if kind==19 else 19)
            if kind==11:assert end(par)==[t0,'Germinated']
            family[i]=family[par]
    assert set(map(int,x['boundaries']))=={s for p in COLD for s in p}
    def census(at):
        c=x['boundaries'][str(at)]
        grasses,seeds,edible=map(set,(c['grass'],c['seeds'],c['edible']))
        assert edible<=grasses
        for k,code in ((grasses,11),(seeds,19)):
            assert all(ids[i][1]==code and alive(i,at) for i in k)
        return grasses,seeds,edible
    windows=[]
    knownDurable={}
    for k,(new,i,b,s,food) in x['springDurable'].items():
        assert int(k)==new and ids[new][2]==i and ids[i][1]==19 and ids[new][1]==11
        assert birth(new)==b and 7*D<=s-b<8*D and s in dates and type(food) is bool
        assert alive(new,s)
        knownDurable[new]=food
    for w,p in COLD:
        a,prior,_=census(w);b,after,food=census(p)
        preserved=a&b
        during={k for k in b-a if w<birth(k)<p}
        potential=[]
        for k in prior:
            expected=end(k)
            if expected is not None and expected[1]=='Germinated' and p<=expected[0]<p+10*D:
                actual=[i for i in ids if ids[i][2]==k and ids[i][1]==11]
                assert len(actual)==1 and birth(actual[0])==expected[0]
                potential.append((k,actual[0]))
        rawMeals=[y-x for x,y in zip(dates[p]['meals'],dates[p+10*D]['meals'])]
        source=lambda keys:dict(collections.Counter(family[i][0] for i in keys))
        data=dict(winter=w,spring=p,oldRootedSurvivors=source(preserved),newWinterRootedAtSpring=source(during),
            overwinterSeedAliveAtSpring=source(prior&after),realPostwinterGerms=source(i for i,k in potential),
            actualOwnAge7Rooted=source(k for i,k in potential if k in knownDurable),
            actualOwnAge7Edible=source(k for i,k in potential if knownDurable.get(k)),
            samplePendingWithinHorizon=sum(birth(k)+7*D>start+90*D for _,k in potential),springActualMeals=rawMeals,
            beginningSpringFungi=dates[p]['Fungus'],beginningSpringMites=dates[p]['Mite'])
        windows.append(data)
    expiry=x['expiredVisible']
    actualExpired=sum(p[1]==19 and p[5] is not None and p[5][1]=='Expired' for p in ids.values())
    ready=[]
    for k,e in expiry.items():
        k=int(k)
        assert k==e['seed'] and e['tick']>=e['born']==birth(k)
        assert end(k)==[e['tick'],'Expired']
        assert ids[k][1]==19 and e['tick']-birth(k)>=79*D
        assert 0<=e['x']<n and 0<=e['y']<n
        if e['ordinaryReadyIgnoringExpiry']:
            bed=e['actualBed']
            assert bed is not None and bed[0] in (22,23) and bed[3]>0
            assert 3<=e['realBodyT']<=42
            assert (bed[1]>0 and bed[2]>0) if bed[0]==22 else (bed[1]>>4 and bed[1]&15)
            ready.append((k,family[k],e['tick']))
    return dict(windows=windows,actualSeedAgeEnds=actualExpired,observedFreeSeedEnds=len(expiry),
        observedReadyExpiry=len(ready),readyExpiryLineages=len({family for _,family,_ in ready}),
        readyExpirySpringRealDays=sorted({t//D for _,_,t in ready if (t//D)%40<10}),
        trackedGrassIDs=len(ids))
results=[]
for label,n,start in CASES:
    values={}
    for o in OPENINGS:
        off,on=[load(label,o,a) for a in ('off','on')]
        assert not off['expiredVisible']
        assert {k:v for k,v in on.items() if k not in ('arm','expiredVisible')}=={k:v for k,v in off.items() if k not in ('arm','expiredVisible')}
        assert on['recipe']['n']==n and on['recipe']['openingTick']==start
        values[o]=(on,case_metrics(on,start,n))
    a,b=[values[k][0]['recipe'] for k in OPENINGS]
    for k in ('ShaHeat','W','evolution','openingTick','seedlessGroundSHA','removedSeedMinerals','Water'):
        assert a[k]==b[k]
    assert a['N']-b['N']==a['Seed']==a['removedSeedMinerals'] and b['Seed']==0
    results.append(dict(case=label,size=n,actualOpeningSeedIndividuals=a['Seed'],seeded=values['seeded'][1],bare=values['bare'][1]))
# Rule immutable until new physical independent outcome: don't associate ecology gains with auditing.
warranted=all(x['seeded']['observedReadyExpiry']>=8 and x['seeded']['readyExpiryLineages']>=5
              and x['seeded']['readyExpirySpringRealDays'] for x in results)
out=dict(status='R169_STOCK_TWO_WINTERS_OBSERVED',allObserverPairsByteEquivalent=True,
         givesGroundForLaterExpiryProbe=warranted,unchangedGameplay=True,noRelease=True,results=results)
OUT.write_text(json.dumps(out,sort_keys=True,indent=2)+'\n')
print(out['status'],warranted)
