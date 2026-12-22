from pathlib import Path
from hashlib import sha256
import json,os,sys
D=Path(sys.argv[1]);O=Path(sys.argv[2])
cases=("g300-s","w300-a","g450-a","w450-s"); parents="0127a0eb063280737daaf1e87a01fd62d4c0063a"
h=lambda b:sha256(b).hexdigest()
def load(p):return json.loads(p.read_bytes())
def checked(d):
    m={}
    for line in (d/'evidence.sha256').read_text().splitlines():
        k,v=line.split('  ',1);p=d/v
        assert not p.is_symlink() and p.resolve().is_relative_to(d.resolve()) and '..' not in Path(v).parts
        assert p not in m and h(p.read_bytes())==k
        m[p]=k
    assert set(m)=={p for p in d.rglob('*') if p.is_file() and p.name!='evidence.sha256'}
    c,t,p=(d/'source').read_text().splitlines();assert c==os.environ['GITHUB_SHA'] and p==parents and len(t)==40
    return c,t,p
g=D/'r126-guard';source=checked(g);guards=load(g/'guard.json')
assert [q['name'] for q in guards]==['actual-ambient','not-enough-litter','no-paid-moisture',
    'no-empty-air','actual-adjacent-fungus','actual-earlier-in-place-fungal-digestion']
assert [q['terminal'] for q in guards]==[[1,0,0]]*4+[[0,1,0],[0,0,1]]
assert guards[0]['loss']==[1,1] and all(q['loss']==[0,0] for q in guards[1:5])
assert isinstance(guards[-1]['stockSeed'],int)
assert {p.name for p in D.iterdir()}=={'r126-guard'}|{f'r126-world-{c}-{a}' for c in cases for a in ('on','off')}
results=[]
for name in cases:
    copies={}
    receipts={}
    for a in ('off','on'):
        d=D/f'r126-world-{name}-{a}';assert checked(d)==source
        receipts[a]=h((d/'evidence.sha256').read_bytes())
        m=load(d/'opening.json');q=load(d/'native.json');assert q['opening']==m
        assert q['arm']==a and q['normalAges'] is True and q['candidateNone'] is True
        assert m['label']==name and m['n']==int(name[1:4])
        assert m['openingTick']==(0 if m['season']=='spring' else 192000)
        assert m['Seed']>0 and m['Water']>0 and len(q['rng0'])==3
        day=9600; assert len(q['out'])==23
        for at,f in zip([0,4096]+[i*day for i in range(1,22)],q['out']):
            assert f['relativeStep']==at and len(f['hash'])==64
            assert f['ledger']==[m['W'],m['N']]
            assert f['stockArrivals'][:2]==[m['openingTick'],m['openingTick']+at]
        assert q['out'][0]['stockArrivals'][2:]==[0]*5 and q['out'][0]['organic']==0
        copies[a]=q
    a,b=copies['off'],copies['on']; m=b['opening']; y=b['observer']
    assert a['out']==b['out'] and a['rng0']==b['rng0'] and a['opening']==b['opening'] and a['observer'] is None
    assert len(y['terminal'])==3 and [q>=0 for q in y['terminal']]==[True]*3
    assert y['digest_to_threshold']>=0
    lost=y.pop('lost_events')
    assert len(lost)<=y['terminal'][0]
    observed_sites=set();observed_districts=set(); role_losses=[0,0]
    for tick,i,sites in lost:
        n=m['n']; dx,dy=divmod(i,n)
        assert m['openingTick']<tick<=m['openingTick']+21*9600 and 0<=i<n*n
        assert sites and len({j for j,_ in sites})==len(sites)
        for j,roles in sites:
            x,y0=divmod(j,n)
            assert 0<=j<n*n and abs(x-dx)+abs(y0-dy)<=4 and roles in (1,2,3)
            observed_sites.add(j)
        for t in range(2):
            role_losses[t]+=any(roles&(1<<t) for _,roles in sites)
        observed_districts.add((dx//32,dy//32))
    assert y['districts']==[list(q) for q in sorted(observed_districts)] and y['qualifying_sites']==sorted(observed_sites)
    assert y['ambient_losing']==role_losses
    assert y['arrivals']==b['out'][-1]['stockArrivals'][2:4]
    assert all(q<=p for q,p in zip(y['arrivals_near_recent_loss'],y['arrivals']))
    good=len(lost)>=10 and len(observed_districts)>=3 and y['arrivals'][1]>0
    results.append(dict(case=name,n=m['n'],parity=len(a['out']),actualOpening=m,ordinary=y,
        qualifyingAmbient=len(lost),actualLast=b['out'][-1],qualified=good,archiveProof=receipts))
good=[x for x in results if x['qualified']]
advance=len(good)>=3 and {x['n'] for x in good}=={300,450}
report=dict(classification='R126_EXPOSURE_SUPPORTS_TREATMENT_RESEARCH_ONLY' if advance else 'R126_NO_ORDINARY_EXPOSURE_ADMISSION',
   source=source,mechanismOnly=guards,cases=results)
O.write_text(json.dumps(report,indent=2,sort_keys=True)+'\n')
print(report['classification'])
sys.exit(0 if advance else 2)
