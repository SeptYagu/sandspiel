"""Frozen paired physiological prerequisite. No new physical seeds in this job."""
from pathlib import Path
import json, re, sys
p=Path(sys.argv[1]); lines=p.read_text().splitlines()
def records(label):
    matcher=re.compile(r'(?:^|^test [A-Za-z0-9_:]+ \.\.\. )'+label+r' ')
    return [json.loads(line[m.end():]) for line in lines if (m:=matcher.match(line))]
r,neg=records('R69_OF'),records('R69_NEG')
assert len(r)==16 and len(neg)==3
assert {v['case']:v['condition'] for v in neg}==dict(dry=2,frozen=4,no_bed=1)
assert all(v['stockSeedRetained'] and v['noBirth'] and v['closedWholeWaterAndMineral'] for v in neg)
labels='spring-light spring-dusk spring-night summer-wet-bed summer-modest-bed autumn-wet-bed autumn-night organic-over-supported-soil'.split()
def viable(days):
    return bool(days and days[1]['physical'][1]>0 and days[-1]['physical'][1]>0 and days[-1]['physical'][2]>0)
out=[]
for name in labels:
    a=[x for x in r if x['case']==name]
    assert len(a)==2 and [x['simpleSmallArm'] for x in a]==[False,True]
    s,t=a
    for k in ('start','rng','originalSeedCarriedWater','openingWater','nativeOpeningWholeN','trueNativeSeedGermination'):
        assert s[k]==t[k],(name,k)
    assert s['originalSeedCarriedWater']==1
    assert t['modeledOpeningQuarterN']==4*s['nativeOpeningWholeN']-3
    assert s['modeledOpeningQuarterN']==4*s['nativeOpeningWholeN']
    for n,x in enumerate(a):
        assert x['realOpeningSeedEnergy']==(30,19)[n] and x['testsDoNotImplementFractionalSeeds']
        ds=x['dayZeroToSeven'];tr=x['transfer']
        assert (x['trueNativeSeedGermination'] is None)==(ds is None)==(tr is None)
        if not ds:
            continue
        assert len(ds)==8 and all(y['ageHint']==ds[0]['ageHint']+9600*i for i,y in enumerate(ds))
        assert tr['physicalChildWater']==2 and tr['seedWaterBefore']==1
        assert tr['physicalChildReserve']==(1,0)[n]
        assert tr['onlyTestEnergyDebit']==(0,36)[n]
        assert tr['afterPlantEnergy']==(55,19)[n]
        assert tr['effectiveFixedBedQuarter']==(0,1)[n]
        assert tr['afterNativeWholeN']==x['nativeOpeningWholeN']-n
        assert all(y['wholeWater']==x['openingWater'] and
            y['modeledEffectiveQuarterN']==x['modeledOpeningQuarterN'] and
            y['nativeWholeN']==tr['afterNativeWholeN'] for y in ds)
    if s['transfer']:
        for k in ('stockCommittedBed','preBed','preBedTemperature','actualDaylightAtBirth','rngAfterGermination'):
            assert s['transfer'][k]==t['transfer'][k],(name,k)
    out.append(dict(case=name,ambientDaylightAtBirth=s['transfer']['actualDaylightAtBirth'] if s['transfer'] else None,
        stockAlive=viable(s['dayZeroToSeven']),smallStateAlive=viable(t['dayZeroToSeven']),
        stockDay7=s['dayZeroToSeven'][-1] if s['dayZeroToSeven'] else None,
        smallStateDay7=t['dayZeroToSeven'][-1] if t['dayZeroToSeven'] else None,
        actualGermination=t['trueNativeSeedGermination']))
assert all(x['stockAlive'] for x in out), 'Frozen ordinary paired reference must reach same-owner rooted edible day7.'
dark=[x for x in out if x['ambientDaylightAtBirth']<35]
assert len(dark)==3, 'Frozen natural low ambient light strata must be represented.'
good=[x for x in out if x['smallStateAlive']]
advance=(len(good)>=6 and sum(x['smallStateAlive'] for x in dark)>=2 and
    {'spring-light','summer-wet-bed','autumn-wet-bed'}.issubset({x['case'] for x in good}))
label='R69_POST_ACTIVATION_FEASIBLE_NOT_SMALL_PARTICLE' if advance else 'R69_POST_ACTIVATION_NOT_ESTABLISHED'
result=dict(label=label,distinctPhysicalSmallSeeds=0,actualYieldIncrease=None,productionAuthorized=False,
            realNativeGerminations=len([x for x in r if x['trueNativeSeedGermination']]),
            stablePostActivationCases=len(good),stablePostActivationDarkCases=sum(x['smallStateAlive'] for x in dark),
            results=out,negative=neg)
Path(sys.argv[2]).write_text(json.dumps(result,sort_keys=True,indent=2)+'\n')
print(label)
