from pathlib import Path
from collections import Counter
from hashlib import sha256
import json,re,sys
p=Path(sys.argv[1]);out=Path(sys.argv[2])
def native(path,key):
    pat=re.compile(r'^(?:test [A-Za-z0-9_:]+ \.\.\. )?'+key+r' (\{.*\})$')
    (row,)=[json.loads(s.group(1)) for x in path.read_text().splitlines() if (s:=pat.fullmatch(x))]
    return row
guard=native(p/'r81-soil-guard'/'native.log','R81_GUARD')
assert guard==dict(sameRealPaidSoilGerm=True,realPreContactBite=True,observerOnOffPhysicalRngEqual=True,materialClosed=True)
totals=[]
def positions(row,width,height):
    assert isinstance(row['tick'],int) and len(row['cell'])==2 and row['density']>=1
    x,y=row['cell']
    assert 0<=x<2*width and 0<=y<2*height and y%2==1
    assert row['air']==(x//2)*height+y//2 and row['soil']==row['air']+1 and y//2+1<height
    assert type(row['viable']) is bool and type(row['hazard']) is bool and type(row['expired']) is bool
    if row['viable']:
        assert row['free'] and row['water']>0 and row['nitrogen']>0 and row['soil_heat']>0 and row['cover']==0 and not row['hazard'] and not row['expired']
for case,w,h in (('f0-spring',301,17),('m300-grass',300,300),('m450-wetland',450,450)):
    data={}
    for mode in ('off','on'):
        u=p/f'r81-soil-{case}-{mode}'
        n=native(u/'native.log','R81_WORLD')
        b=(u/'contacts.json').read_bytes();assert sha256(b).hexdigest()==n['traceSha']
        f=json.loads(b);assert (n['case'],n['mode'],n['founders'])==(case,mode,100 if case.startswith('f0') else 0)
        assert len(n['initial'])==64 and [x['day'] for x in n['checkpoints']]==list(range(19))
        start=n['checkpoints'][0]['clock'];ww,nn=n['initialWholeWN']
        assert all(x['clock']==start+9600*x['day'] and x['budget']==[ww,4*nn] and len(x['whole'])==len(x['quarterBodies'])==64 for x in n['checkpoints'])
        data[mode]=(n,f)
    a,x=data['off'];b,y=data['on']
    assert a['initial']==b['initial'] and a['initialWholeWN']==b['initialWholeWN'] and a['checkpoints']==b['checkpoints']
    assert not x['touches'] and x['settlements']==y['settlements'] and x['physicalBirths']==y['physicalBirths'] and x['actualBites']==y['actualBites']
    assert y['physicalBirths']%4==0 and y['physicalBirths']>=y['actualBites']+len(y['settlements']) and len(y['touches'])<=y['physicalBirths']
    settled={q[0] for q in y['settlements']};assert len(settled)==len(y['settlements'])
    strict_ids=set();minimum_contact_sites=set();touched=set();fertile=set();shape_contested=set()
    tally=Counter()
    for k,t in y['touches'].items():
        u=int(k);assert u>=0
        assert set(t)=={'any','first','last','eaten'}
        first,last,any_,eaten=t['first'],t['last'],t['any'],t['eaten']
        assert bool(first)==bool(last)
        for v in (any_,first,last):
            if v is not None: positions(v,w,h)
        if any_: touched.add(u)
        if first:
            assert any_ and any_['tick']<=first['tick']<=last['tick'] and first['viable'] and last['viable']
            fertile.add(u)
            if first['density']>1 or last['density']>1:shape_contested.add(u)
        if eaten is None:continue
        tick,coarse,now=eaten;assert start<=tick<=start+18*9600 and 0<=coarse<w*h and u not in settled
        if now is not None:
            positions(now,w,h);assert (now['tick'],now['air'])==(tick,coarse)
        if last and now and now['viable'] and last['tick']<tick and last['soil']==now['soil']:
            strict_ids.add(u);minimum_contact_sites.add(now['soil'])
            tally['priorSamePossibleBedBite']+=1
        elif now and now['viable']:
            tally['viableAtActualBiteWithoutSamePriorTrace']+=1
        elif last:
            tally['earlierFertileContactElsewhereOrNoLongerReady']+=1
        elif any_ or now:
            tally['touchedOnlyUnavailableSoilBeforeOrDuringBite']+=1
        else:
            tally['noPhysicalSoilContactBeforeOrDuringBite']+=1
    assert sum(tally.values())==y['actualBites']
    assert settled<=fertile
    totals.append(dict(case=case,openingWholeWN=[ww,nn],wholeMaterialAndObserverParity=True,
         matchedNativeCheckpoints=19,physicalTinyBirths=y['physicalBirths'],physicallyTouchingSoil=len(touched),
         fertileContactBeforeDecision=len(fertile),crowdedFirstOrLastContact=len(shape_contested),truePaidGerms=len(settled),
         actualTinyBites=y['actualBites'],strictSameSiteGrazedAfterContact=len(strict_ids),
         observedIndependentGrazedBedCoordinates=len(minimum_contact_sites),biteOrder=dict(tally)))
normal=[d for d in totals if d['case'].startswith('m')]
enough=all(d['fertileContactBeforeDecision']>=10 and d['strictSameSiteGrazedAfterContact']>=2 for d in normal)
enough=enough and sum(d['strictSameSiteGrazedAfterContact'] for d in normal)>=10 and sum(d['observedIndependentGrazedBedCoordinates'] for d in normal)>=6
result={'label':'R81_FRESH_REAL_SOIL_CONTACT_EXPOSURE_WORTH_A_PORE_GUARD_ONLY' if enough else 'R81_FRESH_SOIL_CONTACT_REFUGE_NOT_SUPPORTED',
        'release':False,'prospectivePoreGuardEligible':enough,'cases':totals,'nativePhysicalGuard':guard}
out.write_text(json.dumps(result,sort_keys=True,indent=2)+'\n')
print(result['label'])
for d in totals: print(json.dumps(d,sort_keys=True))
