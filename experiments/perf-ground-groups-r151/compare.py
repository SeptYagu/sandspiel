from pathlib import Path
from statistics import median
import json,sys
a,b,out=map(Path,sys.argv[1:])
p=json.loads(a.read_bytes());t=json.loads(b.read_bytes())
cases=('grass300','wet450','active300','active450','interrupted450','empty300')
assert p["patterns"]==1152 and [r['case'] for r in p["nativeExact"]]==list(cases)
for r in p["nativeExact"]:
    assert r["steps"]==7200 and r["checkpoints"]>=225 and r["exactNativePair"] is True
    assert r["absoluteTicks"][1]-r["absoluteTicks"][0]==7200
assert len(t['timings'])==len(cases)*2
m={}
for r in t['timings']:
    c,mode=r['case'],r['mode'];assert c in cases and mode in ('index-only','whole-native') and (c,mode) not in m
    assert r['units']==(640 if mode=='index-only' else 768)
    q=r['pairsNs'];assert len(q)==9 and all(len(x)==2 and min(x)>0 for x in q)
    gains=[(base-candidate)/base for base,candidate in q]
    m[c,mode]=dict(case=c,mode=mode,unitsEach=r['units'],pairedWins=sum(g>0 for g in gains),
       baselineMedianNs=median(x[0] for x in q),candidateMedianNs=median(x[1] for x in q),
       medianMatchedImprovement=median(gains),pairsNs=q)
positive=[]
for name in cases[:2]:
    idx=m[name,'index-only'];full=m[name,'whole-native']
    if idx['medianMatchedImprovement']>=.12 and idx['pairedWins']>=7 \
        and full['medianMatchedImprovement']>=.01 and full['pairedWins']>=6:
        positive.append(name)
no_regression=all(m[name,'whole-native']['medianMatchedImprovement']>=-.03 for name in cases)
ok=len(positive)==2 and no_regression
r=dict(status="R151_NATIVE_SOFTWARE_ADVANCE_NOT_DEVICE" if ok else "R151_NATIVE_NO_STABLE_GAIN",
        sameNative=p,measured=list(m.values()),twoRequiredRealPositive=positive,noNativeRegression=no_regression,
        notBrowserOrPhysicalDevice=True,notPublicRelease=True)
out.write_text(json.dumps(r,sort_keys=True,indent=2)+'\n')
print(r['status']);sys.exit(0 if ok else 2)
