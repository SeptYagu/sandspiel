"""Strict native guard artifact comparison; no gameplay or deployment."""
from pathlib import Path
from hashlib import sha256
import json,os,re,sys
def read(raw,name):
    p=raw/name
    assert {x.name for x in p.iterdir()}=={'meta.txt','run.log','scope.txt','evidence.sha256'}
    sums=dict((n,d) for d,n in (x.split('  ',1) for x in (p/'evidence.sha256').read_text().splitlines()))
    assert set(sums)=={'meta.txt','run.log','scope.txt'}
    for n,d in sums.items():assert sha256((p/n).read_bytes()).hexdigest()==d
    m=(p/'meta.txt').read_text().splitlines()
    assert m[:3]==[os.environ['GITHUB_SHA'],'7e7b5b9734f8a92121634dd1efa356bfc11af60b',name.rsplit('-',1)[-1]]
    assert re.fullmatch('[0-9a-f]{64}  crate/Cargo.lock',m[3])
    txt=(p/'run.log').read_text()
    rows=[json.loads(l.split(' ',1)[1]) for l in txt.splitlines() if l.startswith('WOOD_COLD_GUARD ')]
    assert 'test result: ok. 1 passed; 0 failed;' in txt
    assert [q['fixture'] for q in rows]==list(range(10))
    for q in rows:
        assert q['stockResourcesBefore']==q['stockResourcesAfter'] and q['realGerminationOwner'] is True
        assert len(q['rng'])==3
        assert q['hasOriginalStem'] is (q['fixture'] not in (5,8,9))
    return rows
def main(raw,out):
    assert {q.name for q in raw.iterdir()}=={'wood-cold-stock','wood-cold-stem'}
    a=read(raw,'wood-cold-stock');b=read(raw,'wood-cold-stem')
    assert a[1:]==b[1:]
    z,c=a[0],b[0]
    assert z['before']==c['before'] and z['temperature']==c['temperature']==-7 and c['stage']==0
    assert z['after'][1]==26 and c['after'][1]==27
    assert z['after'][:1]+z['after'][2:]==c['after'][:1]+c['after'][2:]
    assert {k:v for k,v in z.items() if k!='after'}=={k:v for k,v in c.items() if k!='after'}
    assert a[1]['before'][1]==27 and a[1]['after'][1]==26 and a[1]['phase']==288
    assert a[2]['temperature']==2 and a[3]['before'][2]&15==0 and a[4]['temperature']==-9
    assert a[5]['temperature']==-24 and a[7]['stage']==2 and a[8]['stage']==3
    out.write_text(json.dumps(dict(status='MECHANISM_ONLY',stock=a,stem=b,protectedPaidTick=1,
        identicalNegatives=9,nativeOnly=True,realEcologicalBenefit=None),sort_keys=True,indent=2)+'\n')
    print('WOOD_COLD_MECHANISM_ONLY affected=1 unchanged_controls=9')
if __name__=='__main__':main(*map(Path,sys.argv[1:]))
