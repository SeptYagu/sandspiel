"""Validate actual colonization and original ecology without optimizing gates."""
from hashlib import sha256
from pathlib import Path
import json,os,re,sys

BASE='e5f511a93859433631844f7166719b44f4cc9329'
ARMS=('stock','prey')
D=9600
TAG='colonization-real-prey-ecology-1555'
FILES=['PREREG.md','colony-candidate.patch','colony-observer.patch','compare.py','fauna-observer.patch','layout.mjs','native.rs']
ALLOW=[f'.github/workflows/test-{TAG}.yml']+[f'experiments/{TAG}/{n}' for n in FILES]
HEX=re.compile('[0-9a-f]{64}')
OLD=[9872,10304,10496,11976,11976]

def events(txt,marker):
    out=[]
    for l in txt.splitlines():
        if l.startswith(f'COLONY_SWEEP_{marker} '):out.append(json.loads(l.split(' ',1)[1]))
    return out

def read(raw,lane,arm):
    p=raw/f'prey-ecology-{lane}-{arm}'
    known={'scope.txt','meta.txt','run.log'}
    if lane>=6:known.add('setup.log')
    assert {x.name for x in p.iterdir()}==known|{'evidence.sha256'}
    seen=set()
    for line in (p/'evidence.sha256').read_text().splitlines():
        digest,k=line.split('  ',1)
        assert k in known and k not in seen and not (p/k).is_symlink()
        assert HEX.fullmatch(digest) and sha256((p/k).read_bytes()).hexdigest()==digest
        seen.add(k)
    assert seen==known
    assert (p/'scope.txt').read_text().splitlines()==ALLOW
    assert (p/'meta.txt').read_text().splitlines()[:4]==[os.environ['GITHUB_SHA'],BASE,str(lane),arm]
    txt=(p/'run.log').read_text()
    assert 'test result: ok. 1 passed; 0 failed;' in txt
    op,=events(txt,'OPEN');ds=events(txt,'DAY');arr=events(txt,'REAL_ARRIVAL');cl,=events(txt,'CLOSED')
    n=50 if lane<2 else 38 if lane<6 else 35
    ground_size=40 if lane<6 else (300 if lane%2==0 else 450)
    assert op['w']==ground_size
    assert op['h']==([26,26,25,25,25,25][lane] if lane<6 else ground_size)
    assert op['days']==cl['days']==n and len(ds)==n+1
    assert op['productionSharedBed'] is (lane!=0)
    assert HEX.fullmatch(op['input']) and HEX.fullmatch(cl['output'])
    assert cl['ticks']==op['ticks']+n*D
    if lane>=6:
        report,=[json.loads(l.split(' ',1)[1]) for l in (p/'setup.log').read_text().splitlines() if l.startswith('COLONY_SWEEP_MAP ')]
        assert report==op['recipe'] and report['kind']=='freshNativeWorldgenV1'
        assert HEX.fullmatch(report['cells']) and HEX.fullmatch(report['heat'])
        assert [report['water'],report['mineral']]==op['material']
    found=[25,4,0,1] if lane<2 else [16,4,4,0] if lane<6 else [0,0,0,0]
    assert op['initialGuilds']['founders']==found and op['initialGuilds']==ds[0]['guild']
    assert all(z['lane']==lane for z in [op,cl]+ds+arr)
    assert len({r['id'] for r in arr})==len(arr)
    for r in arr:
        assert r['original'] is False and r['parent'] is None and 0<=r['adjacentMites']<=8
        assert op['ticks']<=r['ticks']<=cl['ticks'] and r['position']<op['w']*op['h']
        terminal=cl['ticks'] if r['end'] is None else r['end'][0]
        assert r['observed']==terminal-r['ticks'] and r['observed']>=0 and r['observed7']==(r['observed']>=7*D)
        assert (r['firstFood'] is None)==(r['realFood']==0)
        if r['firstFood'] is not None:assert r['ticks']<=r['firstFood']<=terminal
        if arm=='prey':assert r['adjacentMites']>=2
    for i,g in enumerate(ds):
        assert g['day']==i and g['ticks']==op['ticks']+i*D and g['material']==op['material']
        assert len(g['waterPhases'])==8 and sum(g['waterPhases'])==op['material'][0]
        u=g['guild']; assert u['founders']==found and len(g['foodMeals'])==6
        assert 0<=g['rootedExposedFood'][1]<=g['rootedExposedFood'][0]
        rr=[r for r in arr if r['ticks']<=g['ticks']]
        assert u['arrivals'][3]==len(rr)
        assert u['immigrantAlive'][3]==sum(r['end'] is None or r['end'][0]>g['ticks'] for r in rr)
        for j,y in enumerate(found):
            assert 0<=u['originalAlive'][j]<=y and 0<=u['originalObserved'][j]<=y*i*D
        if i:
            assert all(a>=b for a,b in zip(g['foodMeals'],ds[i-1]['foodMeals']))
            assert all(a>=b for a,b in zip(u['originalDirectBirths'],ds[i-1]['guild']['originalDirectBirths']))
    assert sum(r['realFood'] for r in arr)<=ds[-1]['foodMeals'][5]
    assert cl['trueNonImmigrantGrassSeeds']==cl['independentObservedGrassSeeds']==ds[-1]['realSeedEvents']
    return op,ds,arr,cl

def bads(a,b):
    m=[]
    ga=a[1][-1]['guild'];gb=b[1][-1]['guild']
    for i,s in enumerate(['grass','mite','fungus','predator']):
        x,y=ga['originalObserved'][i],gb['originalObserved'][i]
        if x-y>=D and y*10<9*x:m.append('original lifespan '+s)
        x,y=ga['originalDirectBirths'][i],gb['originalDirectBirths'][i]
        if x-y>=3 and y*5<4*x:m.append('original direct births '+s)
    fed=lambda r:r['observed7'] and r['firstFood'] is not None
    if sum(map(fed,b[2]))<sum(map(fed,a[2])):m.append('durable fed immigrant')
    if b[3]['trueNonImmigrantGrassSeeds']+3<=a[3]['trueNonImmigrantGrassSeeds'] and b[3]['trueNonImmigrantGrassSeeds']*5<4*a[3]['trueNonImmigrantGrassSeeds']:
        m.append('actual whole grass seed output')
    for day in range(7,len(a[1]),7):
        for k,name in [(0,'actual grass meals'),(1,'actual mite meals')]:
            def total(w):
                q=w[1][day]['foodMeals'];p=w[1][day-7]['foodMeals']
                return q[0]-p[0] if k==0 else sum(q[:5])-sum(p[:5])
            x,y=total(a),total(b)
            if x-y>=4 and y*4<3*x:m.append(f'week {day//7} {name}')
        x,y=[sum(q['rootedExposedFood'][1] for q in w[1][day-6:day+1]) for w in (a,b)]
        if x-y>=10 and y*4<3*x:m.append(f'week {day//7} true rooted high-energy grass')
    return m

def main(raw,out):
    assert re.fullmatch('[0-9a-f]{40}',os.environ['GITHUB_SHA'])
    assert {x.name for x in raw.iterdir()}=={f'prey-ecology-{i}-{a}' for i in range(10) for a in ARMS}
    rows=[];hard=[];problems=set();positive=set();durable=0;historic=False
    for i in range(10):
        a,b=[read(raw,i,arm) for arm in ARMS]
        assert a[0]==b[0] and a[1][0]==b[1][0]
        if i==0:
            historic=len(a[2])==5 and sorted(r['observed'] for r in a[2])==OLD and all(r['end'] is not None and r['end'][1]=='Exhausted' for r in a[2])
        lost=sum(r['adjacentMites']<2 and r['end'] is not None and r['end'][1]=='Exhausted' and
                 r['observed']<3*D and r['firstFood'] is None for r in a[2])
        if lost:problems.add(i)
        if b[2]:positive.add(i)
        durable+=sum(r['observed7'] and r['firstFood'] is not None for r in b[2])
        h=bads(a,b)
        if h:hard.append((i,h))
        rows.append(dict(lane=i,stock=a,prey=b,armsFlags=h,oldEarlyUnfedExhaustion=lost))
    gate=historic and len(problems)>=2 and len(positive)>=2 and any(lane>=6 for lane in positive) and durable>0 and not hard
    label='SCOPED_REAL_ECOLOGY_PASS' if gate else 'VALID_ECOLOGY_NOT_QUALIFIED'
    print(label,'archivedExactCountAndFate',historic,'underfedProblemLanes',sorted(problems),
          'retainedPositiveLanes',sorted(positive),'durableFed',durable,'materialFlags',hard)
    out.write_text(json.dumps(dict(status=label,archivedCountAndOutcome=historic,problemLanes=sorted(problems),
            positive=sorted(positive),durableFedNaturalPredators=durable,materialFlags=hard,results=rows),sort_keys=True,indent=2)+'\n')
    return 0 if gate else 3

if __name__=='__main__':sys.exit(main(*map(Path,sys.argv[1:])))
