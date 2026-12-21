from pathlib import Path
from hashlib import sha256
import json, os, sys

PARENT='e5f511a93859433631844f7166719b44f4cc9329'
EXPECT=['.github/workflows/test-colonization-real-prey-1545.yml']+[
    'experiments/colonization-real-prey-1545/'+s for s in ('PREREG.md','check.py','guard.rs','prey.patch')]
def audit(p,arm):
    assert {q.name for q in p.iterdir()}=={'meta.txt','scope.txt','run.log','evidence.sha256'}
    seen=set()
    for l in (p/'evidence.sha256').read_text().splitlines():
        h,n=l.split('  ',1)
        assert n not in seen and n in {'meta.txt','scope.txt','run.log'} and not (p/n).is_symlink()
        assert sha256((p/n).read_bytes()).hexdigest()==h
        seen.add(n)
    assert seen=={'meta.txt','scope.txt','run.log'} and (p/'scope.txt').read_text().splitlines()==EXPECT
    assert (p/'meta.txt').read_text().splitlines()[:3]==[os.environ['GITHUB_SHA'],PARENT,arm]
    log=(p/'run.log').read_text().splitlines()
    assert any(row.startswith('test result: ok. 1 passed; 0 failed;') for row in log)
    q=[json.loads(x.split(' ',1)[1]) for x in log if x.startswith('COLONY_FOOD_GUARD ')]
    p,=[json.loads(x.split(' ',1)[1]) for x in log if x.startswith('COLONY_FOOD_ACTUAL_PHASE ')]
    assert [z['fixture'] for z in q]==list(range(11)) and all(z['trueParentReproduction']==0 for z in q)
    assert p['mainRngUnchanged'] is True and p['parentBirthsAttributed'] is False
    assert 0<p['offered'][0] and p['offered']==[p['offered'][0]]*3
    return q,p
def main(raw,out):
    assert {x.name for x in raw.iterdir()}=={'colony-food-stock','colony-food-prey'}
    a,b=audit(raw/'colony-food-stock','stock'),audit(raw/'colony-food-prey','prey')
    for r,s in zip(a[0],b[0]):
        if r['fixture'] in (0,1,4):
            assert r['shape']=='Predator' and r['placed'] is True
            assert s['shape']=='Empty' and s['placed'] is False
            assert s['originalResource']==s['remainingResource']
            assert r['rng']==s['rng'] and (r['water'],r['mineral'])==(s['water'],s['mineral'])
        else:assert r==s
    assert a[0][2]['shape']=='Predator' and a[0][3]['shape']=='Mite'
    assert [r['shape'] for r in a[0][8:]]==['Seed','Fungus','TreeSeed']
    chance=a[1]['offered']
    assert chance==b[1]['offered'] and a[1]['arrivals']==chance
    assert b[1]['arrivals']==[0,0,chance[2]]
    out.write_text(json.dumps(dict(verdict='MECHANIC_ONLY',trueNativeDraws=chance,stock=a,prey=b),sort_keys=True,indent=2)+'\n')
    print('COLONY_FOOD_MECHANIC_ONLY',chance,a[1]['arrivals'],b[1]['arrivals'])
if __name__=='__main__':main(*map(Path,sys.argv[1:]))
