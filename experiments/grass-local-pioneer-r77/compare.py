from pathlib import Path
import re,json,sys
p=Path(sys.argv[1]);out=Path(sys.argv[2])
def get(log,key):
    s=re.compile(r'^(?:test [A-Za-z0-9_:]+ \.\.\. )?'+key+r' (\{.*\})$')
    (z,)=[json.loads(a.group(1)) for line in log.read_text().splitlines() if (a:=s.fullmatch(line))]
    return z
guard=get(p/'r77-local-guard'/'guard.log','R77_GUARD')
assert guard=={'actualPaidNaturalSeed':1,'unchangedNegatives':5,'closedWholeMaterial':True,
              'independentOutsideExistingNeighborhood':1,'singleGlobalPolicyMadeNone':True}
table=[];further=0
for case in ('bare300','bare450','seeded450'):
    modes=('stock','single','local') if case.startswith('bare') else ('stock','local')
    data={}
    for arm in modes:
        v=get(p/f'r77-local-{case}-{arm}'/'native.log','R77_WORLD')
        assert (v['case'],v['arm'],v['bare'],v['ageOn'])==(case,arm,case.startswith('bare'),True)
        assert [d['d'] for d in v['rows']]==list(range(43))
        assert all(d['budget']==v['budget'] and d['clock']==v['meta']['openingTicks']+d['d']*9600 for d in v['rows'])
        z=v['actualPaidEndpoints'];assert len(z)==v['rows'][-1]['paidPioneers'] and len({i['id'] for i in z})==len(z)
        assert all(d['site']+1==d['donor'] and d['oldDonorN']>=2 and re.fullmatch(r'[0-9a-f]{64}',d['postState']) for d in z)
        data[arm]=v
    a=data['stock'];b=data['local']
    assert all(x['initial']==a['initial'] and x['budget']==a['budget'] and x['meta']==a['meta'] and x['rows'][0]==a['rows'][0] for x in data.values())
    assert not a['actualPaidEndpoints']
    if case.startswith('bare'):
        single=data['single'];assert a['meta']['recipe']['version']==3 and not a['meta']['S']
        z=b['actualPaidEndpoints'];old=single['actualPaidEndpoints']
        # Only the immutable native transaction is required to match. The
        # seed's subsequent physical fate is an outcome, not an input.
        event=('id','site','donor','start','oldDonorN','otherGrassAlreadyPhysical','postState')
        first=bool(z and old and all(z[0][k]==old[0][k] for k in event))
        assert not z or not old or (first and not z[0]['otherGrassAlreadyPhysical'])
        assert all(not e['otherGrassAlreadyPhysical'] for e in old)
        assert all(y['start']>x['start'] and (y['start']-x['start'])%1200==0 for x,y in zip(z,z[1:]))
        independent=False
        h=a['meta']['size']
        for i,s in enumerate(z):
            if not s['otherGrassAlreadyPhysical']:continue
            for q in z[:i]:
                dx=abs(s['site']//h-q['site']//h);dy=abs(s['site']%h-q['site']%h)
                if dx+dy>8:independent=True
        x,y=single['rows'][-1],b['rows'][-1]
        enough= (first and not max(w['grass'] for w in a['rows']) and a['rows'][-1]['nativeArrivals'][2]==0
                  and independent and y['edibleOriginal']>=max(1,x['edibleOriginal']+1) and y['realPioneerPlantSeeds']>=3)
        further+=y['edibleCropNext']
        table.append(dict(case=case,passCase=enough,initialSeed=0,firstPhysicalSame=first,
            genuinelySeparateWhileAnotherLives=independent,distinctPaid=[len(old),len(z)],
            edibleOwnAge7=[x['edibleOriginal'],y['edibleOriginal']],trueNextSeeds=[x['realPioneerPlantSeeds'],y['realPioneerPlantSeeds']],
            edibleNextAge7=[x['edibleCropNext'],y['edibleCropNext']],grass42=[x['grass'],y['grass']]))
    else:
        assert a['meta']['recipe']['version']==1 and a['meta']['S']>0
        table.append(dict(case=case,passCase=a['rows']==b['rows'] and not b['actualPaidEndpoints'],initialSeed=a['meta']['S']))
ok=all(i['passCase'] for i in table) and further>=1
label='R77_REAL_LOCAL_FOOD_RECOVERY_QUALIFIES_FOR_INDEPENDENT_PREVIEW' if ok else 'R77_REAL_LOCAL_RECOVERY_NOT_ADMITTED'
v={'label':label,'cases':table,'realNextEdible':further,'guard':guard,'release':False}
out.write_text(json.dumps(v,sort_keys=True,indent=2)+'\n')
print(label)
for i in table:print(json.dumps(i,sort_keys=True))
