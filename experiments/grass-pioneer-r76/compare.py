from pathlib import Path
import json,re,sys
p=Path(sys.argv[1]);out=Path(sys.argv[2])
def get(log,key):
    t=re.compile(r'^(?:test [A-Za-z0-9_:]+ \.\.\. )?'+key+r' (\{.*\})$')
    (row,)=[json.loads(x.group(1)) for v in log.read_text().splitlines() if (x:=t.fullmatch(v))]
    return row
g=get(p/'r76-pioneer-guard'/'guard.log','R76_GUARD')
assert g=={'actualPaidNaturalSeed':1,'unchangedNegatives':5,'closedWholeMaterial':True}
r=[];further=0
for case in ('bare300','bare450','seeded300','seeded450'):
    stock,candidate=(get(p/f'r76-pioneer-{case}-{arm}'/'native.log','R76_WORLD') for arm in ('stock','pioneer'))
    assert stock['initial']==candidate['initial'] and stock['meta']==candidate['meta'] and stock['budget']==candidate['budget']
    assert (stock['case'],candidate['case'],stock['arm'],candidate['arm'])==(case,case,'stock','pioneer')
    assert stock['ageOn'] and candidate['ageOn'] and stock['bare']==candidate['bare']==case.startswith('bare')
    assert stock['actualPaidEndpoints']==[]
    x,y=stock['rows'],candidate['rows']
    assert [v['d'] for v in x]==[v['d'] for v in y]==list(range(43))
    assert all(v['budget']==stock['budget'] and v['clock']==stock['meta']['openingTicks']+v['d']*9600 for v in x+y)
    assert x[0]==y[0] and not x[0]['paidPioneers']
    z=candidate['actualPaidEndpoints'];assert len(z)==y[-1]['paidPioneers']
    assert len({v['id'] for v in z})==len(z) and all(v['site']+1==v['donor'] and v['oldDonorN']>=2 for v in z)
    e={'zone':case,'initialSeed':stock['meta']['S'],'paidPioneers':len(z),'oldGrassMax':max(v['grass'] for v in x),
       'actualAge7Edible':y[-1]['edibleOriginal'],'trueLaterSeeds':y[-1]['realPioneerPlantSeeds'],
       'actualFurtherEdible':y[-1]['edibleCropNext'],
       'nativeLaterGrassArrivals':[d[-1]['nativeArrivals'][2] for d in (x,y)]}
    if case.startswith('bare'):
        assert not e['initialSeed'] and stock['meta']['recipe']['version']==3 and stock['meta']['recipe']['noStartingSeeds']
        e['passes']=(not e['oldGrassMax'] and x[-1]['nativeArrivals'][2]==0 and e['paidPioneers']>0
            and e['actualAge7Edible']>=1 and e['trueLaterSeeds']>=3)
        further+=e['actualFurtherEdible']
    else:
        assert e['initialSeed']>0 and stock['meta']['recipe']['version']==1
        e['passes']=(x==y and not z)
    r.append(e)
ok=all(a['passes'] for a in r) and further>=1
v={'label':'R76_NATIVE_REAL_SEEDLESS_ECOLOGY_QUALIFIES_FOR_WASM_PREVIEW' if ok else 'R76_NATIVE_RECOVERY_NOT_ADMITTED',
   'cases':r,'furtherEdible':further,'guard':g,'release':False}
out.write_text(json.dumps(v,sort_keys=True,indent=2)+'\n')
print(v['label'])
for a in r:print(json.dumps(a,sort_keys=True))
