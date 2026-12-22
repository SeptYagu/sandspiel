"""Separate stock physiology and architecture eligibility; do not count any seed output."""
import json, pathlib, re, sys
p=pathlib.Path(sys.argv[1]); lines=p.read_text().splitlines()
def marker(label):
    prefix = re.compile(r'(?:^|^test [A-Za-z0-9_:]+ \.\.\. )' + label + r' ')
    out=[]
    for line in lines:
        hit=prefix.match(line)
        if hit:
            out.append(json.loads(line[hit.end():]))
    return out
r=marker('R67_A1'); neg=marker('R67_A1_NEGATIVE')
assert len(r)==24 and len(neg)==3
assert {x['case']:x['condition'] for x in neg}=={'dry':2,'frozen':4,'no_bed':1}
assert all(x['stockSeedRetained'] and x['noBirth'] and x['closedWholeWaterAndMineral'] for x in neg)
cases=['spring-light-dry-seed','spring-dusk-dry-seed','spring-night-dry-seed','summer-wet-bed',
       'summer-modest-bed','autumn-wet-bed','autumn-night-carried-water','organic-over-supported-soil']
strong={'spring-light-dry-seed','summer-wet-bed','autumn-wet-bed'}
def good(rows):
    return bool(rows is not None and rows[1]['physical'][1]>0 and
                rows[7]['physical'][1]>0 and rows[7]['physical'][2]>0)
def gate(group, mode):
    evidence = [x for x in group if x['energy'][str(mode)]['rootAndEdible']]
    native_night=any(x['physicalGerminationDaylight']<35 and not x['originalWater'] for x in evidence)
    seasons=strong.issubset({x['case'] for x in evidence})
    return dict(rootedEdible=len(evidence),strongThreeSeasons=seasons,zeroCarriedWaterNightPositive=native_night,
                materialEnoughToContinue=len(evidence)>=6 and seasons and native_night)
merged=[]; seed_energy={None:30,7:7,8:8}
for c in cases:
    group=[x for x in r if x['case']==c]
    assert len(group)==3
    modes={x['modeledEnergyLimit']:x for x in group}
    assert set(modes)==set(seed_energy)
    assert len({(x['start'],x['rng'],x['originalSeedCarriedWater']) for x in group})==1
    assert all(x['closedWholeWaterAndMineral'] and x['testsDoNotImplementFractionalSeeds'] for x in group)
    stock=modes[None]
    assert all(x['trueNativeSeedGermination']==stock['trueNativeSeedGermination'] for x in group)
    for e,row in modes.items():
        assert row['realOpeningSeedEnergy']==seed_energy[e]
        days=row['dayZeroToSeven']
        assert (row['trueNativeSeedGermination'] is None)==(days is None)
        if days is not None:
            assert len(days)==8 and row['transfer']['physicalChildWater']>=1
            assert row['transfer']['physicalChildReserve']>=1
            assert row['transfer']['onlyTestDebit']==(55-e if e is not None else 0)
            assert all(v['ageHint']==days[0]['ageHint']+9600*i for i,v in enumerate(days))
    v={'case':c,'originalWater':stock['originalSeedCarriedWater'],
       'physicalGerminationDaylight':stock['transfer']['actualDaylightAtBirth'] if stock['transfer'] else 100,
       'stockRootAndEdible':good(stock['dayZeroToSeven']),
       'energy':{str(e):dict(rootAndEdible=good(row['dayZeroToSeven']),
                      day7=row['dayZeroToSeven'][7] if row['dayZeroToSeven'] else None)
           for e,row in modes.items() if e is not None}}
    merged.append(v)
stable=[x for x in merged if x['stockRootAndEdible']]
e7=gate(stable,7);e8=gate(stable,8)
# Architecture stop/go, not an ecology pass or an estimate of an actual seed yield.
status=('R67_A1_FRONTIER_OPENS_NEXT_ARCHITECTURE_GATE' if e7['materialEnoughToContinue']
        else 'R67_A1_E7_PHYSIOLOGY_NOT_ESTABLISHED')
o=dict(status=status,caseResults=merged,ordinaryStockRootedEdible=len(stable),E7=e7,E8=e8,negative=neg,
       addedRealSeeds=0,tinyParticlesImplemented=False,releaseAuthorized=False,
       scope="Real time, stock independent germination, real wet substrate draws, test-only exact founding energy debit before next normal phase.")
pathlib.Path(sys.argv[2]).write_text(json.dumps(o,sort_keys=True,indent=2)+'\n')
print(status)
