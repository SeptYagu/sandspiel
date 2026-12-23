from pathlib import Path
from hashlib import sha256
import json,os,sys
D,O=map(Path,sys.argv[1:]);startup=288000
H=lambda b:sha256(b).hexdigest()
cases=('winter-a','winter-b')
labels=('Wdirect','Wcontiguous','NfromSoil','WtoSteam','WfromDynamicTop4','WfromFixedTop4',
 'NfromDynamicTop4','NfromFixedTop4','WbeforeAtLeast2','WbeforeZero','WNarrowDonor1','NNarrowDonor1','solarVentsAtFixedTop')
def verify(p):
    manifest={}
    for line in (p/'evidence.sha256').read_text().splitlines():
        hash,name=line.split('  ./',1)
        assert '/' not in name and name not in manifest and H((p/name).read_bytes())==hash
        manifest[name]=hash
    assert set(manifest)=={p.name for p in p.iterdir() if p.name!='evidence.sha256'}
    ref=(p/'source').read_text().splitlines()
    assert ref[0]==os.environ['GITHUB_SHA'] and ref[2]=='0127a0eb063280737daaf1e87a01fd62d4c0063a'
    assert manifest['Cargo.lock']=='d9da96469540b2ca4a8849c567ef226e497addfd6c091976cdddef195b525dff'
    assert (p/'rustc.txt').read_text().strip()=='rustc 1.100.1 (20ddd0171 2026-11-25)'
    return ref,manifest
def read(p):return json.loads(p.read_bytes())
guard=D/'r148-prior-and-flux-guard'
ref,g=verify(guard)
assert g['guard.json']=='4669607ba8737760f7a4b44e9f38d644d62dba385d8ee0fc1af566a0c0f671b6'
assert g['guard-summary.json']=='111bbc34fdfda4e7a83a6488eec2c7466dcbaed46865c631823bdc2bb1460f25'
m=read(guard/'micro.json')
assert m['closed'] is True and tuple(m['terms'])==labels
assert m['directAndSolar'][:4]==[1,0,1,1] and m['contiguousOnly'][:4]==[0,1,0,0]
assert [None if x is None else x[4] for x in m['firstDirect']]==[0,None,2,3]
assert [None if x is None else x[4] for x in m['firstContiguous']]==[None,1,None,None]
assert {p.name for p in D.iterdir()}=={guard.name}|{f'r148-case-{i}' for i in cases}
measurement=[]
for c in cases:
    p=D/f'r148-case-{c}'
    r,x=verify(p);assert r==ref
    d=read(p/'flux.json')
    assert d['case']==c and tuple(d['terms'])==labels and d['relativeBound']==[91200,115200,201600,336000,403208]
    assert len(d['allActualModes'])==2
    out=[]; raw=[]
    for active,pair in enumerate(d['allActualModes']):
        a,b=pair['off'],pair['on']
        for k in ['case','start','normalOriginals','coldRest','physical','normalOriginalEnds','actualNewDirectSeeds','trueColdDueDebits']:
            assert a[k]==b[k]
        assert a['trace'] is None and a['observer'] is False and b['observer'] is True
        assert a['coldRest'] is bool(active) and a['case']==c and a['start']==startup and len(set(a['normalOriginals']))==100
        assert set(x[0] for x in a['normalOriginalEnds'])==set(a['normalOriginals']) and len(a['normalOriginalEnds'])==100
        assert all(startup<=t<=startup+403200 and isinstance(y,str) for _,(t,y) in a['normalOriginalEnds'])
        assert len(a['physical'])==43
        wn=a['physical'][0]['actualWN']
        for k,v in enumerate(a['physical']):
            assert v['day']==k and v['actualWN']==wn and len(v['fullState'])==64
            assert [sum(v['water']),sum(v['mineral'])]==wn
            assert v['dynamicTop4'][1:3]==[v['water'][4],v['mineral'][0]] and v['plants'][4]==v['mineral'][2]
        t=b['trace'];assert t['begin']==startup and t['fixedGround']==(10 if c=='winter-a' else 12)
        assert len(t['bins'])==5 and len(t['differentLoadedPlantOwners'])==5
        for ix,line in enumerate(t['bins']):
            assert len(line)==len(labels) and min(line)>=0
            Water=line[0]+line[1]; N=line[2]
            assert max(line[4],line[5],line[8]+line[9],line[10])<=Water and max(line[6],line[7],line[11])<=N and line[12]<=line[3]
            assert t['differentLoadedPlantOwners'][ix]<=line[8]
        for k,v in enumerate(t['nativeRealFirst']):
            if v is None:assert sum(q[k] for q in t['bins'])==0;continue
            tick,i,id,src,kind,w,n,rawra,rawrb,species,e=v
            assert startup<tick<=startup+403200 and tick%8==0 and kind==k
            assert 0<=w<=6 and 0<=n<=14 and min(i,id,src,e)>=0
            if k<2:assert species==22 and rawrb>0 and w<6
            if k==2:assert species==22 and rawra>0 and w>0 and n<4
            if k==3:assert species==0 and w>0
        raw.append(a);out.append({'bins':[dict(zip(labels,r)) for r in t['bins']], 'loadedOwners':t['differentLoadedPlantOwners'],
             'actualDirectSeeds':a['actualNewDirectSeeds'],'originalMeanDays':sum(e[0]-startup for _,e in a['normalOriginalEnds'])/960000,
             'dueCold':a['trueColdDueDebits'],'endingWN':wn,'actualFirst':t['nativeRealFirst']})
    a,b=raw
    assert a['physical'][0]==b['physical'][0]
    s,t=[q['bins'][1] for q in out]
    spring_w=(t['Wdirect']+t['Wcontiguous'])-(s['Wdirect']+s['Wcontiguous'])
    spring_loaded=t['WbeforeAtLeast2']-s['WbeforeAtLeast2']
    summaries={}
    for day in (9,10,12,21,35,42):
        x,y=a['physical'][day],b['physical'][day]
        delta=lambda k:[j-i for i,j in zip(x[k],y[k])]
        summaries[day]={k:delta(k) for k in ('fixedTop4','dynamicTop4','plants','water','mineral')}
    d42=summaries[42]
    def horizon(k):
        fixed=d42['fixedTop4'][k]; dynamic=d42['dynamicTop4'][k]
        if dynamic>=0:return "no_dynamic_deficit"
        if fixed>=0 or 5*abs(fixed)<=abs(dynamic):return "mainly_different_inventory_lens"
        if fixed<0 and 2*abs(fixed)>=abs(dynamic):return "fixed_horizon_also_depleted"
        return "mixed_horizons"
    exposure=min(q['dueCold'] for q in out)>100 and out[1]['actualDirectSeeds']>out[0]['actualDirectSeeds']
    physical_pulse=exposure and spring_w>=512 and spring_loaded>=128 and summaries[10]['plants'][1]>=256 and summaries[10]['dynamicTop4'][1]<0
    measurement.append({'case':c,'observationalParityEveryDay':True,'matchedColdPhenotype':exposure,
        'springExtraRootWater':spring_w,'springExtraAlreadyHydratedWater':spring_loaded,'truePulseScope':physical_pulse,
        'lateWHorizon':horizon(1),'lateNHorizon':horizon(2),'outcomes':out,'fixedAndDynamicDifferences':summaries,'nativeEvidence':x})
common=all(x['truePulseScope'] for x in measurement)
summary={'status':'R148_REPLICATED_CONTROLLED_ROOT_PULSE_NOT_GAIN' if common else 'R148_PULSE_NOT_REPLICATED',
         'source':ref,'guard':g,'observationalOnly':True,'distinctFromActualTransferAttributionWithinMixedSoil':True,
         'groups':measurement}
O.write_text(json.dumps(summary,sort_keys=True,indent=2)+'\n')
print(summary['status'])
sys.exit(0 if common else 2)
