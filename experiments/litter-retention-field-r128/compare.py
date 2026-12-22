from pathlib import Path
from hashlib import sha256
from statistics import mean
import json,os,sys
D=Path(sys.argv[1]);O=Path(sys.argv[2]);T=9600;CUT=42;END=49
PARENT="0127a0eb063280737daaf1e87a01fd62d4c0063a"
LOCK="d9da96469540b2ca4a8849c567ef226e497addfd6c091976cdddef195b525dff"
CASES=("g300-s","w300-u","g450-a","w450-w","f0-g-s","f0-w-u","f0-g-a","f0-w-w")
ARMS=("stock","retention")
SEASON={"s":0,"u":10,"a":20,"w":30}
TYPES=("leaf","grass_seed","fungus","tree_leaf","tree_seed","predator_mite")
h=lambda b:sha256(b).hexdigest()
def read(p):return json.loads(p.read_bytes())
def check(d):
    m={}
    for l in (d/'evidence.sha256').read_text().splitlines():
        v,p=l.split('  ',1);q=d/p
        assert q.resolve().is_relative_to(d.resolve()) and not q.is_symlink() and '..' not in Path(p).parts
        assert q not in m and h(q.read_bytes())==v
        m[q]=v
    assert set(m)=={q for q in d.rglob('*') if q.is_file() and q.name!='evidence.sha256'}
    c,t,p=(d/'source').read_text().splitlines()
    assert c==os.environ['GITHUB_SHA'] and p==PARENT and len(t)==40
    assert h((d/'Cargo.lock').read_bytes())==LOCK
    assert (d/'rustc.txt').read_text().strip()=='rustc 1.100.1 (20ddd0171 2026-11-25)'
    return (c,t,p),h((d/'evidence.sha256').read_bytes())

def package(d,c,a):
    q=read(d/'field.json');m=q['m'];f0=c.startswith('f0-')
    assert q['label']==c==m['label'] and q['arm']==a and q['f0'] is f0 and q['normalAges'] is True
    if not f0:
        assert m==read(d/'opening.json') and m['n']==int(c[1:4]) and m['Seed']>0
    elif not m['controlled'] or m['n']!=301 or m['height']!=17:
        raise AssertionError('invalid founder environment')
    start=q['start'];assert start==SEASON[c[-1]]*T==m['openingTick']
    arr=q['days'];assert len(arr)==END+1
    direct={}; parent_ids=set();roster=q['roster'];assert len(set(roster))==len(roster)
    assert len(roster)==(100 if f0 else m['Seed'])
    assert set(q['originalSameRootEdible12'])<=set(q['originalRooted4'])
    assert len(set(q['originalRooted4']))==len(q['originalRooted4'])
    assert len(set(q['originalSameRootEdible12']))==len(q['originalSameRootEdible12'])
    life=[]; early=0
    for parent,death,why,births in q['trueParents']:
        assert parent in roster and parent not in parent_ids and start<=death<=start+CUT*T
        assert isinstance(why,str);parent_ids.add(parent);life.append(death-start);early+=death-start<=3*T
        for j,t in births:
            assert j not in direct and j>parent and start<=t<=death
            direct[j]=(parent,t)
    assert (parent_ids==set(roster)) if f0 else not parent_ids
    ids=set();n=0
    for kid,seed,birth,tick,edible,parent,paid in q['durable']:
        assert kid>seed>parent and kid not in ids and type(edible) is bool
        assert start<=paid<=birth<=start+CUT*T and 7*T<=tick-birth<8*T
        assert tick<=start+END*T and (tick-start)%T==0
        if f0: assert (parent,paid)==direct[seed]
        ids.add(kid);n+=edible
    for i,v in enumerate(arr):
        assert v['day']==i and v['tick']==start+i*T and len(v['state'])==64
        assert v['budget']==[m['W'],m['N']]
        assert sum(v['water'])==m['W'] and len(v['water'])==8
        assert sum(v['mineral'])==m['N'] and len(v['mineral'])==9
        assert v['realArrivalsNotOffspring'][:2]==[start,start+i*T]
        assert len(v['actualMeals'])==len(TYPES)
        if i:
            assert all(x>=y for x,y in zip(v['actualMeals'],arr[i-1]['actualMeals']))
            assert all(x>=y for x,y in zip(v['soilTerminals'],arr[i-1]['soilTerminals']))
        else:
            assert v['actualMeals']==[0]*len(TYPES) and v['soilTerminals']==[0]*3
    if f0:assert len(direct)==arr[CUT]['seed']
    assert q['anyDeferrals']==arr[-1]['deferred']
    assert (q['firstDeferral'] is None)==(q['anyDeferrals']==0)
    if q['firstDeferral'] is not None:
        t,i,ra,rb=q['firstDeferral'];assert start<t<=start+END*T and i>=0 and ra>>4>0 and rb<96
    weeks=[]
    for i in range(1,7):
        weeks.append({k:arr[i*7]['actualMeals'][j]-arr[(i-1)*7]['actualMeals'][j] for j,k in enumerate(TYPES)})
    late=sum(weeks[i][k] for i in range(3,6) for k in TYPES[:3])
    outcome=dict(world=m,origLifeRoundTicks=round(mean(life)) if life else None,extraEarlyIndicator=early,
        realF0Seed=len(direct) if f0 else None,actualSeedCut=arr[CUT]['seed'],rootsAt7=len(ids),edibleRootsAt7=n,
        initialRootedD4=len(q['originalRooted4']),sameOriginalRootAndEdibleD12=len(q['originalSameRootEdible12']),
        foliage=sum(v['foliage'] for v in arr[15:43]),fungi=sum(v['fungi'] for v in arr[15:43]),
        mites=sum(v['mites'] for v in arr[15:43]),lateMineral=sum(v['mineral'][0] for v in arr[15:43]),
        lateWater=sum(v['water'][4] for v in arr[15:43]),lateLiquid=sum(v['water'][0] for v in arr[15:43]),
        lateWarmWetFertileSurface=sum(v['physicallyWarmWetFertileSurface'] for v in arr[15:43]),
        realMiteOffspring=arr[CUT]['miteOffspring'],realFungusOffspring=arr[CUT]['fungalOffspring'],
        weeklyMeals=weeks,lateMeal=late,arrivalsSeparately=arr[CUT]['realArrivalsNotOffspring'][2:],
        soilTerminal=arr[CUT]['soilTerminals'],deferredQ=q['anyDeferrals'],firstDeferral=q['firstDeferral'],
        initialRng=q['caseRngStart'],initial=arr[0]['state'],last=arr[-1]['state'])
    return q,outcome

def ok(a,b):
    return a>=b-1 or a*5>=b*4

guard=D/'r128-prior-guard'
ins,proof=check(guard)
g=read(guard/'guard.json')
assert len(g['rows'])==16 and g['passFrozenRecruitment'] and g['actualFungusArrivals']==[15,22]
assert g['physical']==[[6120,2],[12264,2]]
assert {p.name for p in D.iterdir()}=={'r128-prior-guard'}|{f'r128-case-{c}-{a}' for c in CASES for a in ARMS}
results=[]
for c in CASES:
    samples={}; outcomes={}; receipts={}
    for a in ARMS:
        d=D/f'r128-case-{c}-{a}'
        ref,manifest=check(d);assert ref==ins
        samples[a],outcomes[a]=package(d,c,a);receipts[a]=manifest
    base,new=[outcomes[a] for a in ARMS]
    assert base['world']==new['world'] and base['initial']==new['initial'] and base['initialRng']==new['initialRng']
    assert base['deferredQ']==0 and base['firstDeferral'] is None
    if new['deferredQ']==0:assert samples['stock']['days']==samples['retention']['days']
    fail=[]; f0=c.startswith('f0-')
    if new['edibleRootsAt7']<base['edibleRootsAt7']:fail+=['edibleRootsAt7']
    metric=['rootsAt7','initialRootedD4','sameOriginalRootAndEdibleD12','actualSeedCut','foliage','fungi','mites',
        'lateMineral','lateWater','lateLiquid','lateWarmWetFertileSurface','realMiteOffspring','realFungusOffspring']
    if f0:
        metric+=['origLifeRoundTicks','realF0Seed']
        if new['extraEarlyIndicator']-base['extraEarlyIndicator']>=5:fail+=['earlyF0']
    fail.extend(k for k in metric if not ok(new[k],base[k]))
    for i,(b,n) in enumerate(zip(base['weeklyMeals'],new['weeklyMeals']),1):
        fail.extend(f'week{i}:{t}' for t in TYPES if not ok(n[t],b[t]))
    g=new['edibleRootsAt7']-base['edibleRootsAt7']
    plusRoot=new['deferredQ']>0 and not f0 and g>=2 and (base['edibleRootsAt7']<=5 or 5*g>=base['edibleRootsAt7'])
    plusFood=new['deferredQ']>0 and not f0 and new['lateMeal']-base['lateMeal']>=5
    results.append(dict(case=c,measure=outcomes,rawManifest=receipts,failure=fail,positiveRoot=plusRoot,positiveFood=plusFood))
clean=not any(r['failure'] for r in results)
size=lambda r:r['measure']['stock']['world']['n']
posRoot={size(r) for r in results if r['positiveRoot']}
posFood={size(r) for r in results if r['positiveFood']}
admitted=clean and posRoot=={300,450} and posFood=={300,450}
summary=dict(status='R128_ELIGIBLE_FOR_INDEPENDENT_HELDOUT_ONLY' if admitted else 'R128_REJECT_NO_RELEASE',
    nativeSource=ins,guard=proof,allNoMaterialRegression=clean,
    eligibleRootSizes=sorted(posRoot),eligibleFoodSizes=sorted(posFood),cases=results)
O.write_text(json.dumps(summary,sort_keys=True,indent=2)+'\n')
print(summary['status'])
sys.exit(0 if admitted else 2)
