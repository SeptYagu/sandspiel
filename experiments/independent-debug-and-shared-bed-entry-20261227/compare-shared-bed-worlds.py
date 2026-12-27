#!/usr/bin/env python3
"""Stage B: only after independent genuine new ON WASM build approved.
Replays exact old case generators with new engine, never reruns or relabels
archived stock observations. No network, publication, refs or user PC.
"""
from pathlib import Path
import argparse, base64, hashlib, json, lzma, re, subprocess, time
S='87c818e03d87c709eb87b3eeb3b474c7579de770cd76b3e88d8b4858f950744d'
sha=lambda b:hashlib.sha256(b).hexdigest()
def gitblob(b):return hashlib.sha1(b'blob '+str(len(b)).encode()+b'\0'+b).hexdigest()
STEMS=('sand-shared-bed-parent-preemption','sand-shared-bed-viable-parent-preemption')
SOURCE_SHA=('17d3427ef7b3438db7b232675eb7679e3db682c2c4c0665c3cf5b28cb6eb58a7','134e81fb190e76de15761c182b21d019987c329104c6045992b3b407cd975716')
RAW_SHA=('ab8b4ce94a1bbfba262f78eada2e6b0dab3525429e2ff4ce31cb25ede24bcb18','7f93dd8798db1d80c1e2c47b2b47ed742fee759be850a046516590f2f9a96cb1')
MANIFEST_GIT='5fa6cc1cb45c5bd412f4cf6af4ad1638e5cc353b'
def verify_archive(archive,k):
    mf=(archive/'manifest.json').read_bytes()
    assert gitblob(mf)==MANIFEST_GIT
    manifest=json.loads(mf)
    stem=STEMS[k]
    encoded=next(x for x in manifest['data'] if x['path']==stem+'-20261227-actual.ndjson')
    path=archive/(stem+'-native-20261227.cjs')
    rawsrc=path.read_bytes()
    src=next(x for x in manifest['originals'] if x['path']==path.name)
    assert len(rawsrc)==src['bytes'] and sha(rawsrc)==src['sha256']==SOURCE_SHA[k]
    assert gitblob(rawsrc)==src['git']
    z=base64.b64decode((archive/encoded['encodedPath']).read_bytes(),validate=False)
    assert len(z)==encoded['xzBytes'] and sha(z)==encoded['xzSHA256']
    raw=lzma.decompress(z)
    assert len(raw)==encoded['rawBytes'] and sha(raw)==encoded['rawSHA256']==RAW_SHA[k]
    assert gitblob(raw)==encoded['rawGit']
    return rawsrc,raw
def compare(old,new,newsha):
    a=[json.loads(x) for x in old.splitlines()]
    b=[json.loads(x) for x in new.splitlines()]
    assert len(a)==len(b) and len(a) in (8,9)
    results=[]
    for x,y in zip(a,b):
        assert x['factor']==y['factor'] and x['bed']==y['bed']
        assert x.get('lowHost')==y.get('lowHost')
        assert x['wasmSha256']==S and y['wasmSha256']==newsha
        assert x['worldCount']==y['worldCount']==len(x['rows'])==len(y['rows'])==256
        rowreport={}
        for u,v in zip(x['rows'],y['rows']):
            for key in ('mode','seed','flip','stock','hostInitial','bedInitial'):
                assert u[key]==v[key],key
            assert u['snap'][0]==v['snap'][0] # exact opening and RNG
            assert len(u['snap'])==len(v['snap'])==11
            assert [s['tick'] for s in u['snap']]==[s['tick'] for s in v['snap']]==[0,1,7,8,9,16,24,32,64,128,256]
            assert u['snap'][1]['parked']==v['snap'][1]['parked'] # real existing claim
            for row in (u,v):
                assert all(0<=q['realGermination']<=1 and not any(q['natural']) for q in row['snap'])
            m=rowreport.setdefault(u['mode'],{'count':0,'germOld':0,'germNew':0,'gain':0,'loss':0,
                     'actualHostCellPlantOld':0,'actualHostCellPlantNew':0,'hostCellPlantLoss':0,'hostCellPlantGain':0,
                     'tick8SoilMineralDrawOld':0,'tick8SoilMineralDrawNew':0,
                     'tick8BedDryOld':0,'tick8BedDryNew':0,'fullAllRowsIdentical':0})
            z,w=u['snap'][-1],v['snap'][-1]
            z8,w8=u['snap'][3],v['snap'][3]
            bo,bn=z['realGermination'],w['realGermination']
            h0,h1=z['host'][0]==11,w['host'][0]==11
            m['count']+=1;m['germOld']+=bo;m['germNew']+=bn;m['gain']+=bn>bo;m['loss']+=bn<bo
            m['actualHostCellPlantOld']+=h0;m['actualHostCellPlantNew']+=h1;m['hostCellPlantLoss']+=h0 and not h1;m['hostCellPlantGain']+=h1 and not h0
            m['tick8SoilMineralDrawOld']+=z8['nativeMineralFlow'][3];m['tick8SoilMineralDrawNew']+=w8['nativeMineralFlow'][3]
            m['tick8BedDryOld']+=z8['bed'][0]==22 and z8['bed'][2]==0;m['tick8BedDryNew']+=w8['bed'][0]==22 and w8['bed'][2]==0
            m['fullAllRowsIdentical']+=u==v
        results.append(dict(factor=x['factor'],initialLowHost=x.get('lowHost'),bed=x['bed'],modes=rowreport))
    return dict(worldCases=sum(x['worldCount'] for x in a),groups=results)
def main():
    p=argparse.ArgumentParser()
    p.add_argument('--verified-on-wasm',type=Path,required=True)
    p.add_argument('--on-sha256',required=True)
    p.add_argument('--archive',type=Path,required=True)
    p.add_argument('--out',type=Path,required=True)
    a=p.parse_args()
    assert re.fullmatch('[0-9a-f]{64}',a.on_sha256) and a.on_sha256!=S
    wasm=a.verified_on_wasm.resolve();assert sha(wasm.read_bytes())==a.on_sha256
    a.out.mkdir(parents=True,exist_ok=False) # preserve every earlier run
    summary={'scope':'actual new candidate ON matched to archived stock; no formal qualification',
             'stockWasmSHA256':S,'candidateWasmSHA256':a.on_sha256,
             'hostCellSpeciesIsNotIdentity':True,'directF0CriterionNotTested':True,'results':[]}
    for k,stem in enumerate(STEMS):
        source,old=verify_archive(a.archive,k)
        oldline=("const path='sand-r390-r391-r392-evidence-20261227/public-v330/867aef13b9199a2a132b.module.wasm',wanted='"+S+"';").encode()
        newline=('const path='+json.dumps(str(wasm))+',wanted='+json.dumps(a.on_sha256)+';').encode()
        assert source.count(oldline)==1
        newsource=source.replace(oldline,newline)
        assert newsource.replace(newline,oldline)==source
        candidate=a.out/(stem+'-candidate-exact.cjs');candidate.write_bytes(newsource)
        out=a.out/(stem+'-candidate-actual.ndjson')
        log=a.out/(stem+'-candidate-stderr.txt')
        res=a.out/(stem+'-resource.txt')
        started=time.monotonic()
        with out.open('xb') as o,log.open('xb') as e:
            status=subprocess.run(['/usr/bin/time','-v','-o',str(res),'node',str(candidate)],stdout=o,stderr=e,check=False).returncode
        meta=dict(sourceSHA256=sha(newsource),sourceOriginalSHA256=SOURCE_SHA[k],status=status,wallSeconds=time.monotonic()-started)
        (a.out/(stem+'-status.json')).write_text(json.dumps(meta,indent=2)+'\n')
        if status!=0:
            summary['results'].append(dict(stem=stem,actualStatus=meta,error='incomplete actual candidate, original archive untouched'))
            (a.out/'summary.json').write_text(json.dumps(summary,indent=2)+'\n')
            return status
        new=out.read_bytes()
        try:
            result=compare(old,new,a.on_sha256)
        except Exception as ex:
            summary['results'].append(dict(stem=stem,actualStatus=meta,error=str(ex),complete=False))
            (a.out/'summary.json').write_text(json.dumps(summary,indent=2)+'\n')
            raise
        summary['results'].append(dict(stem=stem,actualStatus=meta,oldRawSHA256=sha(old),newRawSHA256=sha(new),**result))
        (a.out/'summary.json').write_text(json.dumps(summary,indent=2)+'\n')
    assert sum(x['worldCases'] for x in summary['results'])==4352
    return 0
if __name__=='__main__':raise SystemExit(main())
