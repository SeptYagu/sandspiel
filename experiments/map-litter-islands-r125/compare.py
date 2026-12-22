from hashlib import sha256
from pathlib import Path
from statistics import mean
import json, os, sys

ROOT=Path(sys.argv[1]); OUT=Path(sys.argv[2]); T=9600; ARMS=('v1','litter','soil')
CASES=('g300-s','w300-a','g450-a','w450-s')
TYPE=("leaf","seed","fungus","tree_leaf","tree_seed","predator_mite")
PARENT="0127a0eb063280737daaf1e87a01fd62d4c0063a"
def h(b): return sha256(b).hexdigest()
def read(p):return json.loads(p.read_text())
def check(d):
    meta=d/'evidence.sha256'
    listed={}
    for line in meta.read_text().splitlines():
        digest,name=line.split('  ',1);p=d/name
        assert p.is_relative_to(d) and '..' not in Path(name).parts and not p.is_symlink()
        assert p.is_file() and p.resolve().is_relative_to(d.resolve())
        assert p not in listed and h(p.read_bytes())==digest
        listed[p]=digest
    assert set(listed)=={p for p in d.rglob('*') if p.is_file() and p != meta}
    commit,tree,parent=(d/'source').read_text().splitlines()
    assert commit==os.environ['GITHUB_SHA'] and parent==PARENT and len(tree)==40
    return (commit,tree,parent)

def check_arm(events, meta, d):
    assert events['layout']==meta==read(d/'opening/meta.json')
    assert h((d/'opening/cells.bin').read_bytes())==meta['cells']
    assert h((d/'opening/heat.bin').read_bytes())==meta['sameHeat']
    assert events['dims']==[meta['n']]*2 and events['normalAges'] is True
    ids=events['registeredInitialSeeds']; at4=events['originalSeedPlantsAtD4']
    at12=events['sameAt12']; ed12=events['sameEdibleAt12']
    assert len(set(ids))==len(ids)==meta['openedSeeds']
    assert set(ed12)<=set(at12)<=set(at4) and len(set(at4))==len(at4)
    t0=meta['tick']; days=events['days']; assert len(days)==43
    original={}
    for i,p,b,exit,censored in events['originalPlants']:
        assert i not in original and i>p and p in ids
        assert t0<b<=exit<=t0+42*T and type(censored) is bool
        if censored: assert exit==t0+42*T
        original[i]=(p,b,exit,censored)
    assert set(at4)<=original.keys()
    tracked=set()
    for child,seed,born,tick,edible,mother,opening,seed_born in events['g2RealRootedAtSeven']:
        assert child not in tracked and child>seed>mother>opening and mother in original
        p,parent_born,parent_end,_=original[mother]
        assert p==opening and parent_born<=seed_born<=parent_end
        assert seed_born<=born<=t0+35*T and 7*T<=tick-born<8*T
        assert (tick-t0)%T==0 and tick<=t0+42*T and type(edible) is bool
        tracked.add(child)
    for i,q in enumerate(days):
        assert q['d']==i and q['tick']==t0+i*T and q['wn']==events['inputWN']==[meta['start']['W'],meta['start']['N']]
        assert q['largestWater']<=q['liquidCells'] and len(q['hash'])==64
        assert len(q['meals'])==6 and all(type(v) is int and v>=0 for v in q['meals'])
        r=q['realColonyArrivals']; assert len(r)==7 and r[:2]==[t0,t0+i*T]
        if i:
            for k in ('paidAllPlantSeeds','paidSeedsFromOriginalG1','arrivingSeedsNotFromParents','actualMiteOffspring'):
                assert q[k]>=days[i-1][k]
            assert all(a>=b for a,b in zip(q['meals'],days[i-1]['meals']))
        else:
            assert q['meals']==[0]*6 and q['liquidCells']==meta['start']['liquid']
            assert r[2:]==[0]*5
    assert days[4]['openAt4Root']==len(at4) and days[12]['openAt4RootRetainedD12']==len(at12)
    assert days[12]['openAt4RootEdibleD12']==len(ed12)
    life=[min(x[2],t0+35*T)-x[1] for x in original.values() if x[1]<t0+35*T]
    weekly=[{k:days[i*7]['meals'][j]-days[(i-1)*7]['meals'][j] for j,k in enumerate(TYPE)} for i in range(1,6)]
    return {
      'openingSeeds':len(ids),'originalActualPlants':len(original),'originalRootThroughD4':days[4]['openFirst4EverRoot'],
      'originalRootAtD4':len(at4),'originalRootSameD12':len(at12),'originalEdibleSameD12':len(ed12),
      'originalRestrictedMeanTicks':round(mean(life)) if life else 0,
      'originalRestrictedFounders':len(life),'endLiveOriginalPlants':sum(x[3] for x in original.values()),
      'directG1SeedD35':days[35]['paidSeedsFromOriginalG1'],'allPaidPlantSeedsD35':days[35]['paidAllPlantSeeds'],
      'directG2RootAt7':len(tracked),'directG2EdibleAt7':sum(e[4] for e in events['g2RealRootedAtSeven']),
      'fungusDays15to35':sum(q['fungi'] for q in days[15:36]),
      'miteDays15to35':sum(q['mites'] for q in days[15:36]),
      'edibleGrassDays15to35':sum(q['rootedEdibleCells'] for q in days[15:36]),
      'liquidDays1to14':sum(q['liquidCells'] for q in days[1:15]),
      'largestLiquidPeak1to14':max(q['largestWater'] for q in days[1:15]),
      'directMiteBirths35':days[35]['actualMiteOffspring'],
      'colonyArrivalsNotBirths35':days[35]['realColonyArrivals'][2:],
      'typedWeeklyRealMeals':weekly,
      'actualLateFoodMeals':sum(v[k] for v in weekly[3:5] for k in TYPE[:3]),
      'closedWN':events['inputWN'],'openingRng':events['openingRng'],
      'lastHash':days[-1]['hash'],
    }

def no_harm(a,b):
    return a>=max(0,b-1) if b<=5 else 5*a>=4*b

g=ROOT/'r125-geometry'
assert {p.name for p in ROOT.iterdir()}=={'r125-geometry'}|{f'r125-world-{c}-{a}' for c in CASES for a in ARMS}
source=check(g)
geom=read(g/'geometry.json'); assert geom['complete'] is True
assert len(read(g/'golden.json'))==192
all_source_hash=h((g/'evidence.sha256').read_bytes())
assert tuple(c['layout']['label'] for c in geom['items'])==CASES
summaries=[]
for row in geom['items']:
    layout=row['layout']; name=layout['label']; n=layout['n']; k=layout['tick']
    assert layout['valid'] is True and n in (300,450) and k==(0 if layout['season']=='spring' else 192000)
    assert list(map(len,layout['pockets']))==[3,3]
    assert tuple(m['arm'] for m in row['initial'])==ARMS
    assert all(all(m[a]==b for a,b in layout.items()) for m in row['initial'])
    res={}; openings={}; proof={}
    for meta in row['initial']:
        arm=meta['arm']; d=ROOT/f'r125-world-{name}-{arm}'
        assert check(d)==source
        proof[arm]=h((d/'evidence.sha256').read_bytes())
        openings[arm]=(d/'opening/cells.bin').read_bytes()
        assert len(openings[arm])==4*n*n
        res[arm]=check_arm(read(d/'events.json'),meta,d)
    v,li,so=[openings[a] for a in ARMS]
    original=layout['material']; assert h(v)==layout['originalCells']
    changed={p['i'] for cluster in layout['pockets'] for p in cluster}
    assert len(changed)==6
    assert {i for i in range(0,len(v),4) if v[i:i+4]!=li[i:i+4]}==changed
    assert {i for i in range(0,len(v),4) if v[i:i+4]!=so[i:i+4]}==changed
    assert all(v[i:i+4]==bytes(4) and v[i+4]==v[i+8]==22 and
      li[i:i+4]==bytes((23,50,0,0)) and so[i:i+4]==bytes((22,3,2,0)) for i in changed)
    assert res['v1']['closedWN']==[original['W'],original['N']]
    assert res['litter']['closedWN']==res['soil']['closedWN']==[original['W']+12,original['N']+18]
    assert res['v1']['openingRng']==res['soil']['openingRng']==res['litter']['openingRng']
    guard={}; positive={}; late={}
    for control in ('v1','soil'):
        a=res['litter']; b=res[control]
        names=('originalRootSameD12','originalEdibleSameD12','directG1SeedD35','directG2EdibleAt7',
               'originalRestrictedMeanTicks','fungusDays15to35','miteDays15to35','edibleGrassDays15to35',
               'liquidDays1to14','largestLiquidPeak1to14')
        failed=[k for k in names if not no_harm(a[k],b[k])]
        for week,(q,p) in enumerate(zip(a['typedWeeklyRealMeals'],b['typedWeeklyRealMeals']),1):
            failed.extend(f'week{week}.{k}' for k in TYPE[:3] if not no_harm(q[k],p[k]))
        guard[control]=failed
        positive[control]=a['originalEdibleSameD12']-b['originalEdibleSameD12']>=2 and a['directG2EdibleAt7']-b['directG2EdibleAt7']>=1
        late[control]=a['actualLateFoodMeals']-b['actualLateFoodMeals']>=5
    summaries.append({'case':name,'size':n,'native':res,'sha':proof,'failuresVs':guard,'positiveVs':positive,'lateFoodGainVs':late})
no_regress=all(not any(r['failuresVs'].values()) for r in summaries)
gains=[r for r in summaries if all(r['positiveVs'].values())]
food=[r for r in summaries if all(r['lateFoodGainVs'].values())]
admitted=no_regress and len(gains)>=3 and {r['size'] for r in gains}=={300,450} and {r['size'] for r in food}=={300,450}
summary={'classification':'R125_SCREEN_ADMITTED_FOR_HELDOUT_ONLY' if admitted else 'R125_REJECT_NO_RELEASE',
         'geometrySHA':all_source_hash,'exactSource':source,'allNoHarm':no_regress,'jointGains':[r['case'] for r in gains],
         'lateRealFoodGains':[r['case'] for r in food],'worlds':summaries}
OUT.write_text(json.dumps(summary,sort_keys=True,indent=2)+'\n')
print(summary['classification'])
sys.exit(0 if admitted else 2)
