from pathlib import Path
import sys,json,hashlib
def sha(p):return hashlib.sha256(p.read_bytes()).hexdigest()
def data(p):return json.loads(p.read_text())
def seal(p):
    for row in (p/'evidence.sha256').read_text().splitlines():
        want,path=row.split(None,1)
        assert sha(p/path.removeprefix('./'))==want
def compare(p):
    r=data(p/'result.json');o=data(p/'opening.json')
    a,b=r['baseline'],r['fertileSeedArrival'];ad,bd=a['actualDaily'],b['actualDaily']
    assert r['actualExactOpeningSHA256']==sha(p/'opening.json') and r['actualEnvironment']==o['environment'] and r['actualSeed']==o['seed'] and r['actualRecipe']==o['recipe']
    assert r['actualNormalAge'] and r['actualNoPaintedFoundersOrSyntheticFood'] and r['actualEightDays']==8
    assert o['size']==300 and o['opening_ticks']==0 and o['terrain_version']==(1 if o['recipe']=='default' else 3)
    initial_seed=sum(x==19 for x in o['cells'][::4]);assert (initial_seed>0 if o['recipe']=='default' else initial_seed==0)
    assert not a['actualNewRouteEnabled'] and b['actualNewRouteEnabled']
    assert len(ad)==len(bd)==9 and ad[0]==bd[0]
    assert a['actualIndependentArrivalNotTrueBirth'] and b['actualIndependentArrivalNotTrueBirth']
    ledger=a['actualInitialMaterialLedger'];assert ledger==b['actualInitialMaterialLedger']
    for d in ad+bd:assert d['actualMaterialLedger']==ledger and d['actualSeedImmigrants']==d['actualNaturalArrivals'][2]
    assert all(d['actualDay']==day and d['actualTick']==day*9600 for ds in [ad,bd] for day,d in enumerate(ds))
    assert not a['actualNovelFertileSeedArrivalReceipts'] and not a['actualExactNovelImmigrantFates']
    receipts=b['actualNovelFertileSeedArrivalReceipts'];fates=b['actualExactNovelImmigrantFates'];assert len(receipts)==len(fates)==bd[-1]['actualNewPaidFertileRouteImmigrants']
    ids=set()
    for row,f in zip(receipts,fates):
        assert row['actualHasPaidStructuralMineral'] and row['actualWarmWetFertileSoilPatch']>=4 and row['actualNutrientLitterPatch']<3
        assert row['actualNearbyPriorSeeds']==0 and row['actualNearbyPriorGrass']<4
        assert row['actualDonorSite']==row['actualSeedSite']+1
        before,after,seed=row['actualDonorBefore'],row['actualDonorAfter'],row['actualSeedAfter']
        assert before['species']==after['species'] and before['clock']==after['clock'] and seed['species']=='Seed' and seed['ra']==25 and seed['rb']==0
        if before['species']=='Soil':
            n,w=before['ra'],before['rb'];assert after['ra']==n-1 and after['rb']==w
        else:
            assert before['species']=='Organic'
            n,w=before['ra']>>4,before['ra']&15;assert after['ra']>>4==n-1 and after['ra']&15==w and before['rb']==after['rb']
        assert n>1 and w>0 and row['actualTick']<=bd[-1]['actualTick']
        i=row['actualArrivalOwner'];assert i not in ids and f['actualArrivalOwner']==i and f['actualBirth']==row['actualTick'] and f['actualArrival'] and f['actualParent'] is None;ids.add(i)
    if not receipts:assert ad==bd
    else:
        tick=min(row['actualTick'] for row in receipts)
        for x,y in zip(ad,bd):
            if x['actualTick']<tick:assert x==y
    keys=['actualSeedImmigrants','actualLivingSeedImmigrants','actualNewPaidFertileRouteImmigrants','actualAllTrueDirectGrassSeeds','actualTrueGrassSeedChildrenOfNovelImmigrantLineage','actualSeedGerminations','actualNovelImmigrantGerminations','actualLivingPlantOwners','actualLivingGrassOwnersDescendedFromNovelImmigrants','actualLivingGrassCells','actualEdibleGrassCells','actualMiteTrueDirectBirths','actualPredatorTrueDirectBirths']
    for d in ad+bd:
        assert d['actualTrueGrassSeedChildrenOfNovelImmigrantLineage']<=d['actualAllTrueDirectGrassSeeds']
        assert d['actualNovelImmigrantGerminations']<=d['actualSeedGerminations']
        assert d['actualLivingGrassOwnersDescendedFromNovelImmigrants']<=d['actualLivingPlantOwners']
    m={k:[ad[-1][k],bd[-1][k]] for k in keys}
    m['actualDaySumEdibleGrass']=[sum(d['actualEdibleGrassCells'] for d in ds) for ds in [ad,bd]]
    m['actualDaySumLivingGrass']=[sum(d['actualLivingGrassCells'] for d in ds) for ds in [ad,bd]]
    return {'environment':o['environment'],'recipe':o['recipe'],'seed':o['seed'],'initialMapSeedCount':initial_seed,'actualSource':(p/'source').read_text().splitlines(),'actualOpeningSHA':sha(p/'opening.json'),'actualNativeBinary':(p/'binary.sha256').read_text().strip(),'actualReceipts':len(receipts),'actualMineralWaterLedger':ledger,'actualComparisonBaselineCandidate':m,'actualNewArrivalIsNotTrueParentBirth':True,'actualNoF0TenXClaim':True,'actualNoUniversalDefaultClaim':True}
if sys.argv[1]=='field':
    p=Path(sys.argv[2]);(p/'comparison.json').write_text(json.dumps(compare(p),sort_keys=True,indent=2)+'\n')
elif sys.argv[1]=='summary':
    raw,out=map(Path,sys.argv[2:]);out.mkdir(exist_ok=True)
    rows=[]
    for p in sorted(raw.iterdir()):
        seal(p)
        r=compare(p);assert data(p/'comparison.json')==r
        rows.append(r)
    assert {(r['environment'],r['recipe']) for r in rows}=={(e,s) for e in ['grassland','wetland'] for s in ['default','seed-free']}
    assert len({tuple(r['actualSource']) for r in rows})==len({r['actualNativeBinary'] for r in rows})==1
    summary={'actualFourFreshUnpaintedEightDayOrdinaryPairs':rows,'actualSource':rows[0]['actualSource'],'actualNativeBinary':rows[0]['actualNativeBinary'],'actualNotTheHundredFounderBirthGate':True}
    (out/'summary.json').write_text(json.dumps(summary,sort_keys=True,indent=2)+'\n')
else:raise SystemExit('mode')
