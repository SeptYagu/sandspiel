from pathlib import Path
import json,sys
a,b=map(Path,sys.argv[1:]);raw=json.loads(a.read_bytes())
assert raw['experimentalOnly'] is True
labels=('wet-seed-bed','wet-seed-bed','first-drink','second-drink','donor-has-spare','cold-shoot','deep-donor')
assert len(raw['physicalCases'])==len(labels)
seeds=set()
report=[]
for ix,(case,name) in enumerate(zip(raw['physicalCases'],labels)):
    x,y=case['stock'],case['test']
    assert x['case']==y['case']==name and x['enabled'] is False and y['enabled'] is True
    for k in ('rng','initialWN','soil','grass','loadWaterSoilWSoilNBefore'):assert x[k]==y[k]
    assert case['sameNativeStart'] is True
    water,wet,mineral=x['loadWaterSoilWSoilNBefore']
    assert x['loadWaterSoilWSoilNAfterTransport']==[water+1,wet-1,mineral]
    if ix>=2:
        assert x['loadWaterSoilWSoilNAfterTransport']==y['loadWaterSoilWSoilNAfterTransport']
        assert not x['exactNativeEvent'] and not y['exactNativeEvent']
        assert x['actualNewPlant'] is None and y['actualNewPlant'] is None and case['sameAfterTransport'] is True
        qualified=True
    else:
        assert x['loadWaterSoilWSoilNBefore']==[2,1,2]
        assert y['loadWaterSoilWSoilNAfterTransport']==[2,1,2]
        assert len(x['exactNativeEvent'])==len(y['exactNativeEvent'])==1 and case['sameAfterTransport'] is False
        t,u=x['exactNativeEvent'][0],y['exactNativeEvent'][0]
        assert t[:-1]==u[:-1] and tuple(t[1:6])==(x['grass'],x['soil'],2,1,18) and t[-1] is False and u[-1] is True
        assert x['seedRetained'] is True and x['actualNewPlant'] is None
        res=y['actualNewPlant']
        qualified=res is not None
        if qualified:
            seed,kid,original,pos,draw,stamp,finish=res
            assert seed>original and kid>seed and original==t[0] and pos+1==x['soil']
            assert 1<=draw<=64 and stamp>0 and finish[1]=='Germinated'
            assert y['seedRetained'] is False
        seeds.add(x['rng'])
    report.append({'context':name,'actualPhysicalRuleQualified':qualified,'witness':case})
assert len(seeds)==2
ok=all(x['actualPhysicalRuleQualified'] for x in report)
result={'status':'R149_REAL_DONOR_WATER_AND_TRUE_SEED_PAID_NOT_FIELD' if ok else 'R149_NO_REAL_NATIVE_SEED_RESCUE',
        'experimentalOnly':True,'nativePhysicsOnly':True,'cases':report}
b.write_text(json.dumps(result,sort_keys=True,indent=2)+'\n')
print(result['status']);sys.exit(0 if ok else 2)
