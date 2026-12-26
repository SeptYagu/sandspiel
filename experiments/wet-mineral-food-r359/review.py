from pathlib import Path
import sys,json,hashlib
def sha(p):return hashlib.sha256(p.read_bytes()).hexdigest()
def data(p):return json.loads(p.read_text())
def seal(p):
    for row in (p/'evidence.sha256').read_text().splitlines():
        want,path=row.split(None,1);assert sha(p/path.removeprefix('./'))==want
def compare(p):
    r=data(p/'result.json');o=data(p/'opening.json')
    a,b=r['baseline'],r['wetUpwardMineral'];ad,bd=a['actualDaily'],b['actualDaily']
    assert r['actualExactOpeningSHA256']==sha(p/'opening.json') and r['actualEnvironment']==o['environment'] and r['actualSeed']==o['seed'] and r['actualRecipe']==o['recipe']
    assert r['actualNormalAge'] and r['actualNoPaintedFoundersOrSyntheticFood'] and r['actualSixteenDays']==16
    assert o['size']==300 and o['opening_ticks']==0 and o['terrain_version']==(1 if o['recipe']=='default' else 3)
    assert (o['environment'],o['seed']) in [('grassland','r359-holdout-grass-031'),('wetland','r359-holdout-wet-029')]
    assert not a['actualTreatmentEnabled'] and b['actualTreatmentEnabled']
    assert a['actualWholeMealAndPartialMaterialClosed'] and b['actualWholeMealAndPartialMaterialClosed']
    assert a['actualMineralRootContactNotSameMineralParticleProof'] and b['actualMineralRootContactNotSameMineralParticleProof']
    assert len(ad)==len(bd)==17 and ad[0]==bd[0]
    ledger=a['actualInitialMaterialLedger'];assert ledger==b['actualInitialMaterialLedger']
    meals=['Plant','Seed','TreeSeed','Fungus','TreeLeaf'];assert not a['actualFirstVerticalTransferAtHydratedZeroNRoot']
    for ds in (ad,bd):
        for day,d in enumerate(ds):
            assert d['actualDay']==day and d['actualTick']==day*9600
            assert d['actualMaterialLedger']==ledger and sum(d['actualWaterCompartments'])==ledger[0] and sum(d['actualMineralCompartments'])==ledger[1]
            v,z,c=d['actualNativePaidVertical'];assert v>=z>=c>=0
            assert set(d['actualCumulativeMiteMeals'])==set(meals)
            for row in d['actualCumulativeMiteMeals'].values():
                assert len(row)==8 and row[0]==row[1]+row[2] and min(row)>=0
            if day:
                old=ds[day-1]
                assert all(x>=y for x,y in zip(d['actualNativePaidVertical'],old['actualNativePaidVertical']))
                assert all(x>=y for n in meals for x,y in zip(d['actualCumulativeMiteMeals'][n],old['actualCumulativeMiteMeals'][n]))
            assert d['actualParentBornGrassSeedGerminations']<=d['actualGrassSeedGerminations'] and d['actualParentBornGrassSeedGerminations']<=d['actualAllTrueDirectGrassSeeds']
    for x,y in zip(ad,bd):
        assert x['actualNativePaidVertical']==[0,0,0]
        if y['actualNativePaidVertical'][0]==0:
            assert x==y, 'actual no-policy-activation prefix must be identical'
    q=b['actualFirstVerticalTransferAtHydratedZeroNRoot']
    if q:
        aa,ab,ba,bb=q['actualUpperBefore'],q['actualUpperAfter'],q['actualLowerBefore'],q['actualLowerAfter']
        assert all(x['species']=='Soil'for x in [aa,ab,ba,bb])
        assert aa['ra']==0 and ba['ra']-aa['ra']>=2 and aa['rb']>0 and ba['rb']>0
        assert ab['ra']==aa['ra']+1 and bb['ra']==ba['ra']-1 and ab['rb']==aa['rb'] and bb['rb']==ba['rb']
        assert q['actualUpperTemperature']>0 and q['actualLowerTemperature']>0 and q['actualHostedHydratedZeroNPlantContacts']>0
        assert bd[-1]['actualNativePaidVertical'][2]>0
    else:assert bd[-1]['actualNativePaidVertical'][2]==0
    keys=['actualAllTrueDirectGrassSeeds','actualTrueDirectGrassSeedsCurrentlyLiving','actualGrassSeedGerminations','actualParentBornGrassSeedGerminations','actualTrueSeedIdentityEaten','actualLivingPlantOwners','actualPlantOwnerCount','actualCumulativePlantOwnerObservedLifeTicks','actualGrassOwnerEndings','actualLivingGrassCells','actualEdibleGrassCells','actualAllTrueMiteBirths','actualLivingMiteOwners','actualMiteOwnerCount','actualCumulativeMiteOwnerObservedLifeTicks','actualAllTruePredatorBirths','actualNaturalArrivals','actualGrassMineralFlow','actualNativePaidVertical','actualMineralCompartments']
    m={k:[ad[-1][k],bd[-1][k]] for k in keys}
    for k in ['actualLivingGrassCells','actualEdibleGrassCells']:
        m[k+'AllDays']=[sum(d[k]for d in ds)for ds in [ad,bd]];m[k+'Days9To16']=[sum(d[k]for d in ds[9:17])for ds in [ad,bd]]
    for n in ['Plant','Seed','TreeSeed','Fungus','TreeLeaf']:
        m['actualMiteMeals_'+n]=[ad[-1]['actualCumulativeMiteMeals'][n],bd[-1]['actualCumulativeMiteMeals'][n]]
        m['actualMiteMealsDays9To16_'+n]=[[v-w for v,w in zip(ds[-1]['actualCumulativeMiteMeals'][n],ds[8]['actualCumulativeMiteMeals'][n])]for ds in [ad,bd]]
    return {'environment':o['environment'],'recipe':o['recipe'],'seed':o['seed'],'actualSource':(p/'source').read_text().splitlines(),'actualOpeningSHA':sha(p/'opening.json'),'actualNativeBinary':(p/'binary.sha256').read_text().strip(),'actualMineralWaterLedger':ledger,'actualFirstVerticalTransferAtHydratedZeroNRoot':q,'actualComparisonBaselineCandidate':m,'actualNoF0TenXClaim':True,'actualNoMineralParticleIdentityClaim':True,'actualNoUniversalDefaultClaim':True}
if sys.argv[1]=='field':
    p=Path(sys.argv[2]);(p/'comparison.json').write_text(json.dumps(compare(p),sort_keys=True,indent=2)+'\n')
elif sys.argv[1]=='summary':
    raw,out=map(Path,sys.argv[2:]);out.mkdir(exist_ok=True);rows=[]
    for p in sorted(raw.iterdir()):
        seal(p);r=compare(p);assert data(p/'comparison.json')==r;rows.append(r)
    assert {(r['environment'],r['recipe'])for r in rows}=={(e,s)for e in ['grassland','wetland']for s in ['default','seed-free']}
    assert len({tuple(r['actualSource'])for r in rows})==len({r['actualNativeBinary']for r in rows})==1
    (out/'summary.json').write_text(json.dumps({'actualFourNewSixteenDayHoldoutPairs':rows,'actualNoF0TenXClaim':True,'actualNoDefaultReleaseClaim':True},sort_keys=True,indent=2)+'\n')
else:raise SystemExit('mode')
