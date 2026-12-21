"""Exact paired mechanism screen, never a production qualification."""
import collections,json,re,sys
from pathlib import Path

raw=Path(sys.argv[1]);dst=Path(sys.argv[2]);lab=Path(__file__).resolve().parent
pre=json.loads((lab/'fungus_wait_frozen.json').read_bytes())
historic=json.loads((lab/'historic.json').read_bytes())['worlds']
assert len(historic)==8
def match(text,prefix):
    return [json.loads(x[len(prefix)+1:]) for x in text if x.startswith(prefix+" ")]
def lost(a,b,units,percent):
    return a-b>=units and (a-b)*100>percent*a
def load(lane,arm):
    f=raw/f'fungus-paired-{lane}-{arm}'
    r=(f/'run.log').read_text().splitlines()
    assert f'FUNGUS_WAIT_COMPLETE {lane}' in r
    if lane==0:assert r.count('FUNGUS_WAIT_PARITY on_off_exact_both_modes_day0_through_day8')==1
    modes=[False,True] if lane<8 else [False]
    def split(prefix):
        groups={k:[] for k in modes}
        for q in match(r,prefix):
            assert q['lane']==lane and q['ageOff'] in modes;groups[q['ageOff']].append(q)
        return groups
    openings,dailies,families,closes=(split(f'FUNGUS_WAIT_{k}') for k in ('OPEN','DAY','COLONY','CLOSE'))
    out={}
    for off in modes:
        open_,=openings[off];close,=closes[off];days=dailies[off]
        assert open_['days']==close['days']==28
        assert [q['day'] for q in days]==list(range(29))
        previous=[0]*6
        for i,z in enumerate(days):
            assert z['time']==open_['start']+i*9600
            assert z['budget']==open_['budget'] and sum(z['waterPhases'])==z['budget'][0]
            assert len(z['rooted'])==2 and z['rooted'][0]>=z['rooted'][1]>=0
            assert len(z['meals'])==6 and all(a<=b for a,b in zip(previous,z['meals']))
            assert [sum(z['meals'][:5]),z['meals'][5]]==z['native'][:2]
            previous=z['meals']
        assert close['end']==days[-1]['time'] and close['trueEdibleAtLeast7']==days[-1]['trueEdibleAtLeast7']
        fungi={}
        for row in families[off]:
            assert row['id'] not in fungi and row['birth']>=open_['start']
            assert row['alive'] is (row['end'] is None)
            assert row['observed']==(row['end'][0] if row['end'] else close['end'])-row['birth']
            assert row['potential']==row['saved']+row['paid'] and (not row['saved'] or arm=='rest')
            for event in row['meals']:
                assert len(event)==5 and 0<event[-1]<=26 and row['birth']<=event[0]<=row['birth']+row['observed']
                assert event[3] in (0,1)
            fungi[row['id']]=row
        original={i:r for i,r in fungi.items() if r['birth']==open_['start'] and r['parent'] is None and not r['arrival']}
        assert len(original)==(4 if lane<8 else 0)
        assert sum(r['fedChildSampledAtLeast1'] for r in fungi.values())==close['realObservedFungusF1Food']
        if lane<4 and arm=='stock':
            h=historic[f"{lane}:{'off' if off else 'on'}"]
            actual=[dict(day=q['day'],time=q['time'],budget=q['budget'],waterPhases=q['waterPhases'],
                stock=q['stock'],foundersAlive=q['guild']['originalAlive'],native=q['native']) for q in days]
            assert actual==h,(lane,off,'observer changed stock vs prior pinned reference')
        out[off]=(open_,days,fungi,original,close)
    if lane<8:
        a,b=(dict(r[0]) for r in out.values())
        a.pop('ageOff');b.pop('ageOff')
        assert a==b,(lane,'starting state differs from normal apart from expiry flag')
    return out

bad=[];rows=[];fresh_proof=set();fresh_map_native_resumption=set();founder_material=[]
for lane in range(12):
    old=load(lane,'stock');new=load(lane,'rest')
    for off in old:
        opening,a,af,ao,az=old[off]
        opened,b,bf,bo,bz=new[off]
        assert opening==opened and set(ao)==set(bo)
        a0,a1=a[0],a[-1];b0,b1=b[0],b[-1]
        role_names=['grass','mite','fungus','predator']
        flags=[]
        for i,k in enumerate(role_names):
            if lost(a1['guild']['originalObserved'][i],b1['guild']['originalObserved'][i],9600,10):
                flags.append(f'{k}: original cohort days')
            if lost(a1['guild']['originalDirectBirths'][i],b1['guild']['originalDirectBirths'][i],3,20):
                flags.append(f'{k}: true direct original births')
        if lost(az['trueNonImmigrantSeeds'],bz['trueNonImmigrantSeeds'],3,20):
            flags.append('total physically born non-immigration seed')
        if lost(az['trueEdibleAtLeast7'],bz['trueEdibleAtLeast7'],2,20):
            flags.append('actual rooted edible at age at least seven days')
        if lost(az['realObservedFungusF1Food'],bz['realObservedFungusF1Food'],1,20):
            flags.append('independent fungus offspring attaining actual meals and live one day')
        for k in range(4):
            lo,hi=k*7,k*7+7
            for m,name in enumerate(['grass bites','grass seeds eaten','tree leaves eaten','tree seeds eaten','fungi eaten','mites eaten']):
                if lost(a[hi]['meals'][m]-a[lo]['meals'][m],b[hi]['meals'][m]-b[lo]['meals'][m],4,25):
                    flags.append(f'{name}: week {k+1}')
            if lost(sum(x['rooted'][1] for x in a[lo+1:hi+1]),
                    sum(x['rooted'][1] for x in b[lo+1:hi+1]),10,25):
                flags.append(f'rooted edible tissue samples: week {k+1}')
        newer=[]
        for i,r in bo.items():
            last=ao[i]['end']
            if not last or last[1]!='Exhausted' or not r['saved']:continue
            first=r['firstSaved'][0]
            resumed=[x for x in r['meals'] if x[0]>last[0] and x[0]>first]
            if resumed and r['observed']-ao[i]['observed']>=2400:
                newer.append(dict(id=i,priorDeath=last[0],firstExactChargeSpared=first,
                                  treatmentTrueLaterDigest=resumed[0],observedGain=r['observed']-ao[i]['observed']))
        native_resumption=0
        for row in bf.values():
            if not row['arrival'] or not row['saved']:continue
            first=row['firstSaved'][0]
            if row['observed']>=9600 and any(y[0]>first for y in row['meals']):
                native_resumption+=1
        if not off and 4<=lane<8 and newer and not flags:fresh_proof.add(lane)
        if lane>=8 and native_resumption and not flags:fresh_map_native_resumption.add(lane)
        if flags:bad.append([lane,off,flags])
        if lane<8:founder_material.append([lane,off,sum(r['observed'] for r in ao.values()),sum(r['observed'] for r in bo.values())])
        rows.append(dict(lane=lane,ageOff=off,case=opening['recipe'],
                         trueSameFounderRecoveryAfterStock=newer,
                         naturalFungusRetainedFoodAfterActualChargeReduction=native_resumption,
                         physicalChargeTotalStock=sum(x['paid'] for x in af.values()),
                         physicalChargeTotalTreatment=sum(x['paid'] for x in bf.values()),
                         exposedTreatmentIds=sum(bool(x['saved']) for x in bf.values()),
                         materialRegressions=flags,
                         trueNonImmigrantSeeds=[az['trueNonImmigrantSeeds'],bz['trueNonImmigrantSeeds']],
                         trueEdibleAtLeast7=[az['trueEdibleAtLeast7'],bz['trueEdibleAtLeast7']],
                         trueFungusOffspringWithFood=[az['realObservedFungusF1Food'],bz['realObservedFungusF1Food']]))
decision='VALID_BOUNDED_POSITIVE_ECOLOGY_SCREEN_ONLY' if not bad and len(fresh_proof)>=2 and fresh_map_native_resumption else (
         'VALID_FOODWEB_OR_COHORT_REGRESSION' if bad else 'VALID_TOO_LITTLE_REAL_RECOVERY')
report=dict(status=decision,recoveryVerifiedFreshMatchedNormal=sorted(fresh_proof),
            freshNaturalWithRealFoodAfterWait=sorted(fresh_map_native_resumption),
            materialRegressions=bad,knownReferenceMatchedDailyCases=8,founderFungusObservedSums=founder_material,laneRows=rows,
            publicQualification=False,life120Qualified=False,grassRepro10Qualified=False)
dst.write_text(json.dumps(report,sort_keys=True,indent=2)+"\n")
print(json.dumps(report,sort_keys=True))
sys.exit(0 if decision=='VALID_BOUNDED_POSITIVE_ECOLOGY_SCREEN_ONLY' else 3)
